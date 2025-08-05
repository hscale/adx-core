# Workflow Orchestration Team Manual

## Team Objective

**Primary Goal**: Implement the core Temporal-First workflow orchestration system for MVP Foundation that handles all business processes as durable workflows, with focus on local development using Docker Desktop and cloud deployment readiness.

## Required Components

### MVP Core Workflows (Temporal-First)
- **User lifecycle workflows**: User onboarding, password reset, account deactivation
- **File processing workflows**: Upload processing, virus scanning, metadata extraction
- **Tenant management workflows**: Tenant provisioning, user invitations, billing setup
- **Notification workflows**: Email notifications, system alerts, user communications
- **System maintenance workflows**: Database cleanup, backup operations, health monitoring

### Temporal Integration Foundation
- **Local Temporal cluster**: Docker-based Temporal server for development
- **Workflow service**: Central service for workflow orchestration and management
- **Activity library**: Reusable activities for common operations
- **State management**: Durable workflow state with automatic recovery
- **Temporal UI integration**: Workflow monitoring and debugging interface

### Development Environment
- **Docker Desktop integration**: Temporal cluster running in local Docker environment
- **Hot reload support**: Development workflow for rapid iteration
- **Testing framework**: Unit and integration testing for workflows and activities
- **Debugging tools**: Local debugging with Temporal UI and logging
- **Development data**: Seed data and test scenarios for workflow development

## Code Guidelines

### MVP Temporal-First Principles
- **All business logic as workflows**: Every business operation implemented as a Temporal workflow
- **Durable execution**: Workflows survive service restarts and failures automatically
- **Local development focus**: Optimized for Docker Desktop with hot reload support
- **Simple state management**: Leverage Temporal's built-in state persistence
- **Cloud deployment ready**: Workflows designed to scale from local to cloud seamlessly

### Technology Stack (MVP)
- **Workflow Engine**: Temporal.io with Rust SDK (temporal-sdk-core)
- **Local Temporal**: Temporal server running in Docker Desktop
- **Database**: PostgreSQL for workflow metadata (shared with Temporal)
- **Development Tools**: Temporal UI for workflow monitoring and debugging
- **Serialization**: Serde JSON for workflow data (simple and debuggable)
- **Logging**: Structured logging with tracing for workflow observability

