# MCP Server - Technical Design

## Architecture Overview

The MCP Server is a high-performance Rust microservice that implements the Model Context Protocol (MCP) specification, enabling ADX CORE to integrate with external AI services and tools. It follows the Temporal-first architecture pattern and provides secure, scalable AI capabilities for workflow automation.

```
┌─────────────────────────────────────────────────────────────────┐
│                        MCP Server                                │
├─────────────────┬─────────────────┬─────────────────────────────┤
│  Protocol Layer │  Tool Registry  │     Resource Manager        │
│                 │                 │                             │
│ • MCP v1.0+     │ • Tool Discovery│ • URI Resolution            │
│ • JSON-RPC 2.0  │ • Schema Valid. │ • Caching Layer             │
│ • WebSocket/HTTP│ • Version Mgmt  │ • Streaming Support         │
│ • Auth & Security│ • Execution     │ • Subscription Engine      │
└─────────────────┴─────────────────┴─────────────────────────────┘
                              │
      ┌───────────────────────┼───────────────────────┐
      │                       │                       │
┌─────────────┐    ┌─────────────┐    ┌─────────────────┐
│   Temporal  │    │ Redis Cache │    │  External AI    │
│  Workflows  │    │ & Sessions  │    │   Services      │
└─────────────┘    └─────────────┘    └─────────────────┘
```

## Core Components

### 1. Protocol Implementation Layer

**MCP Protocol Handler**
- Implements MCP specification v1.0+ with full compatibility
- Supports JSON-RPC 2.0 transport protocol
- Handles protocol negotiation and capability discovery
- Manages connection lifecycle and error handling

**Transport Layer**
- WebSocket transport for real-time bidirectional communication
- HTTP transport for request/response patterns
- Connection pooling and multiplexing
- Automatic reconnection with exponential backoff

**Message Processing**
- Asynchronous message handling with Tokio
- Message routing and dispatch
- Protocol validation and error handling
- Rate limiting and throttling

### 2. Tool Registry and Execution Engine

**Tool Discovery Service**
```rust
pub struct ToolRegistry {
    tools: DashMap<String, ToolDefinition>,
    execution_engine: Arc<ExecutionEngine>,
    schema_validator: SchemaValidator,
    metrics: MetricsCollector,
}

pub struct ToolDefinition {
    pub name: String,
    pub description: String,
    pub input_schema: JsonSchema,
    pub output_schema: JsonSchema,
    pub executor: Box<dyn ToolExecutor>,
    pub version: String,
    pub metadata: ToolMetadata,
}

pub trait ToolExecutor: Send + Sync {
    async fn execute(&self, input: serde_json::Value) -> Result<serde_json::Value, ToolError>;
    fn schema(&self) -> &JsonSchema;
    fn metadata(&self) -> &ToolMetadata;
}
```

**Execution Engine**
- Parallel tool execution with configurable concurrency limits
- Parameter validation and type checking
- Result caching and memoization
- Error handling and recovery mechanisms
- Execution timeouts and cancellation support

**Schema Validation**
- JSON Schema validation for tool inputs and outputs
- Runtime type checking and conversion
- Custom validation rules for specific tools
- Schema evolution and versioning support

### 3. Resource Management System

**Resource Provider Interface**
```rust
pub trait ResourceProvider: Send + Sync {
    async fn get_resource(&self, uri: &str) -> Result<Resource, ResourceError>;
    async fn list_resources(&self, pattern: &str) -> Result<Vec<ResourceInfo>, ResourceError>;
    async fn subscribe(&self, uri: &str) -> Result<ResourceStream, ResourceError>;
    fn supports_uri(&self, uri: &str) -> bool;
}

pub struct Resource {
    pub uri: String,
    pub content: ResourceContent,
    pub metadata: ResourceMetadata,
    pub mime_type: String,
    pub last_modified: DateTime<Utc>,
}

pub enum ResourceContent {
    Text(String),
    Binary(Vec<u8>),
    Stream(Box<dyn AsyncRead + Send + Unpin>),
}
```

**Caching Layer**
- Multi-level caching (memory + Redis)
- Configurable TTL and eviction policies
- Cache invalidation on resource updates
- Compression for large resources
- Distributed cache coherency

