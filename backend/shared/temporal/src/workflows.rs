//! Common workflow patterns and utilities for Temporal orchestration

use crate::{TemporalError, TemporalResult};
use adx_shared_types::{EntityId, Timestamp};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::Duration;
use temporal_sdk::{WfContext, WorkflowResult};

/// Base trait for all ADX workflows
#[async_trait]
pub trait AdxWorkflow {
    /// Workflow name identifier
    fn name() -> &'static str
    where
        Self: Sized;

    /// Workflow version for compatibility
    fn version() -> &'static str
    where
        Self: Sized,
    {
        "1.0"
    }

    /// Execute the workflow with context
    async fn execute(&self, ctx: &WfContext) -> WorkflowResult<serde_json::Value>;

    /// Validate workflow input before execution
    fn validate_input(&self, _input: &serde_json::Value) -> TemporalResult<()> {
        Ok(())
    }

    /// Get workflow timeout
    fn timeout(&self) -> Duration {
        Duration::from_secs(3600) // 1 hour default
    }

    /// Get workflow retry policy
    fn retry_policy(&self) -> Option<WorkflowRetryPolicy> {
        None
    }
}

/// Workflow execution context with ADX-specific metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdxWorkflowContext {
    /// Tenant ID for multi-tenant isolation
    pub tenant_id: EntityId,
    /// User ID who initiated the workflow
    pub user_id: EntityId,
    /// Workflow execution ID
    pub workflow_execution_id: EntityId,
    /// Workflow name
    pub workflow_name: String,
    /// Workflow start time
    pub started_at: Timestamp,
    /// Custom metadata
    pub metadata: HashMap<String, serde_json::Value>,
    /// Current step in workflow
    pub current_step: u32,
    /// Total steps in workflow
    pub total_steps: u32,
}

impl AdxWorkflowContext {
    /// Create a new workflow context
    pub fn new(
        tenant_id: EntityId,
        user_id: EntityId,
        workflow_execution_id: EntityId,
        workflow_name: String,
    ) -> Self {
        Self {
            tenant_id,
            user_id,
            workflow_execution_id,
            workflow_name,
            started_at: chrono::Utc::now(),
            metadata: HashMap::new(),
            current_step: 0,
            total_steps: 1,
        }
    }

    /// Add metadata to the context
    pub fn with_metadata(mut self, key: String, value: serde_json::Value) -> Self {
        self.metadata.insert(key, value);
        self
    }

    /// Set total steps for progress tracking
    pub fn with_total_steps(mut self, total_steps: u32) -> Self {
        self.total_steps = total_steps;
        self
    }

    /// Update current step
    pub fn set_current_step(&mut self, step: u32) {
        self.current_step = step;
    }

    /// Get workflow progress as percentage
    pub fn progress_percentage(&self) -> f64 {
        if self.total_steps == 0 {
            0.0
        } else {
            (self.current_step as f64 / self.total_steps as f64) * 100.0
        }
    }

    /// Check if workflow is complete
    pub fn is_complete(&self) -> bool {
        self.current_step >= self.total_steps
    }
}

/// Workflow retry policy
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowRetryPolicy {
    /// Maximum number of attempts
    pub max_attempts: u32,
    /// Initial retry interval
    pub initial_interval: Duration,
    /// Backoff coefficient
    pub backoff_coefficient: f64,
    /// Maximum retry interval
    pub maximum_interval: Duration,
    /// Non-retryable error types
    pub non_retryable_error_types: Vec<String>,
}

impl Default for WorkflowRetryPolicy {
    fn default() -> Self {
        Self {
            max_attempts: 3,
            initial_interval: Duration::from_secs(1),
            backoff_coefficient: 2.0,
            maximum_interval: Duration::from_secs(60),
            non_retryable_error_types: vec![],
        }
    }
}

/// User onboarding workflow
pub struct UserOnboardingWorkflow;

