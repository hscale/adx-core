# MCP Server - Supporting Specifications

## Overview
This document provides additional specifications, standards, and guidelines that support the implementation of the MCP Server module. It covers integration patterns, data schemas, configuration standards, and operational procedures that complement the main requirements and design documents.

## Integration Specifications

### 1. ADX CORE Service Integration

#### Auth Service Integration
```rust
// Authentication integration patterns
pub struct MCPAuthContext {
    pub tenant_id: Uuid,
    pub user_id: Uuid,
    pub permissions: Vec<Permission>,
    pub roles: Vec<Role>,
    pub session_id: String,
    pub expires_at: DateTime<Utc>,
}

pub struct MCPPermission {
    pub resource: String,      // e.g., "mcp:tools:execute"
    pub action: String,        // e.g., "read", "write", "execute"
    pub scope: PermissionScope, // tenant, user, global
    pub conditions: Option<serde_json::Value>,
}

// Example permission checks
impl MCPServer {
    async fn check_tool_permission(
        &self,
        auth_context: &MCPAuthContext,
        tool_name: &str,
    ) -> Result<bool, AuthError> {
        let required_permission = MCPPermission {
            resource: format!("mcp:tools:{}", tool_name),
            action: "execute".to_string(),
            scope: PermissionScope::Tenant,
            conditions: None,
        };
        
        self.auth_service
            .check_permission(auth_context, &required_permission)
            .await
    }
}
```

#### Workflow Service Integration
```rust
// Temporal workflow integration patterns
#[temporal_workflow]
pub async fn mcp_tool_execution_workflow(
    input: MCPToolExecutionInput,
) -> Result<MCPToolExecutionResult, WorkflowError> {
    let activities = MCPActivities::new();
    
    // Step 1: Validate and authorize
    let auth_result = activities
        .validate_auth_activity(input.auth_context.clone())
        .await?;
    
    // Step 2: Execute tool with retry
    let execution_result = activities
        .execute_tool_activity(input.tool_request.clone())
        .retry_policy(RetryPolicy {
            initial_interval: Duration::from_secs(1),
            maximum_interval: Duration::from_secs(30),
            maximum_attempts: 3,
            backoff_coefficient: 2.0,
        })
        .await?;
    
    // Step 3: Log and audit
    activities
        .audit_execution_activity(input.clone(), execution_result.clone())
        .await?;
    
    Ok(execution_result)
}
```

#### File Service Integration
```rust
// File service integration for resource management
pub struct MCPFileResourceProvider {
    file_service: Arc<FileService>,
    tenant_context: TenantContext,
}

impl ResourceProvider for MCPFileResourceProvider {
    async fn get_resource(&self, uri: &str) -> Result<Resource, ResourceError> {
        // Parse file:// URI
        let file_path = self.parse_file_uri(uri)?;
        
        // Get file through file service with tenant isolation
        let file_content = self.file_service
            .get_file(&self.tenant_context, &file_path)
            .await?;
        
        Ok(Resource {
            uri: uri.to_string(),
            content: ResourceContent::Binary(file_content),
            metadata: self.get_file_metadata(&file_path).await?,
            mime_type: self.detect_mime_type(&file_path),
            last_modified: Utc::now(),
        })
    }
}
```

### 2. External Service Integration Patterns

#### OpenAI Integration
```yaml
# OpenAI service configuration
openai_service:
  name: "openai-gpt"
  endpoint: "https://api.openai.com/v1"
  auth_method: "api_key"
  auth_config:
    api_key_secret: "openai-api-key"
  capabilities:
    - "chat_completion"
    - "embeddings"
    - "image_generation"
  tools:
    - name: "gpt-4-chat"
      description: "GPT-4 chat completion"
      input_schema:
        type: "object"
        properties:
          messages:
            type: "array"
            items:
              type: "object"
              properties:
                role: { type: "string", enum: ["user", "assistant", "system"] }
                content: { type: "string" }
          max_tokens: { type: "integer", minimum: 1, maximum: 4096 }
          temperature: { type: "number", minimum: 0, maximum: 2 }
        required: ["messages"]
```

