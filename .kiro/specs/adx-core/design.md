# ADX CORE v1 - Design Document

## Overview

ADX CORE is an enterprise workflow orchestration platform built on modern microservices architecture with Temporal-first workflow engine. The platform provides organizations with powerful automation capabilities, multi-tenant security, and extensible plugin architecture while maintaining high performance and reliability at enterprise scale.

## Monorepo + Microservices Architecture

### High-Level Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                        ADX CORE Platform                        │
├─────────────────────────────────────────────────────────────────┤
│  Frontend Layer (Module Federation)                            │
│  ┌──────────┬──────────┬──────────┬──────────┬──────────────┐  │
│  │   Shell  │   Auth   │ Workflow │   File   │   Settings   │  │
│  │   :3000  │   :3001  │   :3002  │   :3003  │    :3004     │  │
│  └──────────┴──────────┴──────────┴──────────┴──────────────┘  │
├─────────────────────────────────────────────────────────────────┤
│  BFF Layer (Backend for Frontend)                              │
│  ┌──────────┬──────────┬──────────┬──────────┬──────────────┐  │
│  │ Auth BFF │Workflow  │ File BFF │ User BFF │Settings BFF  │  │
│  │   :4001  │BFF :4002 │   :4003  │   :4004  │    :4005     │  │
│  └──────────┴──────────┴──────────┴──────────┴──────────────┘  │
├─────────────────────────────────────────────────────────────────┤
│  API Gateway (:8080)                                           │
│  ├─ Rate Limiting                                              │
│  ├─ Authentication                                             │
│  ├─ Load Balancing                                             │
│  └─ Service Discovery                                          │
├─────────────────────────────────────────────────────────────────┤
│  Core Services (Rust Microservices)                           │
│  ┌──────────┬──────────┬──────────┬──────────┬──────────────┐  │
│  │   Auth   │   User   │   File   │ Workflow │    Tenant    │  │
│  │  :8081   │  :8082   │  :8083   │  :8084   │    :8085     │  │
│  └──────────┴──────────┴──────────┴──────────┴──────────────┘  │
├─────────────────────────────────────────────────────────────────┤
│  Temporal Workflow Engine                                      │
│  ├─ Workflow Orchestration                                     │
│  ├─ Activity Execution                                         │
│  ├─ State Management                                           │
│  └─ Retry & Recovery                                           │
├─────────────────────────────────────────────────────────────────┤
│  Data Layer                                                    │
│  ┌──────────┬──────────┬──────────┬──────────┬──────────────┐  │
│  │   Auth   │   User   │   File   │ Workflow │    Tenant    │  │
│  │    DB    │    DB    │   Store  │    DB    │      DB      │  │
│  └──────────┴──────────┴──────────┴──────────┴──────────────┘  │
└─────────────────────────────────────────────────────────────────┘
```

### Development vs Runtime Architecture

**Development Architecture (Monorepo Benefits):**
- Single repository with all services, frontends, and shared libraries
- Shared tooling, build systems, and CI/CD pipelines
- Atomic cross-service changes and refactoring
- Unified testing and quality assurance
- Shared type definitions and API contracts

**Runtime Architecture (Microservices Benefits):**
- Independent service deployment and scaling
- Service-specific technology optimization
- Fault isolation and resilience
- Team autonomy and ownership
- Resource optimization per service

## Core Components

### 1. Temporal-First Workflow Orchestration

```rust
// User Onboarding Workflow - Multi-step business process
pub async fn user_onboarding_workflow(
    ctx: &mut WorkflowContext,
    input: UserOnboardingInput,
) -> WorkflowResult<UserOnboardingResult> {
    let user_id = ctx.activity(CreateUserActivity {
        email: input.email.clone(),
        name: input.name.clone(),
        tenant_id: input.tenant_id,
    }).await?;

    let tenant_setup = ctx.activity(SetupTenantResourcesActivity {
        tenant_id: input.tenant_id,
        user_id,
        plan: input.subscription_plan,
    }).await?;

    let welcome_sent = ctx.activity(SendWelcomeEmailActivity {
        user_id,
        email: input.email,
        tenant_name: tenant_setup.tenant_name,
    }).await?;

    let preferences_set = ctx.activity(SetDefaultPreferencesActivity {
        user_id,
        preferences: input.default_preferences,
    }).await?;

    Ok(UserOnboardingResult {
        user_id,
        tenant_id: input.tenant_id,
        setup_complete: true,
        welcome_email_sent: welcome_sent,
        preferences_configured: preferences_set,
    })
}

