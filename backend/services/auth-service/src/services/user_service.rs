//! User Service for ADX CORE Authentication Service
//!
//! This service handles all user-related operations including:
//! - User creation and management
//! - User profile operations
//! - User role and permission management
//! - User lifecycle operations
//! - User search and filtering
//! - Account activation and deactivation

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use uuid::Uuid;

use crate::config::security::PasswordPolicy;
use crate::models::{
    AuthError, AuthResult, CreateUserRequest, PaginatedResponse, Pagination, Status,
    UpdateUserRequest, User, UserProfile, UserSearchCriteria, UserStatistics, VerificationStatus
};
use crate::repositories::{PermissionRepository, RoleRepository, UserRepository};
use crate::services::{AuditService, PasswordService, ServiceContext};

/// User creation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserCreationResult {
    /// Created user
    pub user: User,

    /// Whether welcome email was sent
    pub welcome_email_sent: bool,

    /// Whether email verification is required
    pub email_verification_required: bool,

    /// Generated password (if auto-generated)
    pub generated_password: Option<String>,
}

/// User update result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserUpdateResult {
    /// Updated user
    pub user: User,

    /// Fields that were changed
    pub changed_fields: Vec<String>,

    /// Whether email verification is required for new email
    pub email_verification_required: bool,
}

/// User role assignment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserRoleAssignment {
    /// User ID
    pub user_id: Uuid,

    /// Role ID
    pub role_id: Uuid,

    /// Role name
    pub role_name: String,

    /// When role was assigned
    pub assigned_at: DateTime<Utc>,

    /// Who assigned the role
    pub assigned_by: Uuid,

    /// Whether role is active
    pub is_active: bool,
}

/// User service implementation
pub struct UserService {
    /// User repository
    user_repo: Arc<dyn UserRepository>,

    /// Role repository
    role_repo: Arc<dyn RoleRepository>,

    /// Permission repository
    permission_repo: Arc<dyn PermissionRepository>,

    /// Password service
    password_service: Arc<PasswordService>,

    /// Audit service
    audit_service: Arc<AuditService>,
}

impl UserService {
    /// Create a new user service
    pub fn new(
        user_repo: Arc<dyn UserRepository>,
        role_repo: Arc<dyn RoleRepository>,
        permission_repo: Arc<dyn PermissionRepository>,
        password_service: Arc<PasswordService>,
        audit_service: Arc<AuditService>,
    ) -> Self {
        Self {
            user_repo,
            role_repo,
            permission_repo,
            password_service,
            audit_service,
        }
    }