### Coding Standards
```rust
// MVP User Onboarding Workflow
#[workflow]
pub async fn user_onboarding_workflow(
    ctx: WorkflowContext,
    input: UserOnboardingInput,
) -> Result<UserOnboardingResult, WorkflowError> {
    info!("Starting user onboarding workflow for tenant: {}", input.tenant_id);
    
    // Step 1: Validate user data
    let validated_user = ctx.activity(ValidateUserDataActivity {
        user_data: input.user_data.clone(),
        tenant_id: input.tenant_id,
    }, ActivityOptions::default().with_timeout(Duration::from_secs(30))).await?;
    
    // Step 2: Create user account
    let user_account = ctx.activity(CreateUserAccountActivity {
        validated_data: validated_user,
        tenant_id: input.tenant_id,
    }, ActivityOptions::default().with_timeout(Duration::from_secs(60))).await?;
    
    // Step 3: Setup initial permissions
    let permissions = ctx.activity(SetupUserPermissionsActivity {
        user_id: user_account.user_id,
        tenant_id: input.tenant_id,
        initial_roles: input.initial_roles.unwrap_or_default(),
    }, ActivityOptions::default().with_timeout(Duration::from_secs(30))).await?;
    
    // Step 4: Send welcome email (with retry)
    let email_result = ctx.activity(SendWelcomeEmailActivity {
        user_id: user_account.user_id,
        email: user_account.email.clone(),
        tenant_name: input.tenant_name,
    }, ActivityOptions::default()
        .with_timeout(Duration::from_secs(30))
        .with_retry_policy(RetryPolicy::default().with_max_attempts(3))
    ).await?;
    
    // Step 5: Wait for email verification (with timeout)
    let verification_signal = ctx.wait_for_signal::<EmailVerificationSignal>(
        "email_verified",
        Duration::from_hours(24)
    ).await;
    
    let status = match verification_signal {
        Ok(_) => {
            info!("Email verified for user: {}", user_account.user_id);
            OnboardingStatus::Completed
        },
        Err(_) => {
            warn!("Email verification timeout for user: {}", user_account.user_id);
            OnboardingStatus::PendingVerification
        }
    };
    
    Ok(UserOnboardingResult {
        user_id: user_account.user_id,
        status,
        created_at: user_account.created_at,
    })
}
</parameter>

// MVP Activity Implementation Pattern
#[activity]
pub async fn send_welcome_email_activity(
    ctx: ActivityContext,
    data: SendWelcomeEmailActivity,
) -> Result<EmailResult, ActivityError> {
    info!("Sending welcome email to: {}", data.email);
    
    // Create email content
    let email_request = EmailRequest {
        to: data.email.clone(),
        subject: format!("Welcome to {}", data.tenant_name),
        template: "welcome_email".to_string(),
        variables: json!({
            "user_id": data.user_id,
            "tenant_name": data.tenant_name,
            "verification_link": format!("http://localhost:3000/verify/{}", data.user_id)
        }),
    };
    
    // Send email via notification service
    let notification_client = NotificationClient::new(&ctx.config().notification_service_url);
    
    match notification_client.send_email(email_request).await {
        Ok(result) => {
            info!("Welcome email sent successfully: {}", result.message_id);
            Ok(EmailResult {
                message_id: result.message_id,
                status: EmailStatus::Sent,
                sent_at: Utc::now(),
            })
        },
        Err(e) => {
            error!("Failed to send welcome email: {}", e);
            Err(ActivityError::EmailDeliveryFailed(e.to_string()))
        }
    }
}

// Activity data structures
#[derive(Debug, Serialize, Deserialize)]
pub struct SendWelcomeEmailActivity {
    pub user_id: Uuid,
    pub email: String,
    pub tenant_name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct EmailResult {
    pub message_id: String,
    pub status: EmailStatus,
    pub sent_at: DateTime<Utc>,
}
```

### Workflow Design Patterns
```rust
// Standard workflow input structure
#[derive(Debug, Serialize, Deserialize)]
pub struct StandardWorkflowInput<T> {
    pub context: WorkflowContext,
    pub data: T,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WorkflowContext {
    pub tenant_id: Uuid,
    pub user_id: Option<Uuid>,
    pub workflow_id: Uuid,
    pub execution_id: String,
    pub started_at: DateTime<Utc>,
}

// Workflow result structure
#[derive(Debug, Serialize, Deserialize)]
pub struct WorkflowResult<T> {
    pub status: WorkflowStatus,
    pub result: T,
    pub execution_time: Duration,
    pub steps_completed: u32,
    pub error: Option<String>,
}
```

## File Paths