#[derive(Debug, Serialize, Deserialize)]
pub struct UserOnboardingInput {
    pub tenant_id: EntityId,
    pub user_id: EntityId,
    pub email: String,
    pub display_name: String,
    pub send_welcome_email: bool,
    pub setup_preferences: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserOnboardingOutput {
    pub user_id: EntityId,
    pub onboarding_complete: bool,
    pub steps_completed: Vec<String>,
    pub welcome_email_sent: bool,
    pub preferences_setup: bool,
    pub completed_at: Timestamp,
}

#[async_trait]
impl AdxWorkflow for UserOnboardingWorkflow {
    fn name() -> &'static str {
        "user_onboarding"
    }

    async fn execute(&self, ctx: &WfContext) -> WorkflowResult<serde_json::Value> {
        let input: UserOnboardingInput = ctx.get_input()?;
        let mut steps_completed = Vec::new();

        // Step 1: Create user profile
        let create_profile_result = ctx
            .activity(
                "database_operation",
                serde_json::json!({
                    "operation": "Insert",
                    "table": "user_profiles",
                    "data": {
                        "user_id": input.user_id,
                        "display_name": input.display_name,
                        "email": input.email,
                        "tenant_id": input.tenant_id
                    },
                    "tenant_id": input.tenant_id
                }),
                Default::default(),
            )
            .await?;

        steps_completed.push("create_profile".to_string());

        // Step 2: Send welcome email (if requested)
        let mut welcome_email_sent = false;
        if input.send_welcome_email {
            let email_result = ctx
                .activity(
                    "email_notification",
                    serde_json::json!({
                        "to": [input.email],
                        "subject": "Welcome to ADX CORE",
                        "body": format!("Welcome {}, your account has been created!", input.display_name),
                        "html_body": format!("<h1>Welcome {}</h1><p>Your account has been created successfully!</p>", input.display_name)
                    }),
                    Default::default(),
                )
                .await?;

            welcome_email_sent = true;
            steps_completed.push("send_welcome_email".to_string());
        }

        // Step 3: Setup default preferences (if requested)
        let mut preferences_setup = false;
        if input.setup_preferences {
            let preferences_result = ctx
                .activity(
                    "database_operation",
                    serde_json::json!({
                        "operation": "Insert",
                        "table": "user_preferences",
                        "data": {
                            "user_id": input.user_id,
                            "tenant_id": input.tenant_id,
                            "language": "en",
                            "timezone": "UTC",
                            "theme": "light"
                        },
                        "tenant_id": input.tenant_id
                    }),
                    Default::default(),
                )
                .await?;

            preferences_setup = true;
            steps_completed.push("setup_preferences".to_string());
        }

        // Step 4: Record onboarding completion
        let completion_result = ctx
            .activity(
                "database_operation",
                serde_json::json!({
                    "operation": "Update",
                    "table": "users",
                    "data": {
                        "onboarding_completed": true,
                        "onboarding_completed_at": chrono::Utc::now()
                    },
                    "conditions": {
                        "id": input.user_id,
                        "tenant_id": input.tenant_id
                    },
                    "tenant_id": input.tenant_id
                }),
                Default::default(),
            )
            .await?;

        steps_completed.push("record_completion".to_string());

        let output = UserOnboardingOutput {
            user_id: input.user_id,
            onboarding_complete: true,
            steps_completed,
            welcome_email_sent,
            preferences_setup,
            completed_at: chrono::Utc::now(),
        };

        Ok(serde_json::to_value(output)?)
    }

    fn validate_input(&self, input: &serde_json::Value) -> TemporalResult<()> {
        let onboarding_input: UserOnboardingInput = serde_json::from_value(input.clone())
            .map_err(|e| TemporalError::SerializationError(e.to_string()))?;

        if onboarding_input.tenant_id.is_nil() {
            return Err(TemporalError::WorkflowError(
                "Tenant ID is required".to_string(),
            ));
        }

        if onboarding_input.user_id.is_nil() {
            return Err(TemporalError::WorkflowError(
                "User ID is required".to_string(),
            ));
        }

        if onboarding_input.email.trim().is_empty() {
            return Err(TemporalError::WorkflowError(
                "Email is required".to_string(),
            ));
        }

        Ok(())
    }

    fn timeout(&self) -> Duration {
        Duration::from_secs(600) // 10 minutes
    }
}

/// File processing workflow
pub struct FileProcessingWorkflow;