#### Anthropic Claude Integration
```yaml
# Anthropic service configuration
anthropic_service:
  name: "anthropic-claude"
  endpoint: "https://api.anthropic.com/v1"
  auth_method: "api_key"
  auth_config:
    api_key_secret: "anthropic-api-key"
    version: "2023-06-01"
  tools:
    - name: "claude-3-chat"
      description: "Claude 3 chat completion"
      input_schema:
        type: "object"
        properties:
          messages:
            type: "array"
            items:
              type: "object"
              properties:
                role: { type: "string", enum: ["user", "assistant"] }
                content: { type: "string" }
          max_tokens: { type: "integer", minimum: 1, maximum: 8192 }
          system: { type: "string" }
        required: ["messages", "max_tokens"]
```

## Configuration Specifications

### 1. Service Configuration Schema

```yaml
# MCP Server configuration schema
mcp_server:
  # Server configuration
  server:
    host: "0.0.0.0"
    port: 8080
    websocket_port: 8081
    max_connections: 1000
    connection_timeout_ms: 30000
    read_timeout_ms: 60000
    write_timeout_ms: 60000
    
  # Protocol configuration
  protocol:
    version: "1.0"
    supported_versions: ["1.0", "0.9"]
    max_message_size: "10MB"
    heartbeat_interval_ms: 30000
    capability_exchange_timeout_ms: 5000
    
  # Security configuration
  security:
    tls:
      enabled: true
      cert_file: "/etc/certs/server.crt"
      key_file: "/etc/certs/server.key"
      ca_file: "/etc/certs/ca.crt"
      verify_client: true
    auth:
      methods: ["jwt", "api_key", "client_cert"]
      jwt_secret: "${JWT_SECRET}"
      api_key_header: "X-API-Key"
      session_timeout_ms: 3600000
    
  # Cache configuration
  cache:
    type: "redis"
    redis:
      url: "${REDIS_URL}"
      db: 0
      pool_size: 20
      connection_timeout_ms: 5000
    memory:
      max_size: "1GB"
      ttl_seconds: 3600
    compression:
      enabled: true
      algorithm: "gzip"
      min_size: "1KB"
      
  # Database configuration
  database:
    url: "${DATABASE_URL}"
    max_connections: 20
    min_connections: 5
    connection_timeout_ms: 30000
    statement_timeout_ms: 60000
    migration_timeout_ms: 300000
    
  # Temporal configuration
  temporal:
    host: "${TEMPORAL_HOST}"
    port: 7233
    namespace: "adx-core"
    task_queue: "mcp-server"
    max_concurrent_activities: 100
    activity_timeout_ms: 300000
    
  # Tool configuration
  tools:
    builtin:
      enabled: true
      sandbox: true
      max_execution_time_ms: 30000
      max_memory_mb: 512
      max_concurrent: 10
    external:
      discovery_interval_ms: 60000
      health_check_interval_ms: 30000
      circuit_breaker:
        failure_threshold: 5
        timeout_ms: 60000
        
  # Resource configuration
  resources:
    providers:
      file:
        enabled: true
        base_path: "/data"
        allowed_extensions: [".txt", ".json", ".xml", ".csv"]
        max_file_size: "100MB"
      http:
        enabled: true
        timeout_ms: 30000
        max_redirects: 5
        allowed_domains: []
      database:
        enabled: true
        read_only: true
        query_timeout_ms: 30000
        
  # Monitoring configuration
  monitoring:
    metrics:
      enabled: true
      endpoint: "/metrics"
      interval_ms: 15000
    tracing:
      enabled: true
      endpoint: "${JAEGER_ENDPOINT}"
      sample_rate: 0.1
    logging:
      level: "info"
      format: "json"
      audit: true
      retention_days: 90
```

### 2. Environment Configuration

