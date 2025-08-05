# ADX CORE Plugin SDK Specification with MCP Integration

## Overview
The ADX CORE Plugin SDK provides developers with tools, APIs, and templates to build plugins that integrate seamlessly with the platform's Temporal-First architecture and Model Context Protocol (MCP) system. Plugins can create, manage, and interact with AI contexts while maintaining multi-tenant isolation and real-time synchronization.

## SDK Components

### 1. Core SDK (Rust)
```rust
// Main SDK crate
[dependencies]
adx-core-sdk = "1.0.0"

// SDK modules
use adx_core_sdk::{
    plugin::{AdxPlugin, McpPlugin, PluginContext, PluginMetadata},
    temporal::{workflow, activity, WorkflowResult, ActivityError},
    api::{Router, AppState, ApiError},
    database::{Migration, Repository},
    ui::{UiComponent, ReactComponent},
    events::{Event, EventHandler},
    permissions::{Permission, PermissionCheck},
    tenant::{TenantContext, TenantId},
    mcp::{
        Context, ContextId, ContextType, ContextManager, 
        ContextFilters, ContextSubscription, ContextUpdate,
        ConversationContext, WorkflowContext, McpClient,
        CreateContextRequest, UpdateContextRequest,
    },
};
```

### 2. Frontend SDK (TypeScript)
```typescript
// React hooks and components
import {
  useTemporalWorkflow,
  usePluginContext,
  useTenantContext,
  PluginProvider,
  WorkflowStatus,
  // MCP React hooks
  useContext,
  useCreateContext,
  useUpdateContext,
  useContextSearch,
  useContextUpdates,
  McpProvider,
} from '@adx-core/react-sdk';

// Plugin development utilities
import {
  createPluginComponent,
  registerPluginRoute,
  usePluginApi,
  // MCP plugin utilities
  createMcpPluginComponent,
  usePluginContextManager,
  ContextVisualization,
} from '@adx-core/plugin-sdk';
```

### 3. CLI Tools
```bash
# Plugin development CLI
adx-core create-plugin <name>     # Create new plugin
adx-core dev                      # Start development server
adx-core test                     # Run plugin tests
adx-core build                    # Build plugin for production
adx-core publish                  # Publish to marketplace
```

## Plugin API Reference

### Core Plugin Trait
```rust
#[async_trait]
pub trait AdxPlugin: Send + Sync {
    /// Plugin metadata and configuration
    fn metadata(&self) -> PluginMetadata;
    
    /// Called when plugin is activated
    async fn activate(&self, context: &PluginContext) -> Result<(), PluginError>;
    
    /// Called when plugin is deactivated
    async fn deactivate(&self) -> Result<(), PluginError>;
    
    /// Called when plugin is uninstalled
    async fn uninstall(&self) -> Result<(), PluginError>;
    
    /// Register database migrations
    fn register_database_migrations(&self) -> Vec<Migration> { vec![] }
    
    /// Register API routes
    fn register_routes(&self) -> Vec<PluginRoute> { vec![] }
    
    /// Register UI components
    fn register_ui_components(&self) -> Vec<UiComponent> { vec![] }
    
    /// Register Temporal workflows
    fn register_workflows(&self) -> Vec<WorkflowDefinition> { vec![] }
    
    /// Register event handlers
    fn register_event_handlers(&self) -> Vec<EventHandler> { vec![] }
}

/// Extended plugin trait for MCP integration
#[async_trait]
pub trait McpPlugin: AdxPlugin {
    /// Register custom context types with schemas
    async fn register_context_types(&self) -> Vec<ContextTypeDefinition> { vec![] }
    
    /// Handle context events (created, updated, deleted)
    async fn handle_context_event(&self, event: &ContextEvent) -> Result<(), PluginError> { Ok(()) }
    
    /// Validate custom context data before storage
    async fn validate_context(&self, context_type: &str, data: &serde_json::Value) -> Result<(), PluginError> { Ok(()) }
    
    /// Transform context data during schema migrations
    async fn migrate_context(&self, from_version: &str, to_version: &str, data: serde_json::Value) -> Result<serde_json::Value, PluginError> { Ok(data) }
    
    /// Register context-aware AI activities
    fn register_ai_activities(&self) -> Vec<AiActivityDefinition> { vec![] }
    
    /// Handle real-time context updates
    async fn handle_context_update(&self, update: &ContextUpdate) -> Result<(), PluginError> { Ok(()) }
}
```