**Subscription Engine**
- Real-time resource change notifications
- WebSocket-based event streaming
- Subscription management and cleanup
- Event filtering and routing

### 4. Security and Authentication

**Authentication Manager**
```rust
pub struct AuthManager {
    credential_store: Arc<CredentialStore>,
    certificate_manager: Arc<CertificateManager>,
    access_control: Arc<AccessController>,
}

pub struct CredentialStore {
    vault_client: VaultClient,
    local_cache: Arc<RwLock<HashMap<String, Credential>>>,
}

pub enum AuthMethod {
    ApiKey(String),
    BearerToken(String),
    ClientCertificate(Certificate),
    OAuth2(OAuth2Token),
    Custom(Box<dyn CustomAuth>),
}
```

**Access Control**
- Tenant-based access isolation
- Role-based permissions for tool access
- Resource-level access controls
- Audit logging for all access attempts
- Rate limiting per tenant/user/service

**Certificate Management**
- Automatic certificate rotation
- Mutual TLS for service-to-service communication
- Certificate validation and revocation checking
- Secure key storage and management

### 5. Temporal Integration

**Workflow Activities**
```rust
#[temporal_activity]
pub async fn execute_mcp_tool(
    tool_name: String,
    parameters: serde_json::Value,
    options: ExecutionOptions,
) -> Result<ToolResult, TemporalError> {
    let registry = get_tool_registry().await?;
    let tool = registry.get_tool(&tool_name)?;
    
    let result = tool.execute(parameters).await?;
    
    Ok(ToolResult {
        output: result,
        execution_time: Duration::from_millis(100),
        metadata: ExecutionMetadata::default(),
    })
}

#[temporal_activity]
pub async fn fetch_mcp_resource(
    uri: String,
    options: FetchOptions,
) -> Result<Resource, TemporalError> {
    let provider = get_resource_provider(&uri).await?;
    let resource = provider.get_resource(&uri).await?;
    
    Ok(resource)
}
```

**Workflow Patterns**
- Long-running AI operations with heartbeat
- Retry policies with exponential backoff
- Cancellation and timeout handling
- State persistence and recovery
- Error handling and compensation

### 6. Connection Management

**Connection Pool**
```rust
pub struct ConnectionManager {
    pools: DashMap<String, Arc<ConnectionPool>>,
    health_checker: HealthChecker,
    load_balancer: LoadBalancer,
    circuit_breaker: CircuitBreaker,
}

pub struct ConnectionPool {
    connections: Arc<Mutex<VecDeque<Connection>>>,
    config: PoolConfig,
    metrics: PoolMetrics,
}

pub struct Connection {
    transport: Transport,
    state: ConnectionState,
    last_activity: Instant,
    capabilities: ClientCapabilities,
}
```

**Load Balancing**
- Round-robin and weighted distribution
- Health-based routing
- Sticky sessions for stateful operations
- Automatic failover and recovery

**Circuit Breaker**
- Failure detection and isolation
- Automatic recovery attempts
- Configurable thresholds and timeouts
- Graceful degradation strategies

## Database Schema