```bash
# Environment variables for MCP Server
# Database
DATABASE_URL=postgresql://user:pass@localhost/adx_core
REDIS_URL=redis://localhost:6379

# Temporal
TEMPORAL_HOST=temporal.adx-core.svc.cluster.local
TEMPORAL_NAMESPACE=adx-core

# Security
JWT_SECRET=your-jwt-secret-here
ENCRYPTION_KEY=your-encryption-key-here

# External Services
OPENAI_API_KEY=sk-...
ANTHROPIC_API_KEY=ant-...

# Monitoring
JAEGER_ENDPOINT=http://jaeger.monitoring.svc.cluster.local:14268/api/traces
PROMETHEUS_PUSHGATEWAY=http://pushgateway.monitoring.svc.cluster.local:9091

# Feature Flags
FEATURE_BUILTIN_TOOLS=true
FEATURE_EXTERNAL_SERVICES=true
FEATURE_RESOURCE_SUBSCRIPTIONS=true
FEATURE_ADVANCED_CACHING=true
```

## Data Schemas

### 1. MCP Protocol Message Schemas

```json
{
  "definitions": {
    "MCPRequest": {
      "type": "object",
      "properties": {
        "jsonrpc": { "type": "string", "const": "2.0" },
        "id": { "type": ["string", "number", "null"] },
        "method": { "type": "string" },
        "params": { "type": "object" }
      },
      "required": ["jsonrpc", "method"]
    },
    
    "MCPResponse": {
      "type": "object",
      "properties": {
        "jsonrpc": { "type": "string", "const": "2.0" },
        "id": { "type": ["string", "number", "null"] },
        "result": {},
        "error": {
          "type": "object",
          "properties": {
            "code": { "type": "integer" },
            "message": { "type": "string" },
            "data": {}
          },
          "required": ["code", "message"]
        }
      },
      "required": ["jsonrpc", "id"],
      "oneOf": [
        { "required": ["result"] },
        { "required": ["error"] }
      ]
    },
    
    "ToolDefinition": {
      "type": "object",
      "properties": {
        "name": { "type": "string" },
        "description": { "type": "string" },
        "inputSchema": { "$ref": "#/definitions/JSONSchema" },
        "outputSchema": { "$ref": "#/definitions/JSONSchema" },
        "version": { "type": "string" },
        "category": { "type": "string" },
        "tags": {
          "type": "array",
          "items": { "type": "string" }
        },
        "metadata": { "type": "object" }
      },
      "required": ["name", "description", "inputSchema"]
    },
    
    "ResourceInfo": {
      "type": "object",
      "properties": {
        "uri": { "type": "string", "format": "uri" },
        "name": { "type": "string" },
        "description": { "type": "string" },
        "mimeType": { "type": "string" },
        "size": { "type": "integer", "minimum": 0 },
        "lastModified": { "type": "string", "format": "date-time" },
        "metadata": { "type": "object" }
      },
      "required": ["uri", "name"]
    }
  }
}
```

### 2. Database Schema Extensions