    /// Create a new user
    pub async fn create_user(
        &self,
        ctx: &ServiceContext,
        request: CreateUserRequest,
    ) -> AuthResult<UserCreationResult> {
        // Validate input
        request.validate().map_err(|e| AuthError::ValidationError(e.to_string()))?;

        // Check if email already exists
        if self.user_repo.exists_by_email(ctx.tenant_id, &request.email).await? {
            return Err(AuthError::EmailAlreadyRegistered);
        }

        // Check if username already exists (if provided)
        if let Some(ref username) = request.username {
            if self.user_repo.exists_by_username(ctx.tenant_id, username).await? {
                return Err(AuthError::UserAlreadyExists);
            }
        }

        // Validate password
        let user_info = crate::services::password_service::UserInfo {
            email: request.email.clone(),
            first_name: request.first_name.clone(),
            last_name: request.last_name.clone(),
        };

        let password_validation = self.password_service.validate_password(&request.password, Some(&user_info));
        if !password_validation.is_valid {
            return Err(AuthError::PasswordTooWeak);
        }

        // Hash password
        let password_hash = self.password_service.hash_password(&request.password)?;

        // Create user entity
        let mut user = User::new(
            ctx.tenant_id,
            request.email.clone(),
            password_hash,
            ctx.user_id,
        );

        // Set optional fields
        user.username = request.username;
        user.first_name = request.first_name;
        user.last_name = request.last_name;
        user.display_name = request.display_name;
        user.phone = request.phone;
        user.language = request.language;
        user.timezone = request.timezone;

        // Auto-verify email if requested (admin only)
        if request.auto_verify_email.unwrap_or(false) {
            if ctx.user_id.is_some() {
                // Only allow if current user has admin privileges
                // This would check permissions in a real implementation
                user.email_verified = VerificationStatus::Verified;
            }
        }

        // Set metadata if provided
        if let Some(metadata) = request.metadata {
            user.metadata_json = Some(serde_json::to_value(metadata)?);
        }

        // Save user to database
        let created_user = self.user_repo.create(user).await?;

        // Assign initial roles if provided
        if let Some(roles) = request.roles {
            for role_name in roles {
                if let Ok(role) = self.role_repo.get_by_name(ctx.tenant_id, &role_name).await {
                    let _ = self.assign_role_to_user(
                        ctx,
                        created_user.metadata.id,
                        role.metadata.id,
                    ).await;
                }
            }
        }

        // Log user creation
        self.audit_service.log_user_created(
            ctx,
            &created_user,
            request.send_welcome_email.unwrap_or(false),
        ).await?;

        let result = UserCreationResult {
            user: created_user,
            welcome_email_sent: request.send_welcome_email.unwrap_or(false),
            email_verification_required: !matches!(user.email_verified, VerificationStatus::Verified),
            generated_password: None, // Would be set if auto-generating password
        };

        Ok(result)
    }

    /// Get user by ID
    pub async fn get_user(&self, ctx: &ServiceContext, user_id: Uuid) -> AuthResult<User> {
        let user = self.user_repo.get_by_id(ctx.tenant_id, user_id).await?;

        // Log user access
        self.audit_service.log_user_accessed(ctx, &user).await?;

        Ok(user)
    }

    /// Get user by email
    pub async fn get_user_by_email(&self, ctx: &ServiceContext, email: &str) -> AuthResult<User> {
        self.user_repo.get_by_email(ctx.tenant_id, email).await
    }

    /// Get user by username
    pub async fn get_user_by_username(&self, ctx: &ServiceContext, username: &str) -> AuthResult<User> {
        self.user_repo.get_by_username(ctx.tenant_id, username).await
    }

    /// Update user
    pub async fn update_user(
        &self,
        ctx: &ServiceContext,
        user_id: Uuid,
        request: UpdateUserRequest,
    ) -> AuthResult<UserUpdateResult> {
        // Validate input
        request.validate().map_err(|e| AuthError::ValidationError(e.to_string()))?;

        // Get existing user
        let mut user = self.get_user(ctx, user_id).await?;
        let mut changed_fields = Vec::new();
        let mut email_verification_required = false;

        // Update fields if provided
        if let Some(username) = request.username {
            if user.username.as_ref() != Some(&username) {
                // Check if username already exists
                if self.user_repo.exists_by_username(ctx.tenant_id, &username).await? {
                    return Err(AuthError::UserAlreadyExists);
                }
                user.username = Some(username);
                changed_fields.push("username".to_string());
            }
        }

        if let Some(first_name) = request.first_name {
            if user.first_name.as_ref() != Some(&first_name) {
                user.first_name = Some(first_name);
                changed_fields.push("first_name".to_string());
            }
        }

        if let Some(last_name) = request.last_name {
            if user.last_name.as_ref() != Some(&last_name) {
                user.last_name = Some(last_name);
                changed_fields.push("last_name".to_string());
            }
        }

        if let Some(display_name) = request.display_name {
            if user.display_name.as_ref() != Some(&display_name) {
                user.display_name = Some(display_name);
                changed_fields.push("display_name".to_string());
            }
        }

        if let Some(phone) = request.phone {
            if user.phone.as_ref() != Some(&phone) {
                user.phone = Some(phone);
                user.phone_verified = VerificationStatus::Unverified;
                changed_fields.push("phone".to_string());
            }
        }

        if let Some(avatar_url) = request.avatar_url {
            if user.avatar_url.as_ref() != Some(&avatar_url) {
                user.avatar_url = Some(avatar_url);
                changed_fields.push("avatar_url".to_string());
            }
        }

        if let Some(language) = request.language {
            if user.language.as_ref() != Some(&language) {
                user.language = Some(language);
                changed_fields.push("language".to_string());
            }
        }

        if let Some(timezone) = request.timezone {
            if user.timezone.as_ref() != Some(&timezone) {
                user.timezone = Some(timezone);
                changed_fields.push("timezone".to_string());
            }
        }

        if let Some(preferences) = request.preferences {
            user.preferences = Some(preferences);
            changed_fields.push("preferences".to_string());
        }

        if let Some(metadata) = request.metadata {
            user.metadata_json = Some(serde_json::to_value(metadata)?);
            changed_fields.push("metadata".to_string());
        }

        // Update timestamps and version
        user.metadata.updated_at = Utc::now();
        user.metadata.updated_by = ctx.user_id;
        user.metadata.version += 1;

        // Save updated user
        let updated_user = self.user_repo.update(user).await?;

        // Log user update
        self.audit_service.log_user_updated(ctx, &updated_user, &changed_fields).await?;

        Ok(UserUpdateResult {
            user: updated_user,
            changed_fields,
            email_verification_required,
        })
    }