### Plugin Context
```rust
pub struct PluginContext {
    pub tenant_id: TenantId,
    pub user_id: UserId,
    pub plugin_id: String,
    pub config: PluginConfig,
    pub temporal_client: TemporalClient,
    pub database: DatabaseConnection,
    pub event_bus: EventBus,
    pub mcp_client: McpClient,
    pub context_manager: Arc<dyn ContextManager>,
}

impl PluginContext {
    /// Register a UI component
    pub async fn register_ui_component(
        &self,
        name: &str,
        component: UiComponent,
    ) -> Result<(), PluginError>;
    
    /// Register API routes
    pub async fn register_routes(
        &self,
        prefix: &str,
        router: Router<AppState>,
    ) -> Result<(), PluginError>;
    
    /// Register Temporal workflow
    pub async fn register_workflow<W>(
        &self,
        name: &str,
        workflow: W,
    ) -> Result<(), PluginError>
    where
        W: TemporalWorkflow + Send + Sync + 'static;
    
    /// Run database migrations
    pub async fn run_migrations(
        &self,
        migrations: Vec<Migration>,
    ) -> Result<(), PluginError>;
    
    /// Register event handler
    pub async fn register_event_handler<H>(
        &self,
        event_type: &str,
        handler: H,
    ) -> Result<(), PluginError>
    where
        H: EventHandler + Send + Sync + 'static;

    // === MCP Integration Methods ===
    
    /// Create a new context with plugin-specific type
    pub async fn create_context(
        &self,
        context_type: ContextType,
        data: serde_json::Value,
    ) -> Result<Context, PluginError> {
        let metadata = ContextMetadata {
            created_by: self.user_id,
            tags: vec![format!("plugin:{}", self.plugin_id)],
            permissions: ContextPermissions {
                read: vec![self.user_id],
                write: vec![self.user_id],
                share: vec![],
                public_read: false,
                plugin_access: HashMap::from([(self.plugin_id.clone(), vec![ContextAction::Read, ContextAction::Write])]),
            },
            workflow_id: None,
            plugin_id: Some(self.plugin_id.clone()),
            parent_context_id: None,
            size_bytes: 0,
            access_count: 0,
            last_accessed: Utc::now(),
        };
        
        self.context_manager.create_context(
            self.tenant_id,
            context_type,
            data,
            metadata,
        ).await.map_err(PluginError::from)
    }
    
    /// Get an existing context by ID
    pub async fn get_context(&self, context_id: &ContextId) -> Result<Option<Context>, PluginError> {
        self.context_manager.get_context(
            context_id,
            &self.user_id,
            &self.tenant_id,
        ).await.map_err(PluginError::from)
    }
    
    /// Update an existing context
    pub async fn update_context(
        &self,
        context_id: &ContextId,
        data: serde_json::Value,
    ) -> Result<Context, PluginError> {
        self.context_manager.update_context(
            context_id,
            data,
            &self.user_id,
            &self.tenant_id,
        ).await.map_err(PluginError::from)
    }
    
    /// Search contexts with filters
    pub async fn search_contexts(
        &self,
        filters: ContextFilters,
    ) -> Result<Vec<Context>, PluginError> {
        let query = ContextQuery {
            text: filters.text,
            context_types: filters.context_types,
            tags: Some(vec![format!("plugin:{}", self.plugin_id)]),
            created_by: filters.created_by,
            date_range: filters.date_range,
            sort_by: None,
            limit: filters.limit,
            offset: filters.offset,
        };
        
        let result = self.context_manager.search_contexts(
            &self.tenant_id,
            &query,
            &self.user_id,
        ).await?;
        
        Ok(result.contexts)
    }
    
    /// Subscribe to context updates
    pub async fn subscribe_to_context_updates(
        &self,
        filters: ContextFilters,
    ) -> Result<ContextSubscription, PluginError> {
        // Implementation for plugin context subscriptions
        let subscription = self.mcp_client.subscribe(
            self.tenant_id,
            self.user_id,
            filters,
        ).await?;
        
        Ok(subscription)
    }
    
    /// Register a custom context type
    pub async fn register_context_type(
        &self,
        definition: ContextTypeDefinition,
    ) -> Result<(), PluginError> {
        self.context_manager.register_custom_type(
            &self.plugin_id,
            definition,
        ).await.map_err(PluginError::from)
    }
    
    /// Create a conversation context for AI interactions
    pub async fn create_conversation_context(
        &self,
        model: String,
        system_prompt: Option<String>,
    ) -> Result<ConversationContext, PluginError> {
        let conversation_data = json!({
            "messages": [],
            "model": model,
            "temperature": 0.7,
            "max_tokens": 1000,
            "system_prompt": system_prompt
        });
        
        let context = self.create_context(
            ContextType::Plugin(format!("{}_conversation", self.plugin_id)),
            conversation_data,
        ).await?;
        
        Ok(ConversationContext {
            context_id: context.id,
            messages: vec![],
            model,
            temperature: 0.7,
            max_tokens: 1000,
            system_prompt,
        })
    }
    
    /// Add a message to a conversation context
    pub async fn add_message_to_conversation(
        &self,
        context_id: &ContextId,
        role: MessageRole,
        content: String,
    ) -> Result<ConversationContext, PluginError> {
        let current_context = self.get_context(context_id).await?
            .ok_or(PluginError::ContextNotFound)?;
        
        let mut conversation: ConversationData = serde_json::from_value(current_context.data)?;
        conversation.messages.push(Message {
            role,
            content,
            timestamp: Utc::now(),
            metadata: None,
        });
        
        let updated_context = self.update_context(
            context_id,
            serde_json::to_value(&conversation)?,
        ).await?;
        
        Ok(ConversationContext {
            context_id: updated_context.id,
            messages: conversation.messages,
            model: conversation.model,
            temperature: conversation.temperature,
            max_tokens: conversation.max_tokens,
            system_prompt: conversation.system_prompt,
        })
    }
}
```