```sql
-- Enum types for MCP Server
CREATE TYPE auth_method_enum AS ENUM (
    'api_key', 'bearer_token', 'client_certificate', 'oauth2', 'custom'
);

CREATE TYPE service_status AS ENUM (
    'active', 'inactive', 'maintenance', 'error'
);

CREATE TYPE tool_status AS ENUM (
    'active', 'deprecated', 'disabled', 'maintenance'
);

CREATE TYPE execution_status AS ENUM (
    'pending', 'running', 'completed', 'failed', 'cancelled', 'timeout'
);

CREATE TYPE subscription_status AS ENUM (
    'active', 'paused', 'expired', 'cancelled'
);

-- Indexes for performance optimization
CREATE INDEX CONCURRENTLY idx_mcp_services_tenant_status 
ON mcp_services(tenant_id, status) 
WHERE status = 'active';

CREATE INDEX CONCURRENTLY idx_mcp_tools_service_category 
ON mcp_tools(service_id, category) 
WHERE status = 'active';

CREATE INDEX CONCURRENTLY idx_mcp_executions_time_range 
ON mcp_executions(started_at, completed_at) 
WHERE status IN ('completed', 'failed');

-- Materialized view for service metrics
CREATE MATERIALIZED VIEW mcp_service_metrics AS
SELECT 
    s.id as service_id,
    s.name as service_name,
    s.tenant_id,
    COUNT(t.id) as tool_count,
    COUNT(CASE WHEN t.status = 'active' THEN 1 END) as active_tools,
    COUNT(e.id) as total_executions,
    COUNT(CASE WHEN e.status = 'completed' THEN 1 END) as successful_executions,
    AVG(CASE WHEN e.execution_time_ms IS NOT NULL THEN e.execution_time_ms END) as avg_execution_time,
    MAX(e.started_at) as last_execution
FROM mcp_services s
LEFT JOIN mcp_tools t ON s.id = t.service_id
LEFT JOIN mcp_executions e ON t.id = e.tool_id
WHERE s.status = 'active'
GROUP BY s.id, s.name, s.tenant_id;

-- Refresh function for materialized view
CREATE OR REPLACE FUNCTION refresh_mcp_service_metrics()
RETURNS void AS $$
BEGIN
    REFRESH MATERIALIZED VIEW CONCURRENTLY mcp_service_metrics;
END;
$$ LANGUAGE plpgsql;

-- Function to clean up old executions
CREATE OR REPLACE FUNCTION cleanup_old_mcp_executions(days_to_keep INTEGER DEFAULT 90)
RETURNS INTEGER AS $$
DECLARE
    deleted_count INTEGER;
BEGIN
    DELETE FROM mcp_executions 
    WHERE started_at < NOW() - INTERVAL '1 day' * days_to_keep;
    
    GET DIAGNOSTICS deleted_count = ROW_COUNT;
    RETURN deleted_count;
END;
$$ LANGUAGE plpgsql;
```

## Operational Procedures

### 1. Service Deployment

```yaml
# Kubernetes deployment configuration
apiVersion: apps/v1
kind: Deployment
metadata:
  name: mcp-server
  namespace: adx-core
spec:
  replicas: 3
  selector:
    matchLabels:
      app: mcp-server
  template:
    metadata:
      labels:
        app: mcp-server
    spec:
      containers:
      - name: mcp-server
        image: adx-core/mcp-server:latest
        ports:
        - containerPort: 8080
          name: http
        - containerPort: 8081
          name: websocket
        env:
        - name: DATABASE_URL
          valueFrom:
            secretKeyRef:
              name: database-credentials
              key: url
        - name: REDIS_URL
          valueFrom:
            secretKeyRef:
              name: redis-credentials
              key: url
        resources:
          requests:
            cpu: 500m
            memory: 1Gi
          limits:
            cpu: 2000m
            memory: 4Gi
        livenessProbe:
          httpGet:
            path: /health
            port: 8080
          initialDelaySeconds: 30
          periodSeconds: 10
        readinessProbe:
          httpGet:
            path: /ready
            port: 8080
          initialDelaySeconds: 5
          periodSeconds: 5
```

### 2. Service Discovery Configuration

```yaml
# Service and ingress configuration
apiVersion: v1
kind: Service
metadata:
  name: mcp-server
  namespace: adx-core
spec:
  selector:
    app: mcp-server
  ports:
  - name: http
    port: 80
    targetPort: 8080
  - name: websocket
    port: 8081
    targetPort: 8081
---
apiVersion: networking.k8s.io/v1
kind: Ingress
metadata:
  name: mcp-server
  namespace: adx-core
  annotations:
    nginx.ingress.kubernetes.io/websocket-services: "mcp-server"
    nginx.ingress.kubernetes.io/proxy-read-timeout: "3600"
    nginx.ingress.kubernetes.io/proxy-send-timeout: "3600"
spec:
  tls:
  - hosts:
    - mcp.adx-core.com
    secretName: mcp-server-tls
  rules:
  - host: mcp.adx-core.com
    http:
      paths:
      - path: /
        pathType: Prefix
        backend:
          service:
            name: mcp-server
            port:
              number: 80
```

### 3. Monitoring and Alerting