// File Processing Workflow - Complex document processing
pub async fn file_processing_workflow(
    ctx: &mut WorkflowContext,
    input: FileProcessingInput,
) -> WorkflowResult<FileProcessingResult> {
    // Validate file and permissions
    let validation = ctx.activity(ValidateFileActivity {
        file_id: input.file_id,
        user_id: input.user_id,
        tenant_id: input.tenant_id,
    }).await?;

    if !validation.is_valid {
        return Ok(FileProcessingResult {
            success: false,
            error: Some(validation.error_message),
            processed_file: None,
        });
    }

    // Generate thumbnails and previews
    let thumbnails = ctx.activity(GenerateThumbnailsActivity {
        file_id: input.file_id,
        sizes: vec![64, 128, 256, 512],
    }).await?;

    // Extract metadata and index content
    let metadata = ctx.activity(ExtractMetadataActivity {
        file_id: input.file_id,
        extract_text: true,
        generate_summary: false,
    }).await?;

    // Update search index
    let indexed = ctx.activity(UpdateSearchIndexActivity {
        file_id: input.file_id,
        content: metadata.extracted_text,
        metadata: metadata.file_metadata,
    }).await?;

    // Notify relevant users
    let notification_sent = ctx.activity(NotifyFileProcessedActivity {
        file_id: input.file_id,
        user_id: input.user_id,
        tenant_id: input.tenant_id,
        processing_results: ProcessingResults {
            thumbnails_generated: thumbnails.count,
            metadata_extracted: metadata.success,
            search_indexed: indexed,
        },
    }).await?;

    Ok(FileProcessingResult {
        success: true,
        error: None,
        processed_file: Some(ProcessedFile {
            file_id: input.file_id,
            thumbnails: thumbnails.urls,
            metadata: metadata.file_metadata,
            indexed: indexed,
            notification_sent,
        }),
    })
}
```

**Workflow Benefits:**
- **Reliability:** Automatic retries, timeouts, and error handling
- **Observability:** Complete execution history and debugging capabilities
- **Scalability:** Horizontal scaling of workflow workers
- **Versioning:** Safe workflow evolution and migration
- **State Management:** Persistent workflow state across failures
- **Coordination:** Cross-service orchestration with strong consistency

#### Service Architecture Pattern

All microservices follow a consistent architecture pattern with Temporal integration:

```rust
pub struct UserService {
    db: Arc<dyn UserRepository>,
    temporal: TemporalClient,
    event_bus: EventBus,
}

impl UserService {
    pub async fn create_user(&self, request: CreateUserRequest) -> Result<User, ServiceError> {
        // Start Temporal workflow for complex operations
        let workflow_id = format!("user-creation-{}", Uuid::new_v4());
        
        let result = self.temporal
            .start_workflow(
                user_onboarding_workflow,
                UserOnboardingInput {
                    email: request.email,
                    name: request.name,
                    tenant_id: request.tenant_id,
                    subscription_plan: request.plan,
                    default_preferences: request.preferences,
                },
                WorkflowOptions {
                    id: workflow_id,
                    task_queue: "user-service".to_string(),
                    retry_policy: RetryPolicy::default(),
                },
            )
            .await?;

        Ok(result.user)
    }
}

// Service health monitoring
pub struct ServiceHealth {
    pub service: String,
    pub version: String,
    pub status: HealthStatus,
    pub database: DatabaseHealth,
    pub temporal: TemporalHealth,
    pub dependencies: Vec<DependencyHealth>,
}
```

### 2. Frontend Microservices (Module Federation)

#### Module Federation Configuration

```javascript
// webpack.config.js for Shell Application
const ModuleFederationPlugin = require('@module-federation/webpack');