#[derive(Debug, Serialize, Deserialize)]
pub struct FileProcessingInput {
    pub tenant_id: EntityId,
    pub user_id: EntityId,
    pub file_id: EntityId,
    pub file_path: String,
    pub processing_options: FileProcessingOptions,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FileProcessingOptions {
    pub virus_scan: bool,
    pub generate_thumbnails: bool,
    pub extract_metadata: bool,
    pub convert_format: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FileProcessingOutput {
    pub file_id: EntityId,
    pub processing_complete: bool,
    pub virus_scan_result: Option<serde_json::Value>,
    pub thumbnails_generated: bool,
    pub metadata_extracted: Option<serde_json::Value>,
    pub format_converted: bool,
    pub processing_time_ms: u64,
    pub completed_at: Timestamp,
}

#[async_trait]
impl AdxWorkflow for FileProcessingWorkflow {
    fn name() -> &'static str {
        "file_processing"
    }

    async fn execute(&self, ctx: &WfContext) -> WorkflowResult<serde_json::Value> {
        let input: FileProcessingInput = ctx.get_input()?;
        let start_time = std::time::Instant::now();

        let mut virus_scan_result = None;
        let mut thumbnails_generated = false;
        let mut metadata_extracted = None;
        let mut format_converted = false;

        // Step 1: Virus scan (if enabled)
        if input.processing_options.virus_scan {
            let scan_result = ctx
                .activity(
                    "file_processing",
                    serde_json::json!({
                        "file_id": input.file_id,
                        "file_path": input.file_path,
                        "processing_type": "VirusScan",
                        "tenant_id": input.tenant_id
                    }),
                    Default::default(),
                )
                .await?;

            virus_scan_result = Some(scan_result);

            // If virus detected, stop processing
            if let Some(result) = &virus_scan_result {
                if let Some(clean) = result.get("processing_result")
                    .and_then(|r| r.get("clean"))
                    .and_then(|c| c.as_bool())
                {
                    if !clean {
                        return Err(temporal_sdk::WorkflowError::ApplicationError {
                            error_type: "VirusDetected".to_string(),
                            message: "Virus detected in file, processing stopped".to_string(),
                            non_retryable: true,
                        });
                    }
                }
            }
        }

        // Step 2: Generate thumbnails (if enabled)
        if input.processing_options.generate_thumbnails {
            let thumbnail_result = ctx
                .activity(
                    "file_processing",
                    serde_json::json!({
                        "file_id": input.file_id,
                        "file_path": input.file_path,
                        "processing_type": "ThumbnailGeneration",
                        "tenant_id": input.tenant_id
                    }),
                    Default::default(),
                )
                .await?;

            thumbnails_generated = true;
        }

        // Step 3: Extract metadata (if enabled)
        if input.processing_options.extract_metadata {
            let metadata_result = ctx
                .activity(
                    "file_processing",
                    serde_json::json!({
                        "file_id": input.file_id,
                        "file_path": input.file_path,
                        "processing_type": "MetadataExtraction",
                        "tenant_id": input.tenant_id
                    }),
                    Default::default(),
                )
                .await?;

            metadata_extracted = Some(metadata_result);
        }

        // Step 4: Format conversion (if specified)
        if let Some(target_format) = &input.processing_options.convert_format {
            let conversion_result = ctx
                .activity(
                    "file_processing",
                    serde_json::json!({
                        "file_id": input.file_id,
                        "file_path": input.file_path,
                        "processing_type": {
                            "FormatConversion": {
                                "target_format": target_format
                            }
                        },
                        "tenant_id": input.tenant_id
                    }),
                    Default::default(),
                )
                .await?;

            format_converted = true;
        }

        // Step 5: Update file status
        let update_result = ctx
            .activity(
                "database_operation",
                serde_json::json!({
                    "operation": "Update",
                    "table": "files",
                    "data": {
                        "status": "Available",
                        "processing_completed_at": chrono::Utc::now()
                    },
                    "conditions": {
                        "id": input.file_id,
                        "tenant_id": input.tenant_id
                    },
                    "tenant_id": input.tenant_id
                }),
                Default::default(),
            )
            .await?;

        let processing_time_ms = start_time.elapsed().as_millis() as u64;

        let output = FileProcessingOutput {
            file_id: input.file_id,
            processing_complete: true,
            virus_scan_result,
            thumbnails_generated,
            metadata_extracted,
            format_converted,
            processing_time_ms,
            completed_at: chrono::Utc::now(),
        };

        Ok(serde_json::to_value(output)?)
    }

    fn validate_input(&self, input: &serde_json::Value) -> TemporalResult<()> {
        let file_input: FileProcessingInput = serde_json::from_value(input.clone())
            .map_err(|e| TemporalError::SerializationError(e.to_string()))?;

        if file_input.tenant_id.is_nil() {
            return Err(TemporalError::WorkflowError(
                "Tenant ID is required".to_string(),
            ));
        }

        if file_input.file_id.is_nil() {
            return Err(TemporalError::WorkflowError(
                "File ID is required".to_string(),
            ));
        }

        if file_input.file_path.trim().is_empty() {
            return Err(TemporalError::WorkflowError(
                "File path is required".to_string(),
            ));
        }

        Ok(())
    }

    fn timeout(&self) -> Duration {
        Duration::from_secs(1800) // 30 minutes
    }
}

/// Tenant provisioning workflow
pub struct TenantProvisioningWorkflow;

#[derive(Debug, Serialize, Deserialize)]
pub struct TenantProvisioningInput {
    pub tenant_id: EntityId,
    pub tenant_name: String,
    pub owner_email: String,
    pub owner_display_name: String,
    pub subscription_plan: String,
    pub features: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TenantProvisioningOutput {
    pub tenant_id: EntityId,
    pub provisioning_complete: bool,
    pub database_schema_created: bool,
    pub owner_account_created: bool,
    pub default_settings_applied: bool,
    pub welcome_email_sent: bool,
    pub completed_at: Timestamp,
}

#[async_trait]
impl AdxWorkflow for TenantProvisioningWorkflow {
    fn name() -> &'static str {
        "tenant_provisioning"
    }