```yaml
# Prometheus monitoring rules
groups:
- name: mcp-server
  rules:
  - alert: MCPServerHighErrorRate
    expr: rate(mcp_requests_total{status="error"}[5m]) > 0.1
    for: 2m
    labels:
      severity: warning
    annotations:
      summary: "High error rate in MCP Server"
      description: "Error rate is {{ $value }} errors per second"
      
  - alert: MCPServerHighLatency
    expr: histogram_quantile(0.95, rate(mcp_response_time_seconds_bucket[5m])) > 5
    for: 5m
    labels:
      severity: warning
    annotations:
      summary: "High latency in MCP Server"
      description: "95th percentile latency is {{ $value }} seconds"
      
  - alert: MCPServerConnectionPoolExhausted
    expr: mcp_connection_pool_active / mcp_connection_pool_max > 0.9
    for: 1m
    labels:
      severity: critical
    annotations:
      summary: "MCP Server connection pool nearly exhausted"
      description: "Connection pool utilization is {{ $value }}%"
      
  - alert: MCPServerMemoryUsageHigh
    expr: process_resident_memory_bytes / process_virtual_memory_max_bytes > 0.8
    for: 5m
    labels:
      severity: warning
    annotations:
      summary: "High memory usage in MCP Server"
      description: "Memory usage is {{ $value }}% of available"
```

### 4. Backup and Recovery Procedures

```bash
#!/bin/bash
# MCP Server backup script

set -euo pipefail

BACKUP_DIR="/backups/mcp-server"
DATE=$(date +%Y%m%d_%H%M%S)
BACKUP_PATH="${BACKUP_DIR}/${DATE}"

# Create backup directory
mkdir -p "${BACKUP_PATH}"

# Backup database schema and data
pg_dump "${DATABASE_URL}" \
  --schema-only \
  --no-privileges \
  --no-owner \
  > "${BACKUP_PATH}/schema.sql"

pg_dump "${DATABASE_URL}" \
  --data-only \
  --table=mcp_services \
  --table=mcp_tools \
  --table=mcp_resources \
  > "${BACKUP_PATH}/data.sql"

# Backup configuration
kubectl get configmap mcp-server-config -o yaml > "${BACKUP_PATH}/config.yaml"
kubectl get secret mcp-server-secrets -o yaml > "${BACKUP_PATH}/secrets.yaml"

# Create compressed archive
tar -czf "${BACKUP_DIR}/mcp-server-${DATE}.tar.gz" -C "${BACKUP_DIR}" "${DATE}"

# Cleanup old backups (keep last 7 days)
find "${BACKUP_DIR}" -name "mcp-server-*.tar.gz" -mtime +7 -delete

echo "Backup completed: ${BACKUP_DIR}/mcp-server-${DATE}.tar.gz"
```

## Security Guidelines

### 1. Input Validation Standards

```rust
// Input validation patterns
pub struct InputValidator {
    max_string_length: usize,
    max_array_length: usize,
    max_object_depth: usize,
    allowed_mime_types: HashSet<String>,
}

impl InputValidator {
    pub fn validate_tool_input(
        &self,
        input: &serde_json::Value,
        schema: &JSONSchema,
    ) -> Result<(), ValidationError> {
        // JSON schema validation
        if !schema.is_valid(input) {
            return Err(ValidationError::SchemaViolation);
        }
        
        // Size limits
        self.check_size_limits(input)?;
        
        // Content validation
        self.check_content_safety(input)?;
        
        // Injection prevention
        self.check_injection_patterns(input)?;
        
        Ok(())
    }
    
    fn check_injection_patterns(&self, value: &serde_json::Value) -> Result<(), ValidationError> {
        match value {
            serde_json::Value::String(s) => {
                // Check for SQL injection patterns
                if s.to_lowercase().contains("union select") ||
                   s.to_lowercase().contains("drop table") ||
                   s.contains("../") ||
                   s.contains("..\\") {
                    return Err(ValidationError::InjectionDetected);
                }
            },
            serde_json::Value::Array(arr) => {
                for item in arr {
                    self.check_injection_patterns(item)?;
                }
            },
            serde_json::Value::Object(obj) => {
                for (_, value) in obj {
                    self.check_injection_patterns(value)?;
                }
            },
            _ => {}
        }
        Ok(())
    }
}
```

### 2. Audit Logging Standards