module.exports = {
  plugins: [
    new ModuleFederationPlugin({
      name: 'shell',
      remotes: {
        auth: 'auth@http://localhost:3001/remoteEntry.js',
        workflow: 'workflow@http://localhost:3002/remoteEntry.js',
        file: 'file@http://localhost:3003/remoteEntry.js',
        user: 'user@http://localhost:3004/remoteEntry.js',
        settings: 'settings@http://localhost:3005/remoteEntry.js',
      },
      shared: {
        react: { singleton: true, eager: true },
        'react-dom': { singleton: true, eager: true },
        '@adx/ui-components': { singleton: true },
        '@adx/shared-types': { singleton: true },
      },
    }),
  ],
};

// Shell Application - Host
const AuthApp = React.lazy(() => import('auth/App'));
const WorkflowApp = React.lazy(() => import('workflow/App'));
const FileApp = React.lazy(() => import('file/App'));
const UserApp = React.lazy(() => import('user/App'));
const SettingsApp = React.lazy(() => import('settings/App'));

function App() {
  return (
    <Router>
      <Layout>
        <Suspense fallback={<LoadingSpinner />}>
          <Routes>
            <Route path="/auth/*" element={<AuthApp />} />
            <Route path="/workflows/*" element={<WorkflowApp />} />
            <Route path="/files/*" element={<FileApp />} />
            <Route path="/users/*" element={<UserApp />} />
            <Route path="/settings/*" element={<SettingsApp />} />
            <Route path="/" element={<Dashboard />} />
          </Routes>
        </Suspense>
      </Layout>
    </Router>
  );
}
```

#### Micro-Frontend Architecture

Each micro-frontend is a complete React application with its own:
- Build pipeline and deployment
- State management
- Routing
- Testing suite
- Development environment

```typescript
// File Management Micro-Frontend
function FileApp() {
  const { files, loading, error } = useFileBFF();
  const { user } = useAuth();

  return (
    <FileProvider>
      <FileNavigation />
      <FileGrid files={files} />
      <FileUploader />
    </FileProvider>
  );
}

// BFF Integration Hook
function useFileBFF() {
  const [files, setFiles] = useState([]);
  const [loading, setLoading] = useState(false);

  async function getFiles(tenantId: string, filters?: FileFilters) {
    setLoading(true);
    const response = await fetch(`/api/bff/files?tenant=${tenantId}`);
    const data = await response.json();
    setFiles(data.files);
    setLoading(false);
  }

  async function uploadFile(file: File, metadata: FileMetadata) {
    const formData = new FormData();
    formData.append('file', file);
    formData.append('metadata', JSON.stringify(metadata));

    const response = await fetch('/api/bff/files/upload', {
      method: 'POST',
      body: formData,
    });

    return response.json();
  }

  return { files, loading, getFiles, uploadFile };
}
```

### 3. Backend for Frontend (BFF) Services

```typescript
// File BFF Service - Aggregates data from multiple services
const app = express();
const fileService = new FileServiceClient('http://file-service:8083');
const userService = new UserServiceClient('http://user-service:8082');
const tenantService = new TenantServiceClient('http://tenant-service:8085');

// Optimized endpoint for file listing with user preferences
app.get('/api/files', async (req, res) => {
  const { tenantId, userId } = req.auth;
  
  // Parallel data fetching
  const [files, userPrefs, tenantQuota] = await Promise.all([
    fileService.listFiles({ tenantId, userId }),
    userService.getUserPreferences(userId),
    tenantService.getQuotaUsage(tenantId),
  ]);

  // Transform data for frontend consumption
  const transformedFiles = files.map(file => ({
    id: file.id,
    name: file.name,
    size: file.size,
    type: file.content_type,
    thumbnailUrl: file.thumbnail_urls?.medium,
    canEdit: file.permissions.includes('edit'),
    canShare: file.permissions.includes('share'),
    uploadedAt: file.created_at,
    uploadedBy: file.uploader_name,
  }));

  res.json({
    files: transformedFiles,
    preferences: {
      viewMode: userPrefs.file_view_mode,
      sortBy: userPrefs.file_sort_preference,
    },
    quota: {
      used: tenantQuota.storage_used,
      limit: tenantQuota.storage_limit,
      percentage: (tenantQuota.storage_used / tenantQuota.storage_limit) * 100,
    },
  });
});