### Workflow Service Structure
```
backend/services/workflow-service/
├── src/
│   ├── handlers/
│   │   ├── workflow.rs              # Workflow CRUD operations
│   │   ├── execution.rs             # Workflow execution management
│   │   ├── template.rs              # Template management
│   │   ├── monitoring.rs            # Workflow monitoring endpoints
│   │   └── scheduler.rs             # Workflow scheduling
│   ├── models/
│   │   ├── workflow.rs              # Workflow definition models
│   │   ├── execution.rs             # Execution state models
│   │   ├── template.rs              # Template models
│   │   ├── activity.rs              # Activity definition models
│   │   └── schedule.rs              # Scheduling models
│   ├── services/
│   │   ├── workflow_service.rs      # Core workflow logic
│   │   ├── template_service.rs      # Template management
│   │   ├── execution_service.rs     # Execution management
│   │   ├── scheduler_service.rs     # Scheduling logic
│   │   └── monitoring_service.rs    # Monitoring and metrics
│   ├── repositories/
│   │   ├── workflow_repository.rs   # Workflow persistence
│   │   ├── execution_repository.rs  # Execution history
│   │   ├── template_repository.rs   # Template storage
│   │   └── metrics_repository.rs    # Performance metrics
│   ├── workflows/
│   │   ├── user_management/
│   │   │   ├── user_onboarding.rs   # User onboarding workflow
│   │   │   ├── user_offboarding.rs  # User offboarding workflow
│   │   │   └── password_reset.rs    # Password reset workflow
│   │   ├── file_processing/
│   │   │   ├── file_upload.rs       # File upload processing
│   │   │   ├── virus_scanning.rs    # Virus scanning workflow
│   │   │   └── data_extraction.rs   # Data extraction workflow
│   │   ├── approval_processes/
│   │   │   ├── document_approval.rs # Document approval workflow
│   │   │   ├── budget_approval.rs   # Budget approval workflow
│   │   │   └── access_request.rs    # Access request workflow
│   │   ├── integration/
│   │   │   ├── data_sync.rs         # Data synchronization
│   │   │   ├── backup_process.rs    # Backup workflows
│   │   │   └── report_generation.rs # Report generation
│   │   └── common/
│   │       ├── notification.rs      # Notification workflows
│   │       ├── audit_logging.rs     # Audit logging workflows
│   │       └── cleanup.rs           # Cleanup workflows
│   ├── activities/
│   │   ├── email/
│   │   │   ├── send_email.rs        # Email sending activity
│   │   │   ├── send_sms.rs          # SMS sending activity
│   │   │   └── push_notification.rs # Push notification activity
│   │   ├── file/
│   │   │   ├── file_upload.rs       # File upload activity
│   │   │   ├── file_process.rs      # File processing activity
│   │   │   └── virus_scan.rs        # Virus scanning activity
│   │   ├── database/
│   │   │   ├── create_record.rs     # Database creation activity
│   │   │   ├── update_record.rs     # Database update activity
│   │   │   └── query_data.rs        # Data query activity
│   │   ├── integration/
│   │   │   ├── rest_call.rs         # REST API call activity
│   │   │   ├── webhook_call.rs      # Webhook call activity
│   │   │   └── ftp_transfer.rs      # FTP transfer activity
│   │   └── approval/
│   │       ├── request_approval.rs  # Approval request activity
│   │       ├── send_reminder.rs     # Reminder activity
│   │       └── escalate.rs          # Escalation activity
│   ├── templates/
│   │   ├── user_workflows/
│   │   │   ├── onboarding.json      # User onboarding template
│   │   │   └── offboarding.json     # User offboarding template
│   │   ├── document_workflows/
│   │   │   ├── approval_chain.json  # Document approval template
│   │   │   └── review_process.json  # Review process template
│   │   ├── integration_workflows/
│   │   │   ├── data_pipeline.json   # Data pipeline template
│   │   │   └── sync_process.json    # Synchronization template
│   │   └── custom/                  # Custom templates directory
│   ├── utils/
│   │   ├── workflow_builder.rs      # Workflow building utilities
│   │   ├── validation.rs            # Workflow validation
│   │   ├── serialization.rs         # Data serialization
│   │   └── monitoring.rs            # Monitoring utilities
│   ├── config/
│   │   ├── temporal.rs              # Temporal configuration
│   │   ├── workflows.rs             # Workflow settings
│   │   └── activities.rs            # Activity configuration
│   └── main.rs                      # Service entry point
├── migrations/
│   ├── 001_workflow_definitions.sql # Workflow definition tables
│   ├── 002_workflow_executions.sql  # Execution tracking tables
│   ├── 003_workflow_templates.sql   # Template storage tables
│   ├── 004_workflow_schedules.sql   # Scheduling tables
│   └── 005_workflow_metrics.sql     # Performance metrics tables
├── tests/
│   ├── integration/
│   │   ├── workflow_execution_test.rs   # End-to-end workflow tests
│   │   ├── template_management_test.rs  # Template system tests
│   │   └── scheduler_test.rs            # Scheduler integration tests
│   ├── unit/
│   │   ├── workflow_service_test.rs     # Workflow service tests
│   │   ├── activity_test.rs             # Activity unit tests
│   │   └── validation_test.rs           # Validation logic tests
│   └── temporal/
│       ├── workflow_test.rs             # Temporal workflow tests
│       └── activity_test.rs             # Temporal activity tests
├── Cargo.toml                           # Service dependencies
└── Dockerfile                           # Container configuration
```