## Temporal Integration

### Workflow Macros
```rust
// Workflow definition
#[workflow]
pub async fn my_plugin_workflow(
    input: MyWorkflowInput,
) -> WorkflowResult<MyWorkflowOutput> {
    // Workflow implementation
}

// Activity definition
#[activity]
pub async fn my_plugin_activity(
    input: MyActivityInput,
) -> Result<MyActivityOutput, ActivityError> {
    // Activity implementation
}
```

### Workflow Utilities
```rust
// Temporal SDK utilities for plugins
use adx_core_sdk::temporal::{
    // Workflow execution
    temporal_sdk,
    WorkflowResult,
    WorkflowError,
    
    // Activity execution
    ActivityError,
    ActivityResult,
    
    // Time and scheduling
    Duration,
    sleep,
    sleep_until,
    now,
    
    // Parallel execution
    join,
    select,
    
    // Signals and queries
    signal,
    query,
    
    // Child workflows
    start_child_workflow,
    execute_child_workflow,
};
```

## Database Integration

### Migration System
```rust
pub struct Migration {
    pub version: String,
    pub sql: String,
    pub rollback_sql: Option<String>,
}

// Example migration
Migration {
    version: "001_create_my_table".to_string(),
    sql: r#"
        CREATE TABLE plugin_my_data (
            id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
            tenant_id UUID NOT NULL,
            data JSONB NOT NULL,
            created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
        );
    "#.to_string(),
    rollback_sql: Some("DROP TABLE plugin_my_data;".to_string()),
}
```

### Repository Pattern
```rust
#[async_trait]
pub trait MyPluginRepository: Send + Sync {
    async fn create(&self, data: MyData) -> Result<MyData, DatabaseError>;
    async fn get_by_id(&self, id: Uuid) -> Result<Option<MyData>, DatabaseError>;
    async fn list_by_tenant(&self, tenant_id: TenantId) -> Result<Vec<MyData>, DatabaseError>;
    async fn update(&self, id: Uuid, data: MyData) -> Result<MyData, DatabaseError>;
    async fn delete(&self, id: Uuid) -> Result<(), DatabaseError>;
}
```

## Frontend Integration

### React Hooks
```typescript
// Temporal workflow hook
export const useTemporalWorkflow = <T>(workflowType: string) => {
  const [status, setStatus] = useState<WorkflowStatus>('idle');
  const [result, setResult] = useState<T | null>(null);
  const [error, setError] = useState<string | null>(null);

  const execute = async (data: any) => {
    // Implementation
  };

  return { execute, status, result, error };
};

// Plugin context hook
export const usePluginContext = () => {
  const context = useContext(PluginContext);
  if (!context) {
    throw new Error('usePluginContext must be used within PluginProvider');
  }
  return context;
};

// Tenant context hook
export const useTenantContext = () => {
  const context = useContext(TenantContext);
  return context;
};
```