// File upload with workflow integration
app.post('/api/files/upload', upload.single('file'), async (req, res) => {
  const { tenantId, userId } = req.auth;
  const file = req.file;
  const metadata = JSON.parse(req.body.metadata);

  try {
    // Upload file to storage
    const uploadedFile = await fileService.uploadFile({
      file: file.buffer,
      filename: file.originalname,
      contentType: file.mimetype,
      tenantId,
      userId,
      metadata,
    });

    // Trigger processing workflow
    await fileService.startProcessingWorkflow({
      fileId: uploadedFile.id,
      userId,
      tenantId,
    });

    res.json({
      success: true,
      file: {
        id: uploadedFile.id,
        name: uploadedFile.name,
        url: uploadedFile.download_url,
        status: 'processing',
      },
    });
  } catch (error) {
    res.status(400).json({
      success: false,
      error: error.message,
    });
  }
});
```

### 4. WordPress-Style Plugin System

```rust
// Plugin trait definition
pub trait AdxPlugin: Send + Sync {
    fn metadata(&self) -> PluginMetadata;
    async fn activate(&self, context: &PluginContext) -> Result<(), PluginError>;
    async fn deactivate(&self, context: &PluginContext) -> Result<(), PluginError>;
    async fn uninstall(&self, context: &PluginContext) -> Result<(), PluginError>;

    // Extension points
    fn register_routes(&self) -> Vec<PluginRoute>;
    fn register_ui_components(&self) -> Vec<UiComponent>;
    fn register_workflows(&self) -> Vec<WorkflowDefinition>;
    fn register_database_migrations(&self) -> Vec<Migration>;
    fn register_event_handlers(&self) -> Vec<EventHandler>;
}

// Plugin marketplace
pub struct PluginMarketplace {
    registry: PluginRegistry,
    payment_processor: PaymentProcessor,
    storage: PluginStorage,
}

impl PluginMarketplace {
    pub async fn install_plugin(
        &self,
        plugin_id: &str,
        tenant_id: &str,
        version: Option<&str>,
    ) -> Result<(), PluginError> {
        let plugin_info = self.registry.get_plugin(plugin_id, version).await?;
        
        // Verify compatibility and dependencies
        self.verify_compatibility(&plugin_info, tenant_id).await?;
        
        // Download and install
        let plugin_package = self.storage.download_plugin(&plugin_info).await?;
        let plugin = self.load_plugin(plugin_package).await?;
        
        // Activate plugin
        let context = PluginContext::new(tenant_id);
        plugin.activate(&context).await?;
        
        Ok(())
    }

    pub async fn search_plugins(&self, query: &str) -> Result<Vec<PluginInfo>, PluginError> {
        self.registry.search(query).await
    }
}

// Example plugin implementation
pub struct ClientManagementPlugin {
    client_repo: Arc<dyn ClientRepository>,
    portal_builder: PortalBuilder,
    notification_service: NotificationService,
}