### Shared Workflow Libraries
```
backend/shared/temporal/
├── src/
│   ├── workflows/
│   │   ├── base.rs                  # Base workflow traits
│   │   ├── state.rs                 # Workflow state management
│   │   └── patterns.rs              # Common workflow patterns
│   ├── activities/
│   │   ├── base.rs                  # Base activity traits
│   │   ├── retry.rs                 # Retry strategies
│   │   └── timeout.rs               # Timeout handling
│   ├── utils/
│   │   ├── serialization.rs         # Data serialization utilities
│   │   ├── validation.rs            # Input validation
│   │   └── monitoring.rs            # Monitoring utilities
│   ├── types/
│   │   ├── workflow.rs              # Workflow type definitions
│   │   ├── activity.rs              # Activity type definitions
│   │   └── common.rs                # Common types
│   └── lib.rs                       # Library exports
└── Cargo.toml                       # Shared dependencies
```

## Implementation Priorities

### Phase 1: Local Temporal Foundation (Week 1-2)
1. **Local Temporal cluster**: Docker-based Temporal server with UI
2. **Core workflow service**: Basic workflow execution engine in Rust
3. **Essential workflows**: User onboarding and file processing workflows
4. **Activity library**: Common activities (email, database, file operations)
5. **Development setup**: Hot reload and debugging tools

### Phase 2: MVP Business Workflows (Week 3-4)
1. **User lifecycle workflows**: Complete user management workflow suite
2. **File processing workflows**: Upload, scanning, and metadata extraction
3. **Tenant workflows**: Tenant provisioning and user invitation flows
4. **Notification workflows**: Email and system notification orchestration
5. **Testing framework**: Comprehensive workflow and activity testing

### Phase 3: Production Readiness (Week 5-6)
1. **Error handling**: Robust error handling and compensation patterns
2. **Performance optimization**: Workflow efficiency and resource management
3. **Monitoring integration**: Metrics, logging, and observability
4. **Cloud preparation**: Configuration and deployment readiness
5. **Documentation**: Complete workflow development and deployment guides

## Key Deliverables

### MVP Workflow Engine
- Temporal-based workflow execution running on Docker Desktop
- Essential MVP workflows: user management, file processing, tenant operations
- Fault-tolerant workflow processing with automatic state recovery
- Core activity library for database, email, and file operations
- Local development with hot reload and debugging support

### Local Development Platform
- Docker Desktop-based Temporal cluster with Web UI
- Workflow service with REST API for workflow management
- Development-friendly logging and error reporting
- Hot reload support for rapid workflow development
- Comprehensive testing framework for workflows and activities

### Cloud Migration Foundation
- Container-ready workflow service with environment configuration
- Scalable workflow and activity patterns
- Observability integration with metrics and tracing
- Configuration management for multi-environment deployment
- Documentation and deployment guides for cloud migration

## Testing Requirements

### Workflow Tests
```rust
#[tokio::test]
async fn test_user_onboarding_workflow() {
    // Setup test environment
    let test_env = TestTemporalEnvironment::new().await;
    let workflow_service = WorkflowService::new(test_env.client());
    
    // Create test input
    let input = UserOnboardingInput {
        tenant_id: Uuid::new_v4(),
        tenant_name: "Test Tenant".to_string(),
        user_data: UserData {
            email: "test@example.com".to_string(),
            name: "Test User".to_string(),
            phone: None,
        },
        initial_roles: Some(vec!["user".to_string()]),
    };
    
    // Execute workflow
    let result = workflow_service
        .start_user_onboarding_workflow(input)
        .await
        .unwrap();
    
    // Wait for completion
    let outcome = test_env.wait_for_workflow_completion(result.workflow_id).await;
    
    // Verify results
    assert_eq!(outcome.status, WorkflowStatus::Completed);
    assert!(outcome.user_id.is_some());
}

#[tokio::test]
async fn test_file_processing_workflow() {
    let test_env = TestTemporalEnvironment::new().await;
    let workflow_service = WorkflowService::new(test_env.client());
    
    let input = FileProcessingInput {
        file_id: Uuid::new_v4(),
        tenant_id: Uuid::new_v4(),
        file_path: "test-files/sample.pdf".to_string(),
        content_type: "application/pdf".to_string(),
        uploaded_by: Uuid::new_v4(),
    };
    
    let result = workflow_service
        .start_file_processing_workflow(input)
        .await
        .unwrap();
    
    let outcome = test_env.wait_for_workflow_completion(result.workflow_id).await;
    
    assert_eq!(outcome.status, WorkflowStatus::Completed);
    assert!(outcome.processing_results.virus_scan_passed);
}

#[tokio::test]
async fn test_workflow_error_handling() {
    let test_env = TestTemporalEnvironment::new().await;
    
    // Test activity failure and retry
    let input = UserOnboardingInput {
        tenant_id: Uuid::new_v4(),
        tenant_name: "Test Tenant".to_string(),
        user_data: UserData {
            email: "invalid-email".to_string(), // This will cause validation failure
            name: "Test User".to_string(),
            phone: None,
        },
        initial_roles: None,
    };
    
    let workflow_service = WorkflowService::new(test_env.client());
    let result = workflow_service
        .start_user_onboarding_workflow(input)
        .await
        .unwrap();
    
    let outcome = test_env.wait_for_workflow_completion(result.workflow_id).await;
    
    // Should fail due to invalid email
    assert_eq!(outcome.status, WorkflowStatus::Failed);
    assert!(outcome.error.is_some());
}
```