### Component Registration
```typescript
// Register React component
export const createPluginComponent = (
  name: string,
  component: React.ComponentType<any>
) => {
  return {
    name,
    component,
    type: 'react',
  };
};

// Example usage
const MyPluginWidget = createPluginComponent(
  'my-plugin-widget',
  ({ tenantId, config }) => {
    const { execute, status, result } = useTemporalWorkflow('my-workflow');
    
    return (
      <div className="my-plugin-widget">
        {/* Component implementation */}
      </div>
    );
  }
);
```

## Event System

### Event Handling
```rust
#[async_trait]
pub trait EventHandler: Send + Sync {
    async fn handle(&self, event: &Event) -> Result<(), EventError>;
}

// Example event handler
pub struct MyEventHandler;

#[async_trait]
impl EventHandler for MyEventHandler {
    async fn handle(&self, event: &Event) -> Result<(), EventError> {
        match event.event_type.as_str() {
            "user.created" => {
                // Handle user creation
                println!("New user created: {:?}", event.data);
            }
            "file.uploaded" => {
                // Handle file upload
                println!("File uploaded: {:?}", event.data);
            }
            _ => {
                // Ignore unknown events
            }
        }
        Ok(())
    }
}
```

### Event Publishing
```rust
// Publish events from plugins
impl PluginContext {
    pub async fn publish_event(
        &self,
        event_type: &str,
        data: serde_json::Value,
    ) -> Result<(), EventError> {
        let event = Event {
            id: Uuid::new_v4(),
            event_type: event_type.to_string(),
            data,
            tenant_id: self.tenant_id,
            plugin_id: Some(self.plugin_id.clone()),
            timestamp: Utc::now(),
        };
        
        self.event_bus.publish(event).await
    }
}
```

## Security and Permissions

### Permission System
```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Permission {
    // Basic permissions
    BasicAccess,
    ReadData,
    WriteData,
    DeleteData,
    
    // Advanced permissions
    AdminAccess,
    SystemConfig,
    UserManagement,
    TenantManagement,
    
    // Plugin-specific permissions
    Custom(String),
}

// Permission checking
impl PluginContext {
    pub async fn check_permission(
        &self,
        permission: Permission,
    ) -> Result<bool, PermissionError> {
        // Implementation
    }
    
    pub async fn require_permission(
        &self,
        permission: Permission,
    ) -> Result<(), PermissionError> {
        if !self.check_permission(permission).await? {
            return Err(PermissionError::AccessDenied);
        }
        Ok(())
    }
}
```

## Testing Framework

### Workflow Testing
```rust
#[cfg(test)]
mod tests {
    use super::*;
    use adx_core_sdk::testing::{WorkflowTestEnv, MockPluginContext};

    #[tokio::test]
    async fn test_my_workflow() {
        let mut env = WorkflowTestEnv::new().await;
        
        // Register activities
        env.register_activity(my_activity);
        
        // Execute workflow
        let result = env.execute_workflow(
            my_workflow,
            MyWorkflowInput { /* test data */ }
        ).await;
        
        assert!(result.is_ok());
    }
}
```

### Integration Testing
```rust
#[cfg(test)]
mod integration_tests {
    use super::*;
    use adx_core_sdk::testing::TestHarness;

    #[tokio::test]
    async fn test_plugin_lifecycle() {
        let harness = TestHarness::new().await;
        let plugin = MyPlugin::new();
        
        // Test activation
        let result = plugin.activate(&harness.context).await;
        assert!(result.is_ok());
        
        // Test functionality
        // ...
        
        // Test deactivation
        let result = plugin.deactivate().await;
        assert!(result.is_ok());
    }
}
```

## MCP-Specific Plugin Examples

### Example: AI-Powered Document Analysis Plugin