impl AdxPlugin for ClientManagementPlugin {
    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: "Client Management".to_string(),
            version: "1.0.0".to_string(),
            description: "Comprehensive client portal and management system".to_string(),
            author: "ADX Core Team".to_string(),
            license: "Commercial".to_string(),
            dependencies: vec![
                "core-auth".to_string(),
                "workflow-engine".to_string(),
            ],
            permissions: vec![
                Permission::ReadUsers,
                Permission::CreateWorkflows,
                Permission::SendNotifications,
            ],
        }
    }

    fn register_routes(&self) -> Vec<PluginRoute> {
        vec![
            PluginRoute {
                path: "/api/clients".to_string(),
                method: HttpMethod::GET,
                handler: "list_clients".to_string(),
                auth_required: true,
            },
            PluginRoute {
                path: "/api/clients".to_string(),
                method: HttpMethod::POST,
                handler: "create_client".to_string(),
                auth_required: true,
            },
        ]
    }

    fn register_ui_components(&self) -> Vec<UiComponent> {
        vec![
            UiComponent {
                name: "ClientDashboard".to_string(),
                mount_point: "dashboard".to_string(),
                component_url: "/plugins/client-management/components/dashboard.js".to_string(),
                permissions: vec![Permission::ReadClients],
            },
            UiComponent {
                name: "ClientPortal".to_string(),
                mount_point: "portal".to_string(),
                component_url: "/plugins/client-management/components/portal.js".to_string(),
                permissions: vec![Permission::AccessPortal],
            },
        ]
    }

    fn register_workflows(&self) -> Vec<WorkflowDefinition> {
        vec![
            WorkflowDefinition {
                name: "client_onboarding".to_string(),
                handler: client_onboarding_workflow,
                description: "Automated client onboarding process".to_string(),
            },
        ]
    }
}
```

### 5. Cross-Platform Support (Tauri 2.0)

```json
// tauri.conf.json
{
  "productName": "ADX Core",
  "version": "1.0.0",
  "build": {
    "beforeBuildCommand": "npm run build",
    "beforeDevCommand": "npm run dev",
    "devUrl": "http://localhost:3000",
    "frontendDist": "../dist"
  },
  "app": {
    "windows": [
      {
        "title": "ADX Core",
        "width": 1200,
        "height": 800,
        "minWidth": 800,
        "minHeight": 600,
        "resizable": true,
        "fullscreen": false
      }
    ],
    "security": {
      "csp": "default-src 'self'; connect-src 'self' https://api.adxcore.com"
    }
  },
  "bundle": {
    "active": true,
    "targets": ["deb", "msi", "nsis", "dmg"],
    "identifier": "com.adxcore.app",
    "icon": ["icons/32x32.png", "icons/128x128.png", "icons/icon.icns"],
    "copyright": "© 2024 ADX Core",
    "category": "Business",
    "shortDescription": "Enterprise Workflow Platform",
    "longDescription": "Comprehensive workflow orchestration and business automation platform"
  },
  "plugins": {
    "fs": {
      "scope": ["$APPDATA/adx-core/*"]
    },
    "notification": {},
    "os": {},
    "shell": {
      "scope": [
        {
          "name": "open-external",
          "cmd": "open",
          "args": ["$URL"]
        }
      ]
    }
  }
}
```

```rust
// Native functionality integration
use tauri::{command, State, Window};

#[command]
async fn send_notification(title: String, body: String) -> Result<(), String> {
    tauri::api::notification::Notification::new("com.adxcore.app")
        .title(&title)
        .body(&body)
        .show()
        .map_err(|e| e.to_string())
}