### Integration Tests
- End-to-end workflow execution with external services
- Template creation and execution validation
- Scheduler integration with time-based triggers
- Performance testing under load conditions
- Failure scenarios and recovery testing

## Performance Considerations

### Local Development Optimization
- **Docker resource allocation**: Optimal CPU and memory settings for macOS
- **Hot reload efficiency**: File watching and selective service restart
- **Development data**: Lightweight test data and realistic scenarios
- **Debugging support**: Structured logging and Temporal UI integration
- **Fast feedback loops**: Quick workflow testing and iteration

### MVP Configuration
```rust
// Local development worker configuration
pub struct LocalWorkerConfig {
    pub max_concurrent_activities: usize, // Start with 10 for local dev
    pub max_concurrent_workflows: usize,  // Start with 5 for local dev
    pub activity_timeout: Duration,       // 30 seconds default
    pub workflow_timeout: Duration,       // 10 minutes default
    pub retry_policy: RetryPolicy,        // 3 attempts with backoff
}

// Local development metrics
pub struct LocalMetrics {
    pub workflow_execution_time: Duration,
    pub activity_success_rate: f64,
    pub retry_attempts: u32,
    pub temporal_queue_depth: u32,
}
```

### Cloud Scaling Preparation
- Design workflows for horizontal scaling from day one
- Use Temporal's built-in load balancing and sharding
- Implement proper connection pooling for database activities
- Monitor workflow execution patterns and resource usage
- Prepare for multi-region deployment with data locality considerations

## Monitoring and Observability

### MVP Monitoring Metrics
- Workflow execution success/failure rates for core workflows
- Average execution time for user onboarding and file processing
- Activity retry patterns and common failure points
- Temporal worker utilization and queue depths
- Local development environment health and performance

### Development Alert Conditions
- Workflow failures in local development environment
- Activities timing out during development
- Temporal cluster connectivity issues
- High memory or CPU usage during local development
- Database connection failures affecting workflow execution

### MVP Audit and Compliance
- Complete workflow execution history in Temporal UI
- Structured logging for all workflow and activity executions
- User action tracking through workflow state transitions
- Performance metrics collection for optimization
- Basic compliance logging for user data processing workflows

## Local Development Quick Start

### Setup Temporal Environment
```bash
# Start local Temporal cluster
make temporal-start

# Verify Temporal is running
temporal server health

# Access Temporal UI
open http://localhost:8088
```

### Run Workflow Service
```bash
cd backend/services/workflow-service
cargo run
```

### Execute Test Workflow
```bash
# Run user onboarding workflow
cargo test test_user_onboarding_workflow

# Monitor in Temporal UI
open http://localhost:8088/namespaces/default/workflows
```

This manual provides focused guidance for implementing MVP Foundation workflow orchestration with Temporal-First Architecture, optimized for local development on macOS with Docker Desktop while maintaining cloud deployment readiness.