    async fn execute(&self, ctx: &WfContext) -> WorkflowResult<serde_json::Value> {
        let input: TenantProvisioningInput = ctx.get_input()?;

        // Step 1: Create tenant database schema
        let schema_result = ctx
            .activity(
                "database_operation",
                serde_json::json!({
                    "operation": "Insert",
                    "table": "tenants",
                    "data": {
                        "id": input.tenant_id,
                        "name": input.tenant_name,
                        "subscription_plan": input.subscription_plan,
                        "is_active": true,
                        "created_at": chrono::Utc::now()
                    },
                    "tenant_id": input.tenant_id
                }),
                Default::default(),
            )
            .await?;

        // Step 2: Create owner account
        let owner_user_id = uuid::Uuid::new_v4();
        let owner_result = ctx
            .activity(
                "database_operation",
                serde_json::json!({
                    "operation": "Insert",
                    "table": "users",
                    "data": {
                        "id": owner_user_id,
                        "tenant_id": input.tenant_id,
                        "email": input.owner_email,
                        "display_name": input.owner_display_name,
                        "is_admin": true,
                        "email_verified": false,
                        "is_active": true,
                        "created_at": chrono::Utc::now()
                    },
                    "tenant_id": input.tenant_id
                }),
                Default::default(),
            )
            .await?;

        // Step 3: Apply default tenant settings
        let settings_result = ctx
            .activity(
                "database_operation",
                serde_json::json!({
                    "operation": "Insert",
                    "table": "tenant_settings",
                    "data": {
                        "tenant_id": input.tenant_id,
                        "general": {
                            "timezone": "UTC",
                            "language": "en",
                            "currency": "USD"
                        },
                        "security": {
                            "require_mfa": false,
                            "password_min_length": 8,
                            "session_timeout_minutes": 480
                        },
                        "features": input.features
                    },
                    "tenant_id": input.tenant_id
                }),
                Default::default(),
            )
            .await?;

        // Step 4: Send welcome email to owner
        let welcome_email_result = ctx
            .activity(
                "email_notification",
                serde_json::json!({
                    "to": [input.owner_email],
                    "subject": "Welcome to ADX CORE - Your Tenant is Ready!",
                    "body": format!("Hello {},\n\nYour ADX CORE tenant '{}' has been successfully provisioned and is ready to use!", input.owner_display_name, input.tenant_name),
                    "html_body": format!("<h1>Welcome to ADX CORE</h1><p>Hello {},</p><p>Your tenant <strong>{}</strong> has been successfully provisioned and is ready to use!</p>", input.owner_display_name, input.tenant_name)
                }),
                Default::default(),
            )
            .await?;

        let output = TenantProvisioningOutput {
            tenant_id: input.tenant_id,
            provisioning_complete: true,
            database_schema_created: true,
            owner_account_created: true,
            default_settings_applied: true,
            welcome_email_sent: true,
            completed_at: chrono::Utc::now(),
        };

        Ok(serde_json::to_value(output)?)
    }