    /// Delete user (soft delete)
    pub async fn delete_user(&self, ctx: &ServiceContext, user_id: Uuid) -> AuthResult<()> {
        let user = self.get_user(ctx, user_id).await?;

        self.user_repo.delete(ctx.tenant_id, user_id).await?;

        // Log user deletion
        self.audit_service.log_user_deleted(ctx, &user).await?;

        Ok(())
    }

    /// Lock user account
    pub async fn lock_user(
        &self,
        ctx: &ServiceContext,
        user_id: Uuid,
        until: Option<DateTime<Utc>>,
        reason: String,
    ) -> AuthResult<()> {
        let mut user = self.get_user(ctx, user_id).await?;

        user.lock_account(until);
        user.metadata.updated_at = Utc::now();
        user.metadata.updated_by = ctx.user_id;

        self.user_repo.update(user.clone()).await?;

        // Log account lock
        self.audit_service.log_user_locked(ctx, &user, &reason).await?;

        Ok(())
    }

    /// Unlock user account
    pub async fn unlock_user(&self, ctx: &ServiceContext, user_id: Uuid) -> AuthResult<()> {
        let mut user = self.get_user(ctx, user_id).await?;

        user.unlock_account();
        user.metadata.updated_at = Utc::now();
        user.metadata.updated_by = ctx.user_id;

        self.user_repo.update(user.clone()).await?;

        // Log account unlock
        self.audit_service.log_user_unlocked(ctx, &user).await?;

        Ok(())
    }

    /// Enable user account
    pub async fn enable_user(&self, ctx: &ServiceContext, user_id: Uuid) -> AuthResult<()> {
        let mut user = self.get_user(ctx, user_id).await?;

        user.status = Status::Active;
        user.metadata.updated_at = Utc::now();
        user.metadata.updated_by = ctx.user_id;

        self.user_repo.update(user.clone()).await?;

        // Log account enable
        self.audit_service.log_user_enabled(ctx, &user).await?;

        Ok(())
    }

    /// Disable user account
    pub async fn disable_user(&self, ctx: &ServiceContext, user_id: Uuid, reason: String) -> AuthResult<()> {
        let mut user = self.get_user(ctx, user_id).await?;

        user.status = Status::Disabled;
        user.metadata.updated_at = Utc::now();
        user.metadata.updated_by = ctx.user_id;

        self.user_repo.update(user.clone()).await?;

        // Log account disable
        self.audit_service.log_user_disabled(ctx, &user, &reason).await?;

        Ok(())
    }