```rust
// Audit logging structure
#[derive(Serialize)]
pub struct AuditEvent {
    pub event_id: Uuid,
    pub timestamp: DateTime<Utc>,
    pub event_type: AuditEventType,
    pub tenant_id: Uuid,
    pub user_id: Option<Uuid>,
    pub resource: String,
    pub action: String,
    pub outcome: AuditOutcome,
    pub details: serde_json::Value,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub trace_id: Option<String>,
}

#[derive(Serialize)]
pub enum AuditEventType {
    Authentication,
    Authorization,
    ToolExecution,
    ResourceAccess,
    ConfigurationChange,
    SecurityViolation,
}

impl MCPServer {
    async fn audit_tool_execution(&self, context: &ExecutionContext, result: &ToolResult) {
        let event = AuditEvent {
            event_id: Uuid::new_v4(),
            timestamp: Utc::now(),
            event_type: AuditEventType::ToolExecution,
            tenant_id: context.tenant_id,
            user_id: Some(context.user_id),
            resource: format!("tool:{}", context.tool_name),
            action: "execute".to_string(),
            outcome: if result.success { 
                AuditOutcome::Success 
            } else { 
                AuditOutcome::Failure 
            },
            details: serde_json::json!({
                "tool_name": context.tool_name,
                "execution_time_ms": result.execution_time.as_millis(),
                "input_size": context.input.to_string().len(),
                "output_size": result.output.to_string().len(),
            }),
            ip_address: context.ip_address.clone(),
            user_agent: context.user_agent.clone(),
            trace_id: context.trace_id.clone(),
        };
        
        self.audit_logger.log(event).await;
    }
}
```

## Performance Standards

### 1. Benchmarking Requirements

```rust
// Performance benchmark tests
#[cfg(test)]
mod benchmarks {
    use super::*;
    use criterion::{criterion_group, criterion_main, Criterion};
    
    fn bench_tool_execution(c: &mut Criterion) {
        let rt = tokio::runtime::Runtime::new().unwrap();
        let server = rt.block_on(create_test_server());
        
        c.bench_function("tool_execution", |b| {
            b.to_async(&rt).iter(|| async {
                let request = create_test_tool_request();
                server.execute_tool(request).await.unwrap()
            })
        });
    }
    
    fn bench_resource_fetch(c: &mut Criterion) {
        let rt = tokio::runtime::Runtime::new().unwrap();
        let server = rt.block_on(create_test_server());
        
        c.bench_function("resource_fetch", |b| {
            b.to_async(&rt).iter(|| async {
                server.get_resource("test://resource").await.unwrap()
            })
        });
    }
    
    criterion_group!(benches, bench_tool_execution, bench_resource_fetch);
    criterion_main!(benches);
}
```

### 2. Load Testing Configuration

```javascript
// K6 load testing script
import http from 'k6/http';
import ws from 'k6/ws';
import { check, sleep } from 'k6';

export let options = {
  stages: [
    { duration: '2m', target: 100 }, // Ramp up
    { duration: '5m', target: 100 }, // Stay at 100 users
    { duration: '2m', target: 200 }, // Ramp up to 200 users
    { duration: '5m', target: 200 }, // Stay at 200 users
    { duration: '2m', target: 0 },   // Ramp down
  ],
  thresholds: {
    http_req_duration: ['p(95)<5000'], // 95% of requests under 5s
    http_req_failed: ['rate<0.1'],     // Error rate under 10%
    ws_session_duration: ['p(95)<30000'], // WebSocket sessions under 30s
  },
};

export default function() {
  // HTTP API test
  let response = http.post('http://mcp-server:8080/mcp/tools/execute', 
    JSON.stringify({
      tool: 'test-tool',
      parameters: { message: 'Hello World' }
    }), 
    { headers: { 'Content-Type': 'application/json' } }
  );
  
  check(response, {
    'status is 200': (r) => r.status === 200,
    'response time < 5s': (r) => r.timings.duration < 5000,
  });
  
  // WebSocket test
  let url = 'ws://mcp-server:8081/mcp/connect';
  let response_ws = ws.connect(url, {}, function(socket) {
    socket.on('open', function() {
      socket.send(JSON.stringify({
        jsonrpc: '2.0',
        method: 'tools/list',
        id: 1
      }));
    });
    
    socket.on('message', function(message) {
      let data = JSON.parse(message);
      check(data, {
        'valid response': (d) => d.jsonrpc === '2.0',
        'has result': (d) => d.result !== undefined,
      });
    });
    
    sleep(1);
  });
  
  sleep(1);
}
```