```rust
use adx_core_sdk::prelude::*;

pub struct DocumentAnalysisPlugin {
    ai_client: Arc<AiClient>,
}

#[async_trait]
impl McpPlugin for DocumentAnalysisPlugin {
    async fn register_context_types(&self) -> Vec<ContextTypeDefinition> {
        vec![
            ContextTypeDefinition {
                name: "document_analysis".to_string(),
                namespace: "doc_analyzer".to_string(),
                schema: document_analysis_schema(),
                version: "1.0.0".to_string(),
                description: "Context for document analysis results".to_string(),
                migrations: vec![],
            }
        ]
    }
    
    async fn handle_context_event(&self, event: &ContextEvent) -> Result<(), PluginError> {
        match event {
            ContextEvent::Created { context_id, context_type, .. } => {
                if let ContextType::Plugin(plugin_type) = context_type {
                    if plugin_type == "doc_analyzer_document_analysis" {
                        // Initialize analysis workflow
                        self.start_analysis_workflow(context_id).await?;
                    }
                }
            },
            ContextEvent::Updated { context_id, .. } => {
                // Handle context updates
                self.process_context_update(context_id).await?;
            },
            _ => {}
        }
        Ok(())
    }
    
    fn register_ai_activities(&self) -> Vec<AiActivityDefinition> {
        vec![
            AiActivityDefinition {
                name: "analyze_document".to_string(),
                input_schema: analyze_document_input_schema(),
                output_schema: analyze_document_output_schema(),
                context_aware: true,
                handler: Arc::new(|input| Box::pin(self.analyze_document_activity(input))),
            }
        ]
    }
}

impl DocumentAnalysisPlugin {
    async fn analyze_document_activity(
        &self,
        input: AnalyzeDocumentInput,
    ) -> Result<AnalyzeDocumentOutput, ActivityError> {
        // Get or create analysis context
        let context = if let Some(context_id) = input.context_id {
            self.plugin_context.get_context(&context_id).await?
        } else {
            Some(self.plugin_context.create_context(
                ContextType::Plugin("doc_analyzer_document_analysis".to_string()),
                json!({
                    "document_id": input.document_id,
                    "analysis_type": input.analysis_type,
                    "results": []
                }),
            ).await?)
        };
        
        // Perform AI analysis
        let analysis_result = self.ai_client.analyze_document(
            &input.document_content,
            &input.analysis_type,
        ).await?;
        
        // Update context with results
        if let Some(context) = context {
            let mut analysis_data: serde_json::Value = context.data;
            analysis_data["results"].as_array_mut()
                .unwrap()
                .push(json!(analysis_result));
            
            self.plugin_context.update_context(
                &context.id,
                analysis_data,
            ).await?;
        }
        
        Ok(AnalyzeDocumentOutput {
            analysis: analysis_result,
            context_id: context.map(|c| c.id),
        })
    }
}
```

### Example: React Component with MCP Integration

```typescript
import React, { useState, useEffect } from 'react';
import { useContext, useContextUpdates, useCreateContext } from '@adx-core/react-sdk';

interface DocumentAnalysisWidgetProps {
  documentId: string;
  tenantId: string;
}

export const DocumentAnalysisWidget: React.FC<DocumentAnalysisWidgetProps> = ({ 
  documentId, 
  tenantId 
}) => {
  const [analysisContextId, setAnalysisContextId] = useState<string | null>(null);
  const { context, loading, error } = useContext(analysisContextId);
  const { createContext, creating } = useCreateContext();
  
  // Subscribe to real-time updates
  useContextUpdates({
    context_types: ['doc_analyzer_document_analysis'],
    tags: [`document:${documentId}`],
  }, (update) => {
    // Handle real-time analysis updates
    console.log('Analysis updated:', update);
  });
  
  const startAnalysis = async () => {
    try {
      const newContext = await createContext({
        context_type: 'doc_analyzer_document_analysis',
        data: {
          document_id: documentId,
          analysis_type: 'comprehensive',
          results: []
        },
        metadata: {
          tags: [`document:${documentId}`, 'plugin:doc_analyzer'],
        }
      });
      
      setAnalysisContextId(newContext.id);
      
      // Trigger analysis workflow
      await fetch('/api/plugins/doc-analyzer/analyze', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          document_id: documentId,
          context_id: newContext.id,
        }),
      });
    } catch (err) {
      console.error('Failed to start analysis:', err);
    }
  };
  
  return (
    <div className="document-analysis-widget">
      <h3>Document Analysis</h3>
      
      {!analysisContextId && (
        <button 
          onClick={startAnalysis} 
          disabled={creating}
          className="btn btn-primary"
        >
          {creating ? 'Starting...' : 'Start Analysis'}
        </button>
      )}
      
      {analysisContextId && (
        <div className="analysis-results">
          {loading && <div className="spinner">Analyzing...</div>}
          {error && <div className="error">Error: {error}</div>}
          {context && (
            <div className="results">
              <h4>Analysis Results</h4>
              <pre>{JSON.stringify(context.data.results, null, 2)}</pre>
            </div>
          )}
        </div>
      )}
    </div>
  );
};
```

This comprehensive SDK specification provides developers with everything they need to build robust, secure, and MCP-integrated plugins for the ADX CORE platform. The MCP integration enables plugins to create intelligent, context-aware functionality that maintains state across workflow executions and provides real-time collaboration capabilities.