### MCP Configuration
```sql
CREATE TABLE mcp_services (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(255) NOT NULL,
    endpoint_url VARCHAR(1024) NOT NULL,
    protocol_version VARCHAR(50) NOT NULL DEFAULT '1.0',
    auth_method auth_method_enum NOT NULL,
    auth_config JSONB NOT NULL DEFAULT '{}',
    
    -- Service configuration
    max_connections INTEGER NOT NULL DEFAULT 10,
    connection_timeout_ms INTEGER NOT NULL DEFAULT 5000,
    request_timeout_ms INTEGER NOT NULL DEFAULT 30000,
    retry_config JSONB NOT NULL DEFAULT '{}',
    
    -- Multi-tenant isolation
    tenant_id UUID NOT NULL,
    
    -- Status and metadata
    status service_status NOT NULL DEFAULT 'inactive',
    capabilities JSONB NOT NULL DEFAULT '[]',
    metadata JSONB NOT NULL DEFAULT '{}',
    
    -- Audit fields
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_by UUID NOT NULL,
    
    UNIQUE(name, tenant_id)
);

CREATE TABLE mcp_tools (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    service_id UUID NOT NULL REFERENCES mcp_services(id) ON DELETE CASCADE,
    name VARCHAR(255) NOT NULL,
    description TEXT,
    input_schema JSONB NOT NULL,
    output_schema JSONB NOT NULL,
    version VARCHAR(50) NOT NULL DEFAULT '1.0.0',
    
    -- Tool configuration
    execution_timeout_ms INTEGER NOT NULL DEFAULT 30000,
    max_concurrent_executions INTEGER NOT NULL DEFAULT 5,
    cache_ttl_seconds INTEGER,
    
    -- Tool metadata
    category VARCHAR(100),
    tags TEXT[],
    metadata JSONB NOT NULL DEFAULT '{}',
    
    -- Status tracking
    status tool_status NOT NULL DEFAULT 'active',
    last_used_at TIMESTAMPTZ,
    usage_count BIGINT NOT NULL DEFAULT 0,
    
    -- Audit fields
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    
    UNIQUE(service_id, name, version)
);

CREATE TABLE mcp_executions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tool_id UUID NOT NULL REFERENCES mcp_tools(id),
    workflow_run_id VARCHAR(255),
    activity_id VARCHAR(255),
    
    -- Execution details
    input_data JSONB NOT NULL,
    output_data JSONB,
    error_details JSONB,
    execution_time_ms INTEGER,
    status execution_status NOT NULL,
    
    -- Tracing and context
    trace_id VARCHAR(255),
    span_id VARCHAR(255),
    parent_span_id VARCHAR(255),
    
    -- Audit and compliance
    tenant_id UUID NOT NULL,
    user_id UUID,
    ip_address INET,
    user_agent TEXT,
    
    -- Timestamps
    started_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    completed_at TIMESTAMPTZ,
    
    INDEX idx_mcp_executions_tool_id (tool_id),
    INDEX idx_mcp_executions_workflow (workflow_run_id),
    INDEX idx_mcp_executions_tenant (tenant_id),
    INDEX idx_mcp_executions_status (status),
    INDEX idx_mcp_executions_started_at (started_at)
);
```

### Resource Management
```sql
CREATE TABLE mcp_resources (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    uri VARCHAR(1024) NOT NULL,
    provider VARCHAR(255) NOT NULL,
    content_type VARCHAR(255),
    content_size BIGINT,
    content_hash VARCHAR(64),
    
    -- Caching configuration
    cache_ttl_seconds INTEGER,
    cache_key VARCHAR(512),
    last_fetched_at TIMESTAMPTZ,
    
    -- Access control
    tenant_id UUID NOT NULL,
    access_policy JSONB NOT NULL DEFAULT '{}',
    
    -- Metadata
    metadata JSONB NOT NULL DEFAULT '{}',
    tags TEXT[],
    
    -- Audit fields
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    
    UNIQUE(uri, tenant_id)
);

CREATE TABLE mcp_subscriptions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    resource_id UUID NOT NULL REFERENCES mcp_resources(id) ON DELETE CASCADE,
    connection_id VARCHAR(255) NOT NULL,
    subscription_uri VARCHAR(1024) NOT NULL,
    
    -- Subscription configuration
    filter_expression JSONB,
    max_events_per_minute INTEGER NOT NULL DEFAULT 60,
    
    -- Status tracking
    status subscription_status NOT NULL DEFAULT 'active',
    last_event_at TIMESTAMPTZ,
    event_count BIGINT NOT NULL DEFAULT 0,
    error_count BIGINT NOT NULL DEFAULT 0,
    
    -- Audit fields
    tenant_id UUID NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    expires_at TIMESTAMPTZ,
    
    INDEX idx_mcp_subscriptions_resource (resource_id),
    INDEX idx_mcp_subscriptions_connection (connection_id),
    INDEX idx_mcp_subscriptions_tenant (tenant_id)
);
```

## API Endpoints

### MCP Protocol Endpoints
- `WS /mcp/connect` - WebSocket MCP connection
- `POST /mcp/rpc` - HTTP JSON-RPC endpoint
- `GET /mcp/capabilities` - Service capabilities discovery
- `GET /mcp/health` - Health check endpoint

### Management Endpoints
- `GET /mcp/services` - List configured MCP services
- `POST /mcp/services` - Register new MCP service
- `PUT /mcp/services/{id}` - Update service configuration
- `DELETE /mcp/services/{id}` - Remove MCP service
- `GET /mcp/services/{id}/tools` - List available tools
- `POST /mcp/services/{id}/test` - Test service connectivity