    /// Verify user email
    pub async fn verify_email(&self, ctx: &ServiceContext, user_id: Uuid) -> AuthResult<()> {
        let mut user = self.get_user(ctx, user_id).await?;

        user.verify_email();
        user.metadata.updated_at = Utc::now();
        user.metadata.updated_by = ctx.user_id;

        self.user_repo.update(user.clone()).await?;

        // Log email verification
        self.audit_service.log_email_verified(ctx, &user).await?;

        Ok(())
    }

    /// Verify user phone
    pub async fn verify_phone(&self, ctx: &ServiceContext, user_id: Uuid) -> AuthResult<()> {
        let mut user = self.get_user(ctx, user_id).await?;

        user.verify_phone();
        user.metadata.updated_at = Utc::now();
        user.metadata.updated_by = ctx.user_id;

        self.user_repo.update(user.clone()).await?;

        // Log phone verification
        self.audit_service.log_phone_verified(ctx, &user).await?;

        Ok(())
    }

    /// Update user password
    pub async fn update_password(
        &self,
        ctx: &ServiceContext,
        user_id: Uuid,
        new_password: String,
    ) -> AuthResult<()> {
        let mut user = self.get_user(ctx, user_id).await?;

        // Validate new password
        let user_info = crate::services::password_service::UserInfo {
            email: user.email.clone(),
            first_name: user.first_name.clone(),
            last_name: user.last_name.clone(),
        };

        let validation = self.password_service.validate_password(&new_password, Some(&user_info));
        if !validation.is_valid {
            return Err(AuthError::PasswordTooWeak);
        }

        // Check password history
        let history = self.user_repo.get_password_history(user_id, 10).await?;
        if self.password_service.check_password_history(&new_password, &history)? {
            return Err(AuthError::PasswordReused);
        }

        // Hash new password
        let password_hash = self.password_service.hash_password(&new_password)?;

        // Update user
        user.update_password(password_hash);
        user.metadata.updated_at = Utc::now();
        user.metadata.updated_by = ctx.user_id;

        self.user_repo.update(user.clone()).await?;

        // Log password change
        self.audit_service.log_password_changed(ctx, &user).await?;

        Ok(())
    }

    /// Force password change on next login
    pub async fn force_password_change(&self, ctx: &ServiceContext, user_id: Uuid) -> AuthResult<()> {
        let mut user = self.get_user(ctx, user_id).await?;

        user.force_password_change();
        user.metadata.updated_at = Utc::now();
        user.metadata.updated_by = ctx.user_id;

        self.user_repo.update(user.clone()).await?;

        // Log forced password change
        self.audit_service.log_password_change_forced(ctx, &user).await?;

        Ok(())
    }

    /// List users with pagination and filtering
    pub async fn list_users(
        &self,
        ctx: &ServiceContext,
        criteria: UserSearchCriteria,
        pagination: Pagination,
    ) -> AuthResult<PaginatedResponse<UserProfile>> {
        let (users, total) = self.user_repo.search_users(ctx.tenant_id, criteria, pagination.clone()).await?;

        let user_profiles: Vec<UserProfile> = users.into_iter().map(|u| u.to_profile()).collect();

        let pagination = Pagination::new(pagination.page, pagination.per_page, total);

        Ok(PaginatedResponse::new(user_profiles, pagination))
    }

    /// Get user statistics
    pub async fn get_user_statistics(&self, ctx: &ServiceContext) -> AuthResult<UserStatistics> {
        self.user_repo.get_user_statistics(ctx.tenant_id).await
    }