#[command]
async fn get_platform_info() -> Result<PlatformInfo, String> {
    Ok(PlatformInfo {
        os: std::env::consts::OS.to_string(),
        arch: std::env::consts::ARCH.to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    })
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            send_notification,
            get_platform_info
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

## Data Architecture

### Database Per Service Pattern

Each microservice maintains its own database to ensure data ownership and service independence:

```rust
// User Service Database Schema
#[derive(Serialize, Deserialize, sqlx::FromRow)]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub name: String,
    pub tenant_memberships: Vec<TenantMembership>,
    pub preferences: UserPreferences,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

// Repository pattern for data access
#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn create_user(&self, user: CreateUserRequest) -> Result<User, DatabaseError>;
    async fn get_user_by_id(&self, id: Uuid) -> Result<Option<User>, DatabaseError>;
    async fn get_user_by_email(&self, email: &str) -> Result<Option<User>, DatabaseError>;
    async fn update_user(&self, id: Uuid, updates: UpdateUserRequest) -> Result<User, DatabaseError>;
    async fn delete_user(&self, id: Uuid) -> Result<(), DatabaseError>;
    async fn list_tenant_users(&self, tenant_id: Uuid) -> Result<Vec<User>, DatabaseError>;
}

// PostgreSQL implementation
pub struct PostgresUserRepository {
    pool: PgPool,
}

impl PostgresUserRepository {
    pub fn new(database_url: &str) -> Result<Self, DatabaseError> {
        let pool = PgPool::connect(database_url).await?;
        Ok(Self { pool })
    }
}

#[async_trait]
impl UserRepository for PostgresUserRepository {
    async fn create_user(&self, request: CreateUserRequest) -> Result<User, DatabaseError> {
        let user_id = Uuid::new_v4();
        let now = Utc::now();
        
        let user = sqlx::query_as!(
            User,
            r#"
            INSERT INTO users (id, email, name, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING *
            "#,
            user_id,
            request.email,
            request.name,
            now,
            now
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(user)
    }
}
```

### Event Sourcing for Cross-Service Consistency

```rust
// Domain events for audit trails and cross-service coordination
#[derive(Serialize, Deserialize, Clone)]
pub struct DomainEvent {
    pub id: Uuid,
    pub event_type: String,
    pub aggregate_id: Uuid,
    pub aggregate_type: String,
    pub version: i64,
    pub data: serde_json::Value,
    pub metadata: EventMetadata,
    pub timestamp: DateTime<Utc>,
}

#[derive(Serialize, Deserialize, Clone)]
pub enum UserEvent {
    UserCreated {
        user_id: Uuid,
        email: String,
        name: String,
        tenant_id: Uuid,
    },
    UserUpdated {
        user_id: Uuid,
        changes: serde_json::Value,
    },
    UserDeleted {
        user_id: Uuid,
        reason: String,
    },
}

// Event bus for cross-service communication
pub struct EventBus {
    publisher: EventPublisher,
    subscribers: Arc<RwLock<HashMap<String, Vec<EventHandler>>>>,
}

impl EventBus {
    pub async fn publish(&self, event: DomainEvent) -> Result<(), EventError> {
        // Persist event for durability
        self.publisher.persist_event(&event).await?;
        
        // Notify subscribers
        let subscribers = self.subscribers.read().await;
        if let Some(handlers) = subscribers.get(&event.event_type) {
            for handler in handlers {
                tokio::spawn({
                    let event = event.clone();
                    let handler = handler.clone();
                    async move {
                        if let Err(e) = handler.handle(event).await {
                            tracing::error!("Event handler failed: {}", e);
                        }
                    }
                });
            }
        }
        
        Ok(())
    }

    pub async fn subscribe<F>(&self, event_type: String, handler: F) 
    where
        F: Fn(DomainEvent) -> BoxFuture<'static, Result<(), EventError>> + Send + Sync + 'static,
    {
        let mut subscribers = self.subscribers.write().await;
        subscribers.entry(event_type).or_default().push(Box::new(handler));
    }
}
```

## Service Communication Patterns

### API Gateway with Service Mesh

```rust
// API Gateway routing configuration
pub fn create_router() -> Router {
    Router::new()
        .route("/api/auth/*", any(proxy_to_service("auth-service", 8081)))
        .route("/api/users/*", any(proxy_to_service("user-service", 8082)))
        .route("/api/files/*", any(proxy_to_service("file-service", 8083)))
        .route("/api/workflows/*", any(proxy_to_service("workflow-service", 8084)))
        .route("/api/tenants/*", any(proxy_to_service("tenant-service", 8085)))
        .layer(middleware::from_fn(auth_middleware))
        .layer(middleware::from_fn(rate_limiting_middleware))
        .layer(middleware::from_fn(logging_middleware))
}

// Service registry for dynamic service discovery
pub struct ServiceRegistry {
    services: Arc<RwLock<HashMap<String, ServiceInfo>>>,
    health_checker: Arc<HealthChecker>,
}

impl ServiceRegistry {
    pub async fn get_service(&self, name: &str) -> Result<ServiceInfo, ServiceError> {
        let services = self.services.read().await;
        match services.get(name) {
            Some(service) if self.health_checker.is_healthy(&service.id).await => {
                Ok(service.clone())
            }
            Some(_) => Err(ServiceError::Unhealthy),
            None => Err(ServiceError::NotFound),
        }
    }
}
```

### Circuit Breaker Pattern

```rust
// Circuit breaker for fault tolerance
pub struct CircuitBreaker<T> {
    state: Arc<Mutex<CircuitState>>,
    failure_threshold: usize,
    recovery_timeout: Duration,
    request_timeout: Duration,
}

#[derive(Clone)]
enum CircuitState {
    Closed { failure_count: usize },
    Open { last_failure: Instant },
    HalfOpen,
}

impl<T> CircuitBreaker<T> {
    pub async fn call<F, Fut>(&self, operation: F) -> Result<T, CircuitBreakerError>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = Result<T, Box<dyn std::error::Error + Send + Sync>>>,
    {
        let mut state = self.state.lock().await;
        
        match &*state {
            CircuitState::Open { last_failure } => {
                if last_failure.elapsed() > self.recovery_timeout {
                    *state = CircuitState::HalfOpen;
                } else {
                    return Err(CircuitBreakerError::CircuitOpen);
                }
            }
            CircuitState::Closed { .. } | CircuitState::HalfOpen => {}
        }
        
        drop(state);
        
        match self.execute_with_timeout(operation).await {
            Ok(result) => {
                let mut state = self.state.lock().await;
                *state = CircuitState::Closed { failure_count: 0 };
                Ok(result)
            }
            Err(e) => {
                let mut state = self.state.lock().await;
                match &*state {
                    CircuitState::Closed { failure_count } => {
                        let new_count = failure_count + 1;
                        if new_count >= self.failure_threshold {
                            *state = CircuitState::Open { last_failure: Instant::now() };
                        } else {
                            *state = CircuitState::Closed { failure_count: new_count };
                        }
                    }
                    CircuitState::HalfOpen => {
                        *state = CircuitState::Open { last_failure: Instant::now() };
                    }
                    CircuitState::Open { .. } => {}
                }
                Err(CircuitBreakerError::OperationFailed(e))
            }
        }
    }

    async fn execute_with_timeout<F, Fut>(&self, operation: F) -> Result<T, Box<dyn std::error::Error + Send + Sync>>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = Result<T, Box<dyn std::error::Error + Send + Sync>>>,
    {
        timeout(self.request_timeout, operation()).await
            .map_err(|_| Box::new(std::io::Error::new(std::io::ErrorKind::TimedOut, "Operation timed out")) as Box<dyn std::error::Error + Send + Sync>)?
    }
}
```

## Testing Strategy

### Monorepo Testing Benefits

The monorepo structure enables comprehensive testing strategies:

```rust
// Integration test spanning multiple services
#[tokio::test]
async fn test_complete_user_onboarding_workflow() {
    let test_env = TestEnvironment::new().await;
    
    // Test data
    let user_request = CreateUserRequest {
        email: "test@example.com".to_string(),
        name: "Test User".to_string(),
        tenant_id: test_env.test_tenant_id,
        subscription_plan: SubscriptionPlan::Professional,
        default_preferences: default_user_preferences(),
    };

    // Execute workflow
    let result = test_env.user_service
        .create_user(user_request.clone())
        .await
        .expect("User creation should succeed");

    // Verify cross-service effects
    let user = test_env.user_service
        .get_user_by_email(&user_request.email)
        .await
        .expect("Should retrieve created user")
        .expect("User should exist");

    let tenant_resources = test_env.tenant_service
        .get_tenant_resources(test_env.test_tenant_id)
        .await
        .expect("Should retrieve tenant resources");

    // Assertions
    assert_eq!(user.email, user_request.email);
    assert!(tenant_resources.users.contains(&user.id));
    assert_eq!(tenant_resources.subscription_plan, SubscriptionPlan::Professional);
}

// Test environment setup
pub struct TestEnvironment {
    pub user_service: UserService,
    pub tenant_service: TenantService,
    pub file_service: FileService,
    pub workflow_service: WorkflowService,
    pub temporal_client: TemporalClient,
    pub test_database: TestDatabase,
}

impl TestEnvironment {
    pub async fn new() -> Self {
        let test_db = TestDatabase::new().await;
        let temporal_client = TemporalClient::connect_test().await;
        
        Self {
            user_service: UserService::new(test_db.user_repo(), temporal_client.clone()),
            tenant_service: TenantService::new(test_db.tenant_repo(), temporal_client.clone()),
            file_service: FileService::new(test_db.file_repo(), temporal_client.clone()),
            workflow_service: WorkflowService::new(temporal_client.clone()),
            temporal_client,
            test_database: test_db,
        }
    }
}
```

## Deployment and Operations

### Selective CI/CD Pipeline

```yaml
# .github/workflows/ci.yml
name: ADX Core CI/CD

on:
  push:
    branches: [ main, develop ]
  pull_request:
    branches: [ main ]

jobs:
  detect-changes:
    runs-on: ubuntu-latest
    outputs:
      backend-services: ${{ steps.changes.outputs.backend-services }}
      frontend-apps: ${{ steps.changes.outputs.frontend-apps }}
      bff-services: ${{ steps.changes.outputs.bff-services }}
      shared-packages: ${{ steps.changes.outputs.shared-packages }}
    steps:
      - uses: actions/checkout@v3
      - uses: dorny/paths-filter@v2
        id: changes
        with:
          filters: |
            backend-services:
              - 'services/**'
            frontend-apps:
              - 'apps/**'
            bff-services:
              - 'bff/**'
            shared-packages:
              - 'packages/**'

  build-backend:
    needs: detect-changes
    if: needs.detect-changes.outputs.backend-services == 'true'
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      - name: Setup Rust
        uses: actions-rs/toolchain@v1
        with:
          toolchain: stable
      - name: Build services
        run: |
          cd services
          cargo build --release
      - name: Run tests
        run: |
          cd services
          cargo test
      - name: Security audit
        run: cargo audit

  build-frontend:
    needs: detect-changes
    if: needs.detect-changes.outputs.frontend-apps == 'true'
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      - name: Setup Node.js
        uses: actions/setup-node@v3
        with:
          node-version: '18'
      - name: Install dependencies
        run: npm ci
      - name: Build applications
        run: npm run build
      - name: Run tests
        run: npm test
```

### Observability and Monitoring

```rust
// Structured logging with tracing
use tracing::{info, error, instrument};

#[instrument(skip(self), fields(user_id = %request.user_id, tenant_id = %request.tenant_id))]
pub async fn create_user(&self, request: CreateUserRequest) -> Result<User, ServiceError> {
    info!("Starting user creation workflow");
    
    let start_time = Instant::now();
    
    match self.user_repository.create_user(request).await {
        Ok(user) => {
            info!(user_id = %user.id, "User created successfully");
            
            // Record metrics
            METRICS.users_created.inc();
            METRICS.request_duration
                .with_label_values(&["create_user", "success"])
                .observe(start_time.elapsed().as_secs_f64());
            
            Ok(user)
        }
        Err(e) => {
            error!(error = %e, "Failed to create user");
            
            METRICS.request_duration
                .with_label_values(&["create_user", "error"])
                .observe(start_time.elapsed().as_secs_f64());
            
            Err(e)
        }
    }
}

// Metrics collection
pub struct ServiceMetrics {
    pub request_duration: HistogramVec,
    pub request_count: CounterVec,
    pub active_connections: Gauge,
    pub business_metrics: BusinessMetrics,
}

// Business-specific metrics
pub struct BusinessMetrics {
    pub users_created: Counter,
    pub files_uploaded: Counter,
    pub workflows_executed: Counter,
    pub quota_violations: Counter,
}
```

## Security Architecture

### Multi-Tenant Security Isolation

```rust
// Tenant context for security isolation
pub struct TenantContext {
    pub tenant_id: Uuid,
    pub user_id: Uuid,
    pub permissions: Vec<Permission>,
    pub security_level: SecurityLevel,
}

// Middleware for tenant isolation
pub struct TenantIsolationMiddleware;

impl<S> Middleware<S> for TenantIsolationMiddleware {
    fn call(&self, req: ServiceRequest, srv: &S) -> ServiceResponse {
        // Extract tenant context from JWT token
        let tenant_context = extract_tenant_context(&req)?;
        
        // Inject tenant context into request
        req.extensions_mut().insert(tenant_context);
        
        // Proceed with request
        srv.call(req)
    }
}

// Database query with automatic tenant filtering
pub struct TenantAwareQuery {
    base_query: String,
    tenant_filter: String,
}

impl TenantAwareQuery {
    pub fn new(base_query: &str, tenant_id: Uuid) -> Self {
        Self {
            base_query: base_query.to_string(),
            tenant_filter: format!("AND tenant_id = '{}'", tenant_id),
        }
    }

    pub fn to_sql(&self) -> String {
        format!("{} {}", self.base_query, self.tenant_filter)
    }
}
```

## Success Metrics and KPIs

### Technical Metrics
- **API Response Time:** 95th percentile < 500ms
- **System Uptime:** 99.9% availability
- **Workflow Success Rate:** 99.5% successful execution
- **Service Independence:** 0% cascade failure rate
- **Build Efficiency:** 70% reduction in build times via selective CI/CD

### Business Metrics
- **Time to Value:** New tenants productive within 24 hours
- **Workflow Automation ROI:** 30% reduction in manual processes
- **Platform Adoption:** 80% of enterprise features utilized within 6 months
- **Developer Productivity:** 40% faster feature development
- **Plugin Ecosystem Growth:** 50+ plugins within first year