### Tool Execution Endpoints
- `POST /mcp/tools/execute` - Execute tool directly
- `GET /mcp/tools` - List available tools
- `GET /mcp/tools/{id}` - Get tool details and schema
- `GET /mcp/tools/{id}/executions` - Get execution history

### Resource Management Endpoints
- `GET /mcp/resources` - List accessible resources
- `GET /mcp/resources/{uri}` - Fetch specific resource
- `POST /mcp/resources/subscribe` - Subscribe to resource changes
- `DELETE /mcp/resources/subscriptions/{id}` - Unsubscribe

## Security Considerations

### Transport Security
- TLS 1.3 for all external communications
- Certificate pinning for known services
- Perfect forward secrecy
- Secure cipher suites only

### Authentication and Authorization
- Multi-factor authentication for administrative access
- Service-to-service authentication with certificates
- Fine-grained RBAC for tool and resource access
- API key rotation and lifecycle management

### Data Protection
- Encryption at rest for sensitive configuration
- Secure credential storage with HSM integration
- Data masking for sensitive parameters in logs
- Compliance with data residency requirements

### Input Validation
- Comprehensive input sanitization
- JSON schema validation for all inputs
- Rate limiting and DoS protection
- Injection attack prevention

## Performance Optimizations

### Caching Strategy
- Multi-tier caching (L1: in-memory, L2: Redis)
- Intelligent cache warming and prefetching
- Cache invalidation based on resource changes
- Compression for large resources

### Connection Optimization
- Connection pooling and reuse
- Keep-alive for persistent connections
- Multiplexing for efficient resource usage
- Adaptive timeout configuration

### Execution Optimization
- Parallel tool execution with concurrency limits
- Result memoization for idempotent operations
- Streaming for large data transfers
- Lazy loading of tool definitions

## Monitoring and Observability

### Metrics Collection
- Tool execution latency and success rates
- Connection pool utilization
- Cache hit/miss ratios
- Resource access patterns
- Error rates by service and tool

### Distributed Tracing
- OpenTelemetry integration
- Request correlation across services
- Performance bottleneck identification
- Error root cause analysis

### Logging Strategy
- Structured logging with JSON format
- Configurable log levels per component
- Audit logging for compliance
- Error aggregation and alerting

### Health Monitoring
- Service health checks
- External service availability monitoring
- Resource utilization tracking
- Performance threshold alerting

## Testing Strategy

### Unit Tests
- Protocol implementation validation
- Tool execution logic testing
- Security function verification
- Cache behavior validation
- Error handling scenarios

### Integration Tests
- End-to-end MCP protocol flows
- External service integration
- Temporal workflow integration
- Database operations
- Authentication and authorization

### Performance Tests
- Load testing with concurrent connections
- Stress testing tool execution limits
- Cache performance under load
- Memory usage and leak detection
- Network resilience testing

### Security Tests
- Penetration testing for protocol implementation
- Authentication bypass attempts
- Input validation security testing
- Certificate validation testing
- Rate limiting effectiveness

## Deployment Considerations

### Container Configuration
- Multi-stage Docker builds for minimal image size
- Non-root user execution
- Resource limits and health checks
- Secrets management integration

### Kubernetes Deployment
- Horizontal Pod Autoscaler configuration
- Service mesh integration (Istio)
- Network policies for security
- Persistent volume claims for cache

### Environment Configuration
- Environment-specific service configurations
- Credential management per environment
- Feature flags for gradual rollouts
- Monitoring and alerting setup

### Scaling Strategy
- Horizontal scaling based on connection count
- Vertical scaling for memory-intensive operations
- Auto-scaling triggers and thresholds
- Geographic distribution considerations

## Disaster Recovery

### Backup and Restore
- Configuration backup procedures
- Execution history archival
- Cache reconstruction strategies
- Service dependency mapping

### Failover Mechanisms
- Multi-region deployment options
- Automatic failover for critical services
- Data synchronization between regions
- Recovery time objectives (RTO) planning

### Business Continuity
- Graceful degradation strategies
- Essential service identification
- Recovery priority planning
- Communication protocols during outages