    /// Assign role to user
    pub async fn assign_role_to_user(
        &self,
        ctx: &ServiceContext,
        user_id: Uuid,
        role_id: Uuid,
    ) -> AuthResult<UserRoleAssignment> {
        // Verify user exists
        let user = self.get_user(ctx, user_id).await?;

        // Verify role exists
        let role = self.role_repo.get_by_id(ctx.tenant_id, role_id).await?;

        // Check if already assigned
        if self.user_repo.has_role(user_id, role_id).await? {
            return Err(AuthError::ValidationError("Role already assigned".to_string()));
        }

        // Assign role
        self.user_repo.assign_role(user_id, role_id, ctx.user_id.unwrap_or(user_id)).await?;

        let assignment = UserRoleAssignment {
            user_id,
            role_id,
            role_name: role.name.clone(),
            assigned_at: Utc::now(),
            assigned_by: ctx.user_id.unwrap_or(user_id),
            is_active: true,
        };

        // Log role assignment
        self.audit_service.log_role_assigned(ctx, &user, &role).await?;

        Ok(assignment)
    }

    /// Remove role from user
    pub async fn remove_role_from_user(
        &self,
        ctx: &ServiceContext,
        user_id: Uuid,
        role_id: Uuid,
    ) -> AuthResult<()> {
        // Verify user exists
        let user = self.get_user(ctx, user_id).await?;

        // Verify role exists
        let role = self.role_repo.get_by_id(ctx.tenant_id, role_id).await?;

        // Remove role
        self.user_repo.remove_role(user_id, role_id).await?;

        // Log role removal
        self.audit_service.log_role_removed(ctx, &user, &role).await?;

        Ok(())
    }

    /// Get user roles
    pub async fn get_user_roles(&self, ctx: &ServiceContext, user_id: Uuid) -> AuthResult<Vec<UserRoleAssignment>> {
        let roles = self.user_repo.get_user_roles(user_id).await?;
        Ok(roles)
    }

    /// Get user permissions (aggregated from roles)
    pub async fn get_user_permissions(&self, ctx: &ServiceContext, user_id: Uuid) -> AuthResult<Vec<String>> {
        let permissions = self.user_repo.get_user_permissions(user_id).await?;
        Ok(permissions)
    }

    /// Check if user has specific permission
    pub async fn has_permission(&self, user_id: Uuid, permission: &str) -> AuthResult<bool> {
        self.user_repo.has_permission(user_id, permission).await
    }

    /// Update last login information
    pub async fn update_last_login(
        &self,
        ctx: &ServiceContext,
        user_id: Uuid,
        ip_address: Option<String>,
    ) -> AuthResult<()> {
        let mut user = self.get_user(ctx, user_id).await?;

        user.update_last_login(ip_address);

        self.user_repo.update(user).await?;

        Ok(())
    }

    /// Increment failed login attempts
    pub async fn increment_failed_login_attempts(&self, ctx: &ServiceContext, user_id: Uuid) -> AuthResult<()> {
        let mut user = self.get_user(ctx, user_id).await?;

        user.increment_failed_login_attempts();

        self.user_repo.update(user).await?;

        Ok(())
    }

    /// Get user profile (safe for public display)
    pub async fn get_user_profile(&self, ctx: &ServiceContext, user_id: Uuid) -> AuthResult<UserProfile> {
        let user = self.get_user(ctx, user_id).await?;
        Ok(user.to_profile())
    }

    /// Search users by query
    pub async fn search_users_by_query(
        &self,
        ctx: &ServiceContext,
        query: &str,
        limit: usize,
    ) -> AuthResult<Vec<UserProfile>> {
        let users = self.user_repo.search_by_query(ctx.tenant_id, query, limit).await?;
        let profiles = users.into_iter().map(|u| u.to_profile()).collect();
        Ok(profiles)
    }
}

impl Clone for UserService {
    fn clone(&self) -> Self {
        Self {
            user_repo: self.user_repo.clone(),
            role_repo: self.role_repo.clone(),
            permission_repo: self.permission_repo.clone(),
            password_service: self.password_service.clone(),
            audit_service: self.audit_service.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repositories::MockUserRepository;
    use std::sync::Arc;

    // Test implementations would go here
    // This would require setting up mock repositories and services
}