    fn validate_input(&self, input: &serde_json::Value) -> TemporalResult<()> {
        let tenant_input: TenantProvisioningInput = serde_json::from_value(input.clone())
            .map_err(|e| TemporalError::SerializationError(e.to_string()))?;

        if tenant_input.tenant_id.is_nil() {
            return Err(TemporalError::WorkflowError(
                "Tenant ID is required".to_string(),
            ));
        }

        if tenant_input.tenant_name.trim().is_empty() {
            return Err(TemporalError::WorkflowError(
                "Tenant name is required".to_string(),
            ));
        }

        if tenant_input.owner_email.trim().is_empty() {
            return Err(TemporalError::WorkflowError(
                "Owner email is required".to_string(),
            ));
        }

        Ok(())
    }

    fn timeout(&self) -> Duration {
        Duration::from_secs(900) // 15 minutes
    }
}

/// Workflow registry for managing available workflows
pub struct WorkflowRegistry {
    workflows: HashMap<String, Box<dyn AdxWorkflow + Send + Sync>>,
}

impl WorkflowRegistry {
    /// Create a new workflow registry
    pub fn new() -> Self {
        Self {
            workflows: HashMap::new(),
        }
    }

    /// Register a workflow
    pub fn register<T>(&mut self, workflow: T)
    where
        T: AdxWorkflow + Send + Sync + 'static,
    {
        let name = T::name().to_string();
        self.workflows.insert(name, Box::new(workflow));
    }

    /// Get a workflow by name
    pub fn get(&self, name: &str) -> Option<&Box<dyn AdxWorkflow + Send + Sync>> {
        self.workflows.get(name)
    }

    /// List all registered workflows
    pub fn list_workflows(&self) -> Vec<&String> {
        self.workflows.keys().collect()
    }