## Compliance and Documentation Standards

### 1. API Documentation Requirements

```yaml
# OpenAPI specification structure
openapi: 3.0.0
info:
  title: MCP Server API
  version: 1.0.0
  description: Model Context Protocol Server for ADX CORE
  contact:
    name: ADX Core Team
    email: api@adx-core.com
  license:
    name: Proprietary
    
servers:
- url: https://api.adx-core.com/mcp
  description: Production server
- url: https://staging-api.adx-core.com/mcp
  description: Staging server

security:
- BearerAuth: []
- ApiKeyAuth: []

paths:
  /tools:
    get:
      summary: List available tools
      description: Returns a list of all available tools for the authenticated tenant
      tags: [Tools]
      parameters:
      - name: category
        in: query
        schema:
          type: string
        description: Filter tools by category
      responses:
        '200':
          description: List of tools
          content:
            application/json:
              schema:
                type: array
                items:
                  $ref: '#/components/schemas/ToolDefinition'
        '401':
          $ref: '#/components/responses/Unauthorized'
        '403':
          $ref: '#/components/responses/Forbidden'
```

### 2. Code Documentation Standards

```rust
//! # MCP Server Module
//! 
//! This module implements the Model Context Protocol (MCP) server for ADX CORE.
//! It provides a standardized interface for integrating with AI services and tools.
//! 
//! ## Architecture
//! 
//! The MCP server follows a layered architecture:
//! - **Protocol Layer**: Handles MCP message parsing and validation
//! - **Tool Layer**: Manages tool registration and execution
//! - **Resource Layer**: Provides access to external resources
//! - **Security Layer**: Enforces authentication and authorization
//! 
//! ## Usage
//! 
//! ```rust
//! use mcp_server::{MCPServer, MCPConfig};
//! 
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let config = MCPConfig::from_env()?;
//!     let server = MCPServer::new(config).await?;
//!     server.start().await?;
//!     Ok(())
//! }
//! ```
//! 
//! ## Security Considerations
//! 
//! - All external communications use TLS 1.3
//! - Tool execution is sandboxed
//! - Input validation prevents injection attacks
//! - Audit logging tracks all operations

/// Represents the main MCP server instance
/// 
/// The `MCPServer` struct is the central component that coordinates all MCP operations.
/// It manages connections, routes requests, and ensures security policies are enforced.
/// 
/// # Examples
/// 
/// ```rust
/// use mcp_server::{MCPServer, MCPConfig};
/// 
/// let config = MCPConfig::default();
/// let server = MCPServer::new(config).await?;
/// ```
pub struct MCPServer {
    /// Server configuration
    config: MCPConfig,
    /// Protocol handler for MCP messages
    protocol: Arc<ProtocolHandler>,
    /// Tool registry for managing available tools
    tools: Arc<ToolRegistry>,
    /// Resource manager for external resource access
    resources: Arc<ResourceManager>,
    /// Security manager for authentication and authorization
    security: Arc<SecurityManager>,
}

impl MCPServer {
    /// Creates a new MCP server instance
    /// 
    /// # Arguments
    /// 
    /// * `config` - Server configuration parameters
    /// 
    /// # Returns
    /// 
    /// Returns a `Result` containing the server instance or an error
    /// 
    /// # Errors
    /// 
    /// This function will return an error if:
    /// - Database connection fails
    /// - Redis connection fails
    /// - TLS certificates are invalid
    /// - Required environment variables are missing
    pub async fn new(config: MCPConfig) -> Result<Self, MCPServerError> {
        // Implementation details...
    }
}
```

This supporting specifications document provides comprehensive guidance for implementing, deploying, and maintaining the MCP Server module while ensuring it integrates seamlessly with the ADX CORE ecosystem and meets all security, performance, and compliance requirements.