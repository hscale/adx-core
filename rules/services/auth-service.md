# 🛡️ Authentication Service Development Rules

## Service Mission

> **"Zero-trust authentication with enterprise-grade security and sub-50ms response times."**

The Auth Service is the security foundation of ADX Core, handling all authentication, authorization, and security enforcement.

## 🎯 Implementation Requirements

### 1. Service Architecture
```rust
// ✅ REQUIRED: Auth service structure
pub struct AuthService {
    // Core dependencies
    db: Arc<DatabaseManager>,
    redis: Arc<RedisManager>,
    temporal: Arc<TemporalClient>,
    
    // Security components
    jwt_service: Arc<JwtService>,
    password_hasher: Arc<PasswordHasher>,
    mfa_service: Arc<MfaService>,
    
    // Performance components
    permission_cache: Arc<PermissionCache>,
    rate_limiter: Arc<RateLimiter>,
    
    // Configuration
    config: Arc<AuthConfig>,
}

#[derive(Debug, Clone)]
pub struct AuthConfig {
    // JWT Configuration
    pub jwt_secret: String,
    pub jwt_expiry_minutes: u32,
    pub refresh_token_expiry_days: u32,
    
    // Security policies
    pub password_min_length: usize,
    pub password_require_special: bool,
    pub mfa_required_for_admin: bool,
    pub session_timeout_minutes: u32,
    
    // Rate limiting
    pub auth_attempts_per_minute: u32,
    pub token_requests_per_minute: u32,
    
    // Performance
    pub permission_cache_ttl_seconds: u64,
    pub role_cache_ttl_seconds: u64,
}
```

### 2. Authentication Endpoints
```rust
// ✅ REQUIRED: Login workflow with comprehensive security
#[workflow]
pub async fn user_login_workflow(
    ctx: &mut WfContext,
    input: LoginRequest,
) -> WorkflowResult<LoginResponse> {
    let workflow_start = ctx.now();
    
    tracing::info!(
        email = %input.email,
        tenant_id = %input.tenant_id,
        ip_address = %input.ip_address,
        user_agent = %input.user_agent,
        "User login attempt started"
    );
    
    // Step 1: Rate limiting check
    let rate_check = ctx.activity(
        check_login_rate_limit_activity,
        RateLimitCheck {
            identifier: input.email.clone(),
            ip_address: input.ip_address.clone(),
            tenant_id: input.tenant_id,
        }
    ).await?;
    
    if rate_check.is_exceeded {
        tracing::warn!(
            email = %input.email,
            ip_address = %input.ip_address,
            "Login rate limit exceeded"
        );
        
        // Security event logging
        ctx.activity(
            log_security_event_activity,
            SecurityEvent {
                event_type: SecurityEventType::RateLimitExceeded,
                user_identifier: input.email.clone(),
                ip_address: input.ip_address.clone(),
                tenant_id: input.tenant_id,
                details: serde_json::json!({
                    "rate_limit_type": "login_attempts",
                    "attempts": rate_check.current_count
                }),
            }
        ).await?;
        
        return Err(WorkflowError::RateLimitExceeded(rate_check.retry_after));
    }
    
    // Step 2: User lookup and password verification
    let auth_result = ctx.activity(
        authenticate_user_activity,
        UserAuthenticationInput {
            email: input.email.clone(),
            password: input.password.clone(),
            tenant_id: input.tenant_id,
        }
    ).await?;
    
    if !auth_result.is_valid {
        // Log failed authentication attempt
        ctx.activity(
            log_failed_auth_attempt_activity,
            FailedAuthAttempt {
                email: input.email.clone(),
                ip_address: input.ip_address.clone(),
                tenant_id: input.tenant_id,
                failure_reason: auth_result.failure_reason.clone(),
                timestamp: ctx.now(),
            }
        ).await?;
        
        // Check for suspicious activity (too many failures)
        ctx.activity(
            check_suspicious_activity_activity,
            SuspiciousActivityCheck {
                email: input.email.clone(),
                ip_address: input.ip_address.clone(),
                tenant_id: input.tenant_id,
            }
        ).await?;
        
        return Err(WorkflowError::AuthenticationFailed(auth_result.failure_reason));
    }
    
    let user = auth_result.user.unwrap();
    
    // Step 3: Multi-factor authentication (if required)
    let mfa_result = if user.mfa_enabled || auth_result.requires_mfa {
        let mfa_check = ctx.activity(
            verify_mfa_activity,
            MfaVerificationInput {
                user_id: user.id,
                tenant_id: input.tenant_id,
                mfa_code: input.mfa_code,
                backup_code: input.backup_code,
            }
        ).await?;
        
        if !mfa_check.is_valid {
            tracing::warn!(
                user_id = %user.id,
                "MFA verification failed"
            );
            
            return Err(WorkflowError::MfaVerificationFailed);
        }
        
        Some(mfa_check)
    } else {
        None
    };
    
    // Step 4: Generate JWT tokens
    let token_result = ctx.activity(
        generate_jwt_tokens_activity,
        TokenGenerationInput {
            user_id: user.id,
            tenant_id: input.tenant_id,
            email: user.email.clone(),
            roles: user.roles.clone(),
            permissions: auth_result.permissions,
            session_data: SessionData {
                ip_address: input.ip_address.clone(),
                user_agent: input.user_agent.clone(),
                login_time: ctx.now(),
                mfa_verified: mfa_result.is_some(),
            },
        }
    ).await?;
    
    // Step 5: Create user session
    ctx.activity(
        create_user_session_activity,
        UserSession {
            session_id: token_result.session_id,
            user_id: user.id,
            tenant_id: input.tenant_id,
            ip_address: input.ip_address.clone(),
            user_agent: input.user_agent.clone(),
            created_at: ctx.now(),
            expires_at: ctx.now() + Duration::minutes(input.session_duration_minutes as i64),
        }
    ).await?;
    
    // Step 6: Log successful authentication
    ctx.activity(
        log_successful_auth_activity,
        SuccessfulAuthEvent {
            user_id: user.id,
            tenant_id: input.tenant_id,
            ip_address: input.ip_address.clone(),
            user_agent: input.user_agent.clone(),
            mfa_used: mfa_result.is_some(),
            session_id: token_result.session_id,
            timestamp: ctx.now(),
        }
    ).await?;
    
    let workflow_duration = ctx.now() - workflow_start;
    
    tracing::info!(
        user_id = %user.id,
        tenant_id = %input.tenant_id,
        duration_ms = workflow_duration.num_milliseconds(),
        "User login completed successfully"
    );
    
    Ok(LoginResponse {
        access_token: token_result.access_token,
        refresh_token: token_result.refresh_token,
        expires_in: token_result.expires_in,
        user: UserProfile {
            id: user.id,
            email: user.email,
            name: user.name,
            roles: user.roles,
            tenant_id: input.tenant_id,
        },
        session_id: token_result.session_id,
    })
}

// ✅ REQUIRED: Fast authentication endpoint
pub async fn authenticate_token(
    State(state): State<AppState>,
    TypedHeader(authorization): TypedHeader<Authorization<Bearer>>,
) -> Result<Json<TokenValidationResponse>, AuthError> {
    let start = Instant::now();
    
    // Fast path: validate JWT without workflow (< 30ms requirement)
    let token = authorization.token();
    
    let claims = state.jwt_service
        .validate_token(token)
        .await
        .map_err(|e| {
            tracing::warn!(error = %e, "JWT validation failed");
            AuthError::InvalidToken
        })?;
    
    // Check if user is still active (cached lookup)
    let user_status = state.permission_cache
        .get_user_status(claims.user_id, claims.tenant_id)
        .await?;
    
    if !user_status.is_active {
        return Err(AuthError::UserInactive);
    }
    
    let duration = start.elapsed();
    
    // Performance monitoring
    metrics::histogram!("auth_token_validation_ms", duration.as_millis() as f64);
    
    if duration > Duration::from_millis(30) {
        tracing::warn!(
            duration_ms = duration.as_millis(),
            "Slow token validation detected"
        );
    }
    
    Ok(Json(TokenValidationResponse {
        valid: true,
        user_id: claims.user_id,
        tenant_id: claims.tenant_id,
        roles: claims.roles,
        expires_at: claims.exp,
    }))
}
```

### 3. Authorization Implementation
```rust
// ✅ REQUIRED: High-performance permission checking
#[activity]
pub async fn check_permission_activity(
    input: PermissionCheckInput,
) -> Result<PermissionCheckResult, ActivityError> {
    let activity_start = Instant::now();
    
    // Step 1: Validate tenant isolation
    if input.user_tenant_id != input.resource_tenant_id {
        tracing::security_event!(
            event = "cross_tenant_permission_attempt",
            user_id = %input.user_id,
            user_tenant = %input.user_tenant_id,
            resource_tenant = %input.resource_tenant_id,
            resource = %input.resource,
            action = %input.action
        );
        
        return Ok(PermissionCheckResult {
            is_allowed: false,
            reason: "Cross-tenant access denied".to_string(),
            matched_permissions: vec![],
            cache_hit: false,
        });
    }
    
    // Step 2: Check cache first (< 1ms)
    let cache_key = format!(
        "permission:{}:{}:{}:{}",
        input.user_id, input.resource_tenant_id, input.resource, input.action
    );
    
    if let Ok(cached_result) = PERMISSION_CACHE.get::<bool>(&cache_key).await {
        let duration = activity_start.elapsed();
        metrics::histogram!("permission_check_duration_ms", duration.as_millis() as f64)
            .with_tag("cache_hit", "true");
        
        return Ok(PermissionCheckResult {
            is_allowed: cached_result,
            reason: if cached_result { "Cached permission" } else { "Cached denial" }.to_string(),
            matched_permissions: vec![], // Don't return full permissions for cached results
            cache_hit: true,
        });
    }
    
    // Step 3: Get user roles (with caching)
    let user_roles = get_user_roles_cached(input.user_id, input.resource_tenant_id).await?;
    
    // Step 4: Get permissions for roles
    let role_permissions = get_role_permissions_cached(&user_roles).await?;
    
    // Step 5: Evaluate permissions
    let mut matched_permissions = Vec::new();
    let mut is_allowed = false;
    
    for permission in role_permissions {
        if permission.resource_pattern.matches(&input.resource) && 
           permission.actions.contains(&input.action) {
            
            // Evaluate conditions if present
            if let Some(conditions) = &permission.conditions {
                if evaluate_permission_conditions(conditions, &input.context).await? {
                    matched_permissions.push(permission.clone());
                    is_allowed = true;
                }
            } else {
                matched_permissions.push(permission.clone());
                is_allowed = true;
            }
        }
    }
    
    // Step 6: Cache the result (5-minute TTL)
    PERMISSION_CACHE.set_with_ttl(&cache_key, &is_allowed, 300).await?;
    
    // Step 7: Audit log permission check
    audit_permission_check(
        input.user_id,
        input.resource_tenant_id,
        &input.resource,
        &input.action,
        is_allowed,
        &matched_permissions,
    ).await?;
    
    let duration = activity_start.elapsed();
    metrics::histogram!("permission_check_duration_ms", duration.as_millis() as f64)
        .with_tag("cache_hit", "false");
    
    // Performance alert if too slow
    if duration > Duration::from_millis(10) {
        tracing::warn!(
            duration_ms = duration.as_millis(),
            user_id = %input.user_id,
            resource = %input.resource,
            "Slow permission check detected"
        );
    }
    
    Ok(PermissionCheckResult {
        is_allowed,
        reason: if is_allowed {
            format!("Granted by {} permissions", matched_permissions.len())
        } else {
            "No matching permissions found".to_string()
        },
        matched_permissions,
        cache_hit: false,
    })
}

// ✅ REQUIRED: Role assignment workflow
#[workflow]
pub async fn assign_role_workflow(
    ctx: &mut WfContext,
    input: RoleAssignmentInput,
) -> WorkflowResult<RoleAssignmentOutput> {
    // Step 1: Validate permissions to assign roles
    let permission_check = ctx.activity(
        check_permission_activity,
        PermissionCheckInput {
            user_id: input.assigned_by,
            user_tenant_id: input.tenant_id,
            resource_tenant_id: input.tenant_id,
            resource: format!("role:{}", input.role_id),
            action: "assign".to_string(),
            context: serde_json::json!({
                "target_user": input.user_id,
                "role": input.role_id
            }),
        }
    ).await?;
    
    if !permission_check.is_allowed {
        return Err(WorkflowError::PermissionDenied(
            "Insufficient permissions to assign role".to_string()
        ));
    }
    
    // Step 2: Validate role exists and is active
    let role_validation = ctx.activity(
        validate_role_activity,
        RoleValidationInput {
            role_id: input.role_id,
            tenant_id: input.tenant_id,
        }
    ).await?;
    
    if !role_validation.is_valid {
        return Err(WorkflowError::InvalidRole(role_validation.reason));
    }
    
    // Step 3: Check if assignment requires approval
    if input.requires_approval && !input.auto_approve_conditions.is_empty() {
        // Start approval workflow
        let approval_result = ctx.start_child_workflow(
            role_approval_workflow,
            RoleApprovalInput {
                user_id: input.user_id,
                role_id: input.role_id,
                tenant_id: input.tenant_id,
                assigned_by: input.assigned_by,
                reason: input.reason.clone(),
                auto_approve_conditions: input.auto_approve_conditions.clone(),
            }
        ).await?;
        
        // Wait for approval decision
        let approval_decision = ctx.activity(
            wait_for_approval_activity,
            approval_result.workflow_id
        ).await?;
        
        if !approval_decision.approved {
            return Ok(RoleAssignmentOutput {
                status: AssignmentStatus::Rejected,
                reason: approval_decision.rejection_reason,
                effective_at: None,
                expires_at: input.expires_at,
            });
        }
    }
    
    // Step 4: Assign the role
    let assignment_result = ctx.activity(
        assign_role_to_user_activity,
        RoleAssignmentData {
            user_id: input.user_id,
            role_id: input.role_id,
            tenant_id: input.tenant_id,
            assigned_by: input.assigned_by,
            reason: input.reason.clone(),
            expires_at: input.expires_at,
        }
    ).await?;
    
    // Step 5: Clear permission caches for the user
    ctx.activity(
        invalidate_user_permission_cache_activity,
        (input.user_id, input.tenant_id)
    ).await?;
    
    // Step 6: Send notification
    ctx.activity(
        send_role_assignment_notification_activity,
        RoleAssignmentNotification {
            user_id: input.user_id,
            role_name: role_validation.role_name,
            assigned_by: input.assigned_by,
            effective_at: assignment_result.effective_at,
            expires_at: input.expires_at,
        }
    ).await?;
    
    // Step 7: Audit log the assignment
    ctx.activity(
        audit_role_assignment_activity,
        RoleAssignmentAudit {
            user_id: input.user_id,
            role_id: input.role_id,
            tenant_id: input.tenant_id,
            assigned_by: input.assigned_by,
            assignment_id: assignment_result.assignment_id,
            timestamp: ctx.now(),
        }
    ).await?;
    
    Ok(RoleAssignmentOutput {
        status: AssignmentStatus::Completed,
        reason: "Role assigned successfully".to_string(),
        effective_at: Some(assignment_result.effective_at),
        expires_at: input.expires_at,
    })
}
```

### 4. Security Monitoring
```rust
// ✅ REQUIRED: Real-time security monitoring
#[workflow]
pub async fn security_monitoring_workflow(
    ctx: &mut WfContext,
    _: (),
) -> WorkflowResult<()> {
    // Continuous security monitoring loop
    loop {
        // Check for suspicious authentication patterns
        let auth_analysis = ctx.activity(
            analyze_authentication_patterns_activity,
            AuthPatternAnalysisInput {
                time_window_minutes: 5,
                analysis_timestamp: ctx.now(),
            }
        ).await?;
        
        if !auth_analysis.suspicious_patterns.is_empty() {
            // Alert security team
            ctx.activity(
                send_security_alert_activity,
                SecurityAlert {
                    alert_type: SecurityAlertType::SuspiciousAuthPatterns,
                    severity: auth_analysis.severity,
                    details: auth_analysis.suspicious_patterns,
                    timestamp: ctx.now(),
                }
            ).await?;
        }
        
        // Check for permission anomalies
        let permission_analysis = ctx.activity(
            analyze_permission_patterns_activity,
            PermissionPatternAnalysisInput {
                time_window_minutes: 5,
                analysis_timestamp: ctx.now(),
            }
        ).await?;
        
        if !permission_analysis.anomalies.is_empty() {
            ctx.activity(
                send_security_alert_activity,
                SecurityAlert {
                    alert_type: SecurityAlertType::PermissionAnomalies,
                    severity: permission_analysis.severity,
                    details: permission_analysis.anomalies,
                    timestamp: ctx.now(),
                }
            ).await?;
        }
        
        // Check rate limit violations
        let rate_limit_analysis = ctx.activity(
            analyze_rate_limit_violations_activity,
            RateLimitAnalysisInput {
                time_window_minutes: 5,
                analysis_timestamp: ctx.now(),
            }
        ).await?;
        
        if rate_limit_analysis.violation_count > 10 {
            ctx.activity(
                send_security_alert_activity,
                SecurityAlert {
                    alert_type: SecurityAlertType::RateLimitViolations,
                    severity: SecuritySeverity::Medium,
                    details: serde_json::json!({
                        "violation_count": rate_limit_analysis.violation_count,
                        "top_violators": rate_limit_analysis.top_violators
                    }),
                    timestamp: ctx.now(),
                }
            ).await?;
        }
        
        // Wait 5 minutes before next analysis
        ctx.timer(Duration::minutes(5)).await?;
    }
}
```

## 🔧 Performance Requirements

### Response Time Targets
- **Token Validation**: < 30ms (p95)
- **Login Workflow**: < 500ms (p95)
- **Permission Check**: < 10ms (p95)
- **Role Assignment**: < 200ms (p95)

### Caching Strategy
- **Permissions**: 5-minute TTL
- **User Roles**: 10-minute TTL
- **JWT Tokens**: Until expiry
- **Rate Limits**: 1-minute windows

### Security Monitoring
- **Failed Logins**: Alert after 5 failures in 5 minutes
- **Permission Denials**: Alert after 10 denials in 1 minute
- **Cross-tenant Attempts**: Immediate alert
- **Privilege Escalation**: Immediate alert

---

**Security is the foundation. Every auth decision must be fast, secure, and auditable!** 🛡️