    /// Check if a workflow is registered
    pub fn contains(&self, name: &str) -> bool {
        self.workflows.contains_key(name)
    }
}

impl Default for WorkflowRegistry {
    fn default() -> Self {
        let mut registry = Self::new();

        // Register default workflows
        registry.register(UserOnboardingWorkflow);
        registry.register(FileProcessingWorkflow);
        registry.register(TenantProvisioningWorkflow);

        registry
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_adx_workflow_context() {
        let tenant_id = uuid::Uuid::new_v4();
        let user_id = uuid::Uuid::new_v4();
        let workflow_id = uuid::Uuid::new_v4();

        let mut ctx = AdxWorkflowContext::new(
            tenant_id,
            user_id,
            workflow_id,
            "test_workflow".to_string(),
        )
        .with_metadata("test_key".to_string(), serde_json::json!("test_value"))
        .with_total_steps(5);

        assert_eq!(ctx.tenant_id, tenant_id);
        assert_eq!(ctx.user_id, user_id);
        assert_eq!(ctx.workflow_execution_id, workflow_id);
        assert_eq!(ctx.workflow_name, "test_workflow");
        assert_eq!(ctx.current_step, 0);
        assert_eq!(ctx.total_steps, 5);
        assert!(!ctx.is_complete());
        assert_eq!(ctx.progress_percentage(), 0.0);

        ctx.set_current_step(3);
        assert_eq!(ctx.current_step, 3);
        assert_eq!(ctx.progress_percentage(), 60.0);
        assert!(!ctx.is_complete());

        ctx.set_current_step(5);
        assert!(ctx.is_complete());
        assert_eq!(ctx.progress_percentage(), 100.0);
    }

    #[test]
    fn test_user_onboarding_workflow_validation() {
        let workflow = UserOnboardingWorkflow;

        // Valid input
        let valid_input = serde_json::json!({
            "tenant_id": uuid::Uuid::new_v4(),
            "user_id": uuid::Uuid::new_v4(),
            "email": "test@example.com",
            "display_name": "Test User",
            "send_welcome_email": true,
            "setup_preferences": true
        });
        assert!(workflow.validate_input(&valid_input).is_ok());

        // Invalid input - nil tenant ID
        let invalid_input = serde_json::json!({
            "tenant_id": uuid::Uuid::nil(),
            "user_id": uuid::Uuid::new_v4(),
            "email": "test@example.com",
            "display_name": "Test User",
            "send_welcome_email": true,
            "setup_preferences": true
        });
        assert!(workflow.validate_input(&invalid_input).is_err());

        // Invalid input - empty email
        let invalid_input = serde_json::json!({
            "tenant_id": uuid::Uuid::new_v4(),
            "user_id": uuid::Uuid::new_v4(),
            "email": "",
            "display_name": "Test User",
            "send_welcome_email": true,
            "setup_preferences": true
        });
        assert!(workflow.validate_input(&invalid_input).is_err());
    }

    #[test]
    fn test_file_processing_workflow_validation() {
        let workflow = FileProcessingWorkflow;

        // Valid input
        let valid_input = serde_json::json!({
            "tenant_id": uuid::Uuid::new_v4(),
            "user_id": uuid::Uuid::new_v4(),
            "file_id": uuid::Uuid::new_v4(),
            "file_path": "/path/to/file.jpg",
            "processing_options": {
                "virus_scan": true,
                "generate_thumbnails": true,
                "extract_metadata": true,
                "convert_format": null
            }
        });
        assert!(workflow.validate_input(&valid_input).is_ok());

        // Invalid input - empty file path
        let invalid_input = serde_json::json!({
            "tenant_id": uuid::Uuid::new_v4(),
            "user_id": uuid::Uuid::new_v4(),
            "file_id": uuid::Uuid::new_v4(),
            "file_path": "",
            "processing_options": {
                "virus_scan": true,
                "generate_thumbnails": false,
                "extract_metadata": false,
                "convert_format": null
            }
        });
        assert!(workflow.validate_input(&invalid_input).is_err());
    }

    #[test]
    fn test_workflow_registry() {
        let mut registry = WorkflowRegistry::new();

        let user_workflow = UserOnboardingWorkflow;
        registry.register(user_workflow);

        assert!(registry.contains("user_onboarding"));
        assert!(!registry.contains("nonexistent_workflow"));

        let workflows = registry.list_workflows();
        assert_eq!(workflows.len(), 1);
        assert!(workflows.contains(&&"user_onboarding".to_string()));
    }

    #[test]
    fn test_workflow_retry_policy_default() {
        let policy = WorkflowRetryPolicy::default();
        assert_eq!(policy.max_attempts, 3);
        assert_eq!(policy.initial_interval, Duration::from_secs(1));
        assert_eq!(policy.backoff_coefficient, 2.0);
        assert_eq!(policy.maximum_interval, Duration::from_secs(60));
        assert!(policy.non_retryable_error_types.is_empty());
    }

    #[test]
    fn test_tenant_provisioning_workflow_validation() {
        let workflow = TenantProvisioningWorkflow;

        // Valid input
        let valid_input = serde_json::json!({
            "tenant_id": uuid::Uuid::new_v4(),
            "tenant_name": "Test Tenant",
            "owner_email": "owner@example.com",
            "owner_display_name": "Tenant Owner",
            "subscription_plan": "professional",
            "features": ["workflows", "files", "analytics"]
        });
        assert!(workflow.validate_input(&valid_input).is_ok());

        // Invalid input - empty tenant name
        let invalid_input = serde_json::json!({
            "tenant_id": uuid::Uuid::new_v4(),
            "tenant_name": "",
            "owner_email": "owner@example.com",
            "owner_display_name": "Tenant Owner",
            "subscription_plan": "professional",
            "features": ["workflows"]
        });
        assert!(workflow.validate_input(&invalid_input).is_err());
    }
}
