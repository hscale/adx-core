#!/bin/bash
# ADX CORE - MVP Foundation Structure Generator
# Generates all empty code files for the MVP Foundation implementation
# Run from project root: ./scripts/dev/generators/generate-mvp-structure.sh

set -e

PROJECT_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../../" && pwd)"
cd "$PROJECT_ROOT"

echo "🚀 Generating ADX CORE MVP Foundation structure..."
echo "Project root: $PROJECT_ROOT"

# Function to create file with header comment
create_file() {
    local file_path="$1"
    local description="$2"
    local file_type="$3"

    # Create directory if it doesn't exist
    mkdir -p "$(dirname "$file_path")"

    case "$file_type" in
        "rust")
            cat > "$file_path" << EOF
// ADX CORE - $description
// TODO: Implement $description

EOF
            ;;
        "typescript")
            cat > "$file_path" << EOF
// ADX CORE - $description
// TODO: Implement $description

export {};
EOF
            ;;
        "javascript")
            cat > "$file_path" << EOF
// ADX CORE - $description
// TODO: Implement $description

EOF
            ;;
        "sql")
            cat > "$file_path" << EOF
-- ADX CORE - $description
-- TODO: Implement $description

EOF
            ;;
        "yaml")
            cat > "$file_path" << EOF
# ADX CORE - $description
# TODO: Implement $description

EOF
            ;;
        "dockerfile")
            cat > "$file_path" << EOF
# ADX CORE - $description
# TODO: Implement $description

FROM scratch
EOF
            ;;
        "makefile")
            cat > "$file_path" << EOF
# ADX CORE - $description
# TODO: Implement $description

.PHONY: help
help:
	@echo "TODO: Implement targets"
EOF
            ;;
        "json")
            cat > "$file_path" << EOF
{
  "_comment": "ADX CORE - $description",
  "_todo": "Implement $description"
}
EOF
            ;;
        "toml")
            cat > "$file_path" << EOF
# ADX CORE - $description
# TODO: Implement $description

EOF
            ;;
        *)
            cat > "$file_path" << EOF
# ADX CORE - $description
# TODO: Implement $description

EOF
            ;;
    esac

    echo "Created: $file_path"
}

echo "📁 Creating backend services structure..."

# Backend - Auth Service
create_file "backend/services/auth-service/src/handlers/auth.rs" "Authentication handlers" "rust"
create_file "backend/services/auth-service/src/handlers/health.rs" "Health check handlers" "rust"
create_file "backend/services/auth-service/src/handlers/sessions.rs" "Session management handlers" "rust"
create_file "backend/services/auth-service/src/handlers/users.rs" "User management handlers" "rust"

create_file "backend/services/auth-service/src/models/mod.rs" "Authentication models module" "rust"
create_file "backend/services/auth-service/src/models/user.rs" "User data models" "rust"
create_file "backend/services/auth-service/src/models/session.rs" "Session data models" "rust"
create_file "backend/services/auth-service/src/models/auth.rs" "Authentication data models" "rust"

create_file "backend/services/auth-service/src/services/mod.rs" "Authentication services module" "rust"
create_file "backend/services/auth-service/src/services/auth_service.rs" "Authentication service implementation" "rust"
create_file "backend/services/auth-service/src/services/user_service.rs" "User management service" "rust"
create_file "backend/services/auth-service/src/services/session_service.rs" "Session management service" "rust"

create_file "backend/services/auth-service/src/repositories/mod.rs" "Authentication repositories module" "rust"
create_file "backend/services/auth-service/src/repositories/user_repository.rs" "User data repository" "rust"
create_file "backend/services/auth-service/src/repositories/session_repository.rs" "Session data repository" "rust"

create_file "backend/services/auth-service/src/workflows/mod.rs" "Authentication workflows module" "rust"
create_file "backend/services/auth-service/src/workflows/user_onboarding.rs" "User onboarding workflow" "rust"
create_file "backend/services/auth-service/src/workflows/password_reset.rs" "Password reset workflow" "rust"
create_file "backend/services/auth-service/src/workflows/session_management.rs" "Session management workflow" "rust"

create_file "backend/services/auth-service/src/activities/mod.rs" "Authentication activities module" "rust"
create_file "backend/services/auth-service/src/activities/email.rs" "Email notification activities" "rust"
create_file "backend/services/auth-service/src/activities/validation.rs" "User validation activities" "rust"
create_file "backend/services/auth-service/src/activities/database.rs" "Database operation activities" "rust"

create_file "backend/services/auth-service/src/middleware/mod.rs" "Authentication middleware module" "rust"
create_file "backend/services/auth-service/src/middleware/auth.rs" "Authentication middleware" "rust"
create_file "backend/services/auth-service/src/middleware/rate_limit.rs" "Rate limiting middleware" "rust"
create_file "backend/services/auth-service/src/middleware/tenant.rs" "Tenant context middleware" "rust"

create_file "backend/services/auth-service/src/config/mod.rs" "Configuration module" "rust"
create_file "backend/services/auth-service/src/config/database.rs" "Database configuration" "rust"
create_file "backend/services/auth-service/src/config/temporal.rs" "Temporal configuration" "rust"

create_file "backend/services/auth-service/Cargo.toml" "Auth service dependencies" "toml"
create_file "backend/services/auth-service/Dockerfile" "Auth service container" "dockerfile"
create_file "backend/services/auth-service/.env.example" "Auth service environment template" "text"

# Backend - Workflow Service
create_file "backend/services/workflow-service/src/main.rs" "Workflow service main entry point" "rust"
create_file "backend/services/workflow-service/src/handlers/mod.rs" "Workflow handlers module" "rust"
create_file "backend/services/workflow-service/src/handlers/workflow.rs" "Workflow management handlers" "rust"
create_file "backend/services/workflow-service/src/handlers/execution.rs" "Workflow execution handlers" "rust"
create_file "backend/services/workflow-service/src/handlers/template.rs" "Workflow template handlers" "rust"

create_file "backend/services/workflow-service/src/models/mod.rs" "Workflow models module" "rust"
create_file "backend/services/workflow-service/src/models/workflow.rs" "Workflow definition models" "rust"
create_file "backend/services/workflow-service/src/models/execution.rs" "Workflow execution models" "rust"
create_file "backend/services/workflow-service/src/models/template.rs" "Workflow template models" "rust"

create_file "backend/services/workflow-service/src/services/mod.rs" "Workflow services module" "rust"
create_file "backend/services/workflow-service/src/services/workflow_service.rs" "Workflow orchestration service" "rust"
create_file "backend/services/workflow-service/src/services/execution_service.rs" "Workflow execution service" "rust"
create_file "backend/services/workflow-service/src/services/template_service.rs" "Workflow template service" "rust"

create_file "backend/services/workflow-service/src/workflows/mod.rs" "Core workflows module" "rust"
create_file "backend/services/workflow-service/src/workflows/user_management/mod.rs" "User management workflows" "rust"
create_file "backend/services/workflow-service/src/workflows/user_management/user_onboarding.rs" "User onboarding workflow" "rust"
create_file "backend/services/workflow-service/src/workflows/user_management/user_offboarding.rs" "User offboarding workflow" "rust"

create_file "backend/services/workflow-service/src/workflows/file_processing/mod.rs" "File processing workflows" "rust"
create_file "backend/services/workflow-service/src/workflows/file_processing/upload_processing.rs" "File upload processing workflow" "rust"
create_file "backend/services/workflow-service/src/workflows/file_processing/virus_scanning.rs" "Virus scanning workflow" "rust"

create_file "backend/services/workflow-service/src/workflows/tenant_operations/mod.rs" "Tenant operation workflows" "rust"
create_file "backend/services/workflow-service/src/workflows/tenant_operations/tenant_provisioning.rs" "Tenant provisioning workflow" "rust"
create_file "backend/services/workflow-service/src/workflows/tenant_operations/user_invitation.rs" "User invitation workflow" "rust"

create_file "backend/services/workflow-service/src/activities/mod.rs" "Workflow activities module" "rust"
create_file "backend/services/workflow-service/src/activities/database/mod.rs" "Database activities" "rust"
create_file "backend/services/workflow-service/src/activities/external/mod.rs" "External service activities" "rust"
create_file "backend/services/workflow-service/src/activities/notification/mod.rs" "Notification activities" "rust"

create_file "backend/services/workflow-service/src/temporal/mod.rs" "Temporal client configuration" "rust"
create_file "backend/services/workflow-service/src/temporal/client.rs" "Temporal client setup" "rust"
create_file "backend/services/workflow-service/src/temporal/workers.rs" "Temporal worker configuration" "rust"

create_file "backend/services/workflow-service/Cargo.toml" "Workflow service dependencies" "toml"
create_file "backend/services/workflow-service/Dockerfile" "Workflow service container" "dockerfile"
create_file "backend/services/workflow-service/temporal-config.yml" "Temporal worker configuration" "yaml"

# Backend - File Service
create_file "backend/services/file-service/src/main.rs" "File service main entry point" "rust"
create_file "backend/services/file-service/src/handlers/mod.rs" "File handlers module" "rust"
create_file "backend/services/file-service/src/handlers/file.rs" "File CRUD handlers" "rust"
create_file "backend/services/file-service/src/handlers/upload.rs" "File upload handlers" "rust"
create_file "backend/services/file-service/src/handlers/download.rs" "File download handlers" "rust"

create_file "backend/services/file-service/src/models/mod.rs" "File models module" "rust"
create_file "backend/services/file-service/src/models/file.rs" "File metadata models" "rust"
create_file "backend/services/file-service/src/models/upload.rs" "Upload models" "rust"

create_file "backend/services/file-service/src/services/mod.rs" "File services module" "rust"
create_file "backend/services/file-service/src/services/file_service.rs" "File management service" "rust"
create_file "backend/services/file-service/src/services/upload_service.rs" "Upload service" "rust"
create_file "backend/services/file-service/src/services/storage_service.rs" "Storage abstraction service" "rust"

create_file "backend/services/file-service/src/storage/mod.rs" "Storage providers module" "rust"
create_file "backend/services/file-service/src/storage/provider.rs" "Storage provider trait" "rust"
create_file "backend/services/file-service/src/storage/local.rs" "Local filesystem provider" "rust"
create_file "backend/services/file-service/src/storage/s3.rs" "S3 storage provider" "rust"

create_file "backend/services/file-service/src/workflows/mod.rs" "File processing workflows" "rust"
create_file "backend/services/file-service/src/workflows/upload_processing.rs" "File upload workflow" "rust"
create_file "backend/services/file-service/src/workflows/virus_scanning.rs" "Security scanning workflow" "rust"

create_file "backend/services/file-service/Cargo.toml" "File service dependencies" "toml"
create_file "backend/services/file-service/Dockerfile" "File service container" "dockerfile"

# Backend - Tenant Service
create_file "backend/services/tenant-service/src/main.rs" "Tenant service main entry point" "rust"
create_file "backend/services/tenant-service/src/handlers/mod.rs" "Tenant handlers module" "rust"
create_file "backend/services/tenant-service/src/handlers/tenant.rs" "Tenant CRUD handlers" "rust"
create_file "backend/services/tenant-service/src/handlers/membership.rs" "Tenant membership handlers" "rust"

create_file "backend/services/tenant-service/src/models/mod.rs" "Tenant models module" "rust"
create_file "backend/services/tenant-service/src/models/tenant.rs" "Tenant models" "rust"
create_file "backend/services/tenant-service/src/models/membership.rs" "Membership models" "rust"

create_file "backend/services/tenant-service/src/services/mod.rs" "Tenant services module" "rust"
create_file "backend/services/tenant-service/src/services/tenant_service.rs" "Tenant management service" "rust"
create_file "backend/services/tenant-service/src/services/provisioning_service.rs" "Tenant provisioning service" "rust"

create_file "backend/services/tenant-service/src/workflows/mod.rs" "Tenant workflows module" "rust"
create_file "backend/services/tenant-service/src/workflows/tenant_provisioning.rs" "Tenant setup workflow" "rust"
create_file "backend/services/tenant-service/src/workflows/user_invitation.rs" "User invitation workflow" "rust"

create_file "backend/services/tenant-service/Cargo.toml" "Tenant service dependencies" "toml"
create_file "backend/services/tenant-service/Dockerfile" "Tenant service container" "dockerfile"

# Backend - API Gateway
create_file "backend/services/api-gateway/src/main.rs" "API Gateway main entry point" "rust"
create_file "backend/services/api-gateway/src/handlers/mod.rs" "Gateway handlers module" "rust"
create_file "backend/services/api-gateway/src/handlers/proxy.rs" "Proxy handlers" "rust"
create_file "backend/services/api-gateway/src/handlers/health.rs" "Gateway health handlers" "rust"

create_file "backend/services/api-gateway/src/middleware/mod.rs" "Gateway middleware module" "rust"
create_file "backend/services/api-gateway/src/middleware/auth.rs" "Gateway authentication" "rust"
create_file "backend/services/api-gateway/src/middleware/rate_limit.rs" "Gateway rate limiting" "rust"
create_file "backend/services/api-gateway/src/middleware/cors.rs" "CORS middleware" "rust"

create_file "backend/services/api-gateway/src/routing/mod.rs" "Service routing module" "rust"
create_file "backend/services/api-gateway/src/routing/discovery.rs" "Service discovery" "rust"
create_file "backend/services/api-gateway/src/routing/load_balancer.rs" "Load balancing" "rust"

create_file "backend/services/api-gateway/Cargo.toml" "API Gateway dependencies" "toml"
create_file "backend/services/api-gateway/Dockerfile" "API Gateway container" "dockerfile"

echo "📚 Creating shared backend libraries..."

# Backend - Shared Libraries
create_file "backend/shared/types/src/lib.rs" "Shared types library" "rust"
create_file "backend/shared/types/src/auth.rs" "Authentication types" "rust"
create_file "backend/shared/types/src/tenant.rs" "Tenant types" "rust"
create_file "backend/shared/types/src/file.rs" "File types" "rust"
create_file "backend/shared/types/src/workflow.rs" "Workflow types" "rust"
create_file "backend/shared/types/Cargo.toml" "Shared types dependencies" "toml"

create_file "backend/shared/temporal/src/lib.rs" "Temporal utilities library" "rust"
create_file "backend/shared/temporal/src/client.rs" "Temporal client utilities" "rust"
create_file "backend/shared/temporal/src/activities.rs" "Common activity traits" "rust"
create_file "backend/shared/temporal/src/workflows.rs" "Common workflow patterns" "rust"
create_file "backend/shared/temporal/Cargo.toml" "Temporal utilities dependencies" "toml"

create_file "backend/shared/database/src/lib.rs" "Database utilities library" "rust"
create_file "backend/shared/database/src/connection.rs" "Connection pool management" "rust"
create_file "backend/shared/database/src/migrations.rs" "Migration utilities" "rust"
create_file "backend/shared/database/src/tenant_aware.rs" "Multi-tenant query patterns" "rust"
create_file "backend/shared/database/Cargo.toml" "Database utilities dependencies" "toml"

create_file "backend/shared/auth/src/lib.rs" "Authentication utilities library" "rust"
create_file "backend/shared/auth/src/jwt.rs" "JWT token handling" "rust"
create_file "backend/shared/auth/src/middleware.rs" "Auth middleware" "rust"
create_file "backend/shared/auth/src/context.rs" "Security context" "rust"
create_file "backend/shared/auth/Cargo.toml" "Auth utilities dependencies" "toml"

echo "🗄️ Creating database structure..."

# Database
create_file "backend/database/migrations/001_initial_setup.sql" "Basic setup and extensions" "sql"
create_file "backend/database/migrations/002_tenants_and_users.sql" "Core tenant/user tables" "sql"
create_file "backend/database/migrations/003_auth_system.sql" "Authentication tables" "sql"
create_file "backend/database/migrations/004_workflow_system.sql" "Temporal workflow tables" "sql"
create_file "backend/database/migrations/005_file_management.sql" "File metadata tables" "sql"
create_file "backend/database/migrations/006_audit_logging.sql" "Audit and compliance" "sql"
create_file "backend/database/migrations/007_performance_indexes.sql" "Performance optimization" "sql"

create_file "backend/database/seeds/001_default_tenant.sql" "Default tenant setup" "sql"
create_file "backend/database/seeds/002_admin_user.sql" "Admin user creation" "sql"
create_file "backend/database/seeds/003_sample_workflows.sql" "Sample workflow templates" "sql"

create_file "backend/database/scripts/backup.sh" "Database backup script" "text"
create_file "backend/database/scripts/restore.sh" "Database restore script" "text"
create_file "backend/database/scripts/reset-dev.sh" "Development reset script" "text"

echo "🎨 Creating frontend structure..."

# Frontend - Shell Application
create_file "frontend/apps/shell/src/main.tsx" "Shell application entry point" "typescript"
create_file "frontend/apps/shell/src/App.tsx" "Main shell component" "typescript"
create_file "frontend/apps/shell/src/vite-env.d.ts" "Vite type definitions" "typescript"

create_file "frontend/apps/shell/src/components/Layout/ShellLayout.tsx" "Main shell layout" "typescript"
create_file "frontend/apps/shell/src/components/Layout/Navigation.tsx" "Global navigation" "typescript"
create_file "frontend/apps/shell/src/components/Layout/Header.tsx" "Application header" "typescript"
create_file "frontend/apps/shell/src/components/Layout/Sidebar.tsx" "Navigation sidebar" "typescript"

create_file "frontend/apps/shell/src/components/MicroFrontend/MicroFrontendLoader.tsx" "Dynamic micro-frontend loader" "typescript"
create_file "frontend/apps/shell/src/components/MicroFrontend/ErrorBoundary.tsx" "Error boundary component" "typescript"
create_file "frontend/apps/shell/src/components/MicroFrontend/LoadingFallback.tsx" "Loading fallback" "typescript"

create_file "frontend/apps/shell/src/hooks/useAuth.ts" "Authentication hook" "typescript"
create_file "frontend/apps/shell/src/hooks/useTenant.ts" "Tenant context hook" "typescript"
create_file "frontend/apps/shell/src/hooks/useFeatureFlags.ts" "Feature flags hook" "typescript"

create_file "frontend/apps/shell/src/services/api/client.ts" "API client configuration" "typescript"
create_file "frontend/apps/shell/src/services/auth.ts" "Authentication service" "typescript"
create_file "frontend/apps/shell/src/services/eventBus.ts" "Cross-app event bus" "typescript"

create_file "frontend/apps/shell/src/stores/authStore.ts" "Authentication state" "typescript"
create_file "frontend/apps/shell/src/stores/tenantStore.ts" "Tenant state" "typescript"
create_file "frontend/apps/shell/src/stores/themeStore.ts" "Theme state" "typescript"

create_file "frontend/apps/shell/package.json" "Shell app dependencies" "json"
create_file "frontend/apps/shell/vite.config.ts" "Module Federation configuration" "typescript"
create_file "frontend/apps/shell/tailwind.config.js" "Tailwind CSS configuration" "javascript"
create_file "frontend/apps/shell/tsconfig.json" "TypeScript configuration" "json"
create_file "frontend/apps/shell/Dockerfile" "Shell app container" "dockerfile"

# Frontend - Auth Micro-frontend
create_file "frontend/apps/auth/src/App.tsx" "Auth app component" "typescript"
create_file "frontend/apps/auth/src/components/LoginForm/LoginForm.tsx" "Login form component" "typescript"
create_file "frontend/apps/auth/src/components/RegisterForm/RegisterForm.tsx" "Registration form" "typescript"
create_file "frontend/apps/auth/src/components/PasswordReset/PasswordReset.tsx" "Password reset form" "typescript"

create_file "frontend/apps/auth/src/pages/LoginPage.tsx" "Login page" "typescript"
create_file "frontend/apps/auth/src/pages/RegisterPage.tsx" "Registration page" "typescript"
create_file "frontend/apps/auth/src/pages/ResetPage.tsx" "Password reset page" "typescript"

create_file "frontend/apps/auth/package.json" "Auth app dependencies" "json"
create_file "frontend/apps/auth/vite.config.ts" "Module Federation remote config" "typescript"
create_file "frontend/apps/auth/Dockerfile" "Auth app container" "dockerfile"

# Frontend - Workflow Micro-frontend
create_file "frontend/apps/workflow/src/App.tsx" "Workflow app component" "typescript"
create_file "frontend/apps/workflow/src/components/WorkflowList/WorkflowList.tsx" "Workflow list component" "typescript"
create_file "frontend/apps/workflow/src/components/ExecutionViewer/ExecutionViewer.tsx" "Execution viewer" "typescript"
create_file "frontend/apps/workflow/src/components/TemplateManager/TemplateManager.tsx" "Template manager" "typescript"

create_file "frontend/apps/workflow/src/pages/WorkflowsPage.tsx" "Workflows page" "typescript"
create_file "frontend/apps/workflow/src/pages/ExecutionsPage.tsx" "Executions page" "typescript"

create_file "frontend/apps/workflow/package.json" "Workflow app dependencies" "json"
create_file "frontend/apps/workflow/vite.config.ts" "Workflow app Module Federation" "typescript"
create_file "frontend/apps/workflow/Dockerfile" "Workflow app container" "dockerfile"

# Frontend - File Micro-frontend
create_file "frontend/apps/file/src/App.tsx" "File app component" "typescript"
create_file "frontend/apps/file/src/components/FileBrowser/FileBrowser.tsx" "File browser component" "typescript"
create_file "frontend/apps/file/src/components/FileUploader/FileUploader.tsx" "File uploader" "typescript"
create_file "frontend/apps/file/src/components/FilePreview/FilePreview.tsx" "File preview modal" "typescript"

create_file "frontend/apps/file/src/pages/FilesPage.tsx" "Files page" "typescript"
create_file "frontend/apps/file/src/pages/UploadsPage.tsx" "Uploads page" "typescript"

create_file "frontend/apps/file/package.json" "File app dependencies" "json"
create_file "frontend/apps/file/vite.config.ts" "File app Module Federation" "typescript"
create_file "frontend/apps/file/Dockerfile" "File app container" "dockerfile"

# Frontend - Tenant Micro-frontend
create_file "frontend/apps/tenant/src/App.tsx" "Tenant app component" "typescript"
create_file "frontend/apps/tenant/src/components/TenantSettings/TenantSettings.tsx" "Tenant settings" "typescript"
create_file "frontend/apps/tenant/src/components/UserManagement/UserManagement.tsx" "User management" "typescript"

create_file "frontend/apps/tenant/src/pages/SettingsPage.tsx" "Settings page" "typescript"
create_file "frontend/apps/tenant/src/pages/UsersPage.tsx" "Users page" "typescript"

create_file "frontend/apps/tenant/package.json" "Tenant app dependencies" "json"
create_file "frontend/apps/tenant/vite.config.ts" "Tenant app Module Federation" "typescript"
create_file "frontend/apps/tenant/Dockerfile" "Tenant app container" "dockerfile"

echo "🧩 Creating shared frontend libraries..."

# Frontend - Shared UI Components
create_file "frontend/shared/ui-components/src/index.ts" "UI components library exports" "typescript"
create_file "frontend/shared/ui-components/src/components/Button/Button.tsx" "Button component" "typescript"
create_file "frontend/shared/ui-components/src/components/Input/Input.tsx" "Input component" "typescript"
create_file "frontend/shared/ui-components/src/components/Modal/Modal.tsx" "Modal component" "typescript"
create_file "frontend/shared/ui-components/src/components/Card/Card.tsx" "Card component" "typescript"
create_file "frontend/shared/ui-components/src/components/Table/Table.tsx" "Table component" "typescript"

create_file "frontend/shared/ui-components/src/tokens/colors.ts" "Color design tokens" "typescript"
create_file "frontend/shared/ui-components/src/tokens/spacing.ts" "Spacing tokens" "typescript"
create_file "frontend/shared/ui-components/src/tokens/typography.ts" "Typography tokens" "typescript"

create_file "frontend/shared/ui-components/src/utils/cn.ts" "Class name utility" "typescript"
create_file "frontend/shared/ui-components/src/utils/theme.ts" "Theme utilities" "typescript"

create_file "frontend/shared/ui-components/package.json" "UI components dependencies" "json"
create_file "frontend/shared/ui-components/tailwind.config.js" "Tailwind config" "javascript"
create_file "frontend/shared/ui-components/tsconfig.json" "TypeScript config" "json"

# Frontend - API Client
create_file "frontend/shared/api-client/src/index.ts" "API client exports" "typescript"
create_file "frontend/shared/api-client/src/clients/auth.ts" "Authentication API client" "typescript"
create_file "frontend/shared/api-client/src/clients/workflow.ts" "Workflow API client" "typescript"
create_file "frontend/shared/api-client/src/clients/file.ts" "File API client" "typescript"
create_file "frontend/shared/api-client/src/clients/tenant.ts" "Tenant API client" "typescript"

create_file "frontend/shared/api-client/src/types/auth.ts" "Auth API types" "typescript"
create_file "frontend/shared/api-client/src/types/workflow.ts" "Workflow API types" "typescript"
create_file "frontend/shared/api-client/src/types/file.ts" "File API types" "typescript"
create_file "frontend/shared/api-client/src/types/common.ts" "Common API types" "typescript"

create_file "frontend/shared/api-client/src/utils/http.ts" "HTTP client utilities" "typescript"
create_file "frontend/shared/api-client/src/utils/auth.ts" "Auth interceptors" "typescript"
create_file "frontend/shared/api-client/src/utils/errors.ts" "Error handling" "typescript"

create_file "frontend/shared/api-client/package.json" "API client dependencies" "json"
create_file "frontend/shared/api-client/tsconfig.json" "TypeScript config" "json"

echo "🏗️ Creating infrastructure structure..."

# Infrastructure - Local Development
create_file "infrastructure/local/docker-compose.yml" "Local development stack" "yaml"
create_file "infrastructure/local/docker-compose.override.yml" "Local overrides" "yaml"
create_file "infrastructure/local/.env.example" "Environment template" "text"

create_file "infrastructure/local/postgres/init/01-init-database.sql" "Database initialization" "sql"
create_file "infrastructure/local/postgres/init/02-init-temporal.sql" "Temporal database setup" "sql"
create_file "infrastructure/local/postgres/postgresql.conf" "PostgreSQL configuration" "text"

create_file "infrastructure/local/temporal/temporal-server.yml" "Temporal server config" "yaml"
create_file "infrastructure/local/temporal/temporal-ui.yml" "Temporal UI config" "yaml"
create_file "infrastructure/local/temporal/namespace-config.yml" "Development namespace" "yaml"

create_file "infrastructure/local/redis/redis.conf" "Redis configuration" "text"

create_file "infrastructure/local/minio/config.json" "MinIO configuration" "json"

create_file "infrastructure/local/nginx/nginx.conf" "Nginx configuration" "text"
create_file "infrastructure/local/nginx/upstreams.conf" "Service routing" "text"

create_file "infrastructure/local/monitoring/prometheus/prometheus.yml" "Prometheus config" "yaml"
create_file "infrastructure/local/monitoring/grafana/datasources/prometheus.yml" "Prometheus datasource" "yaml"
create_file "infrastructure/local/monitoring/grafana/dashboards/temporal-dashboard.json" "Temporal dashboard" "json"
create_file "infrastructure/local/monitoring/jaeger/jaeger-config.yml" "Jaeger configuration" "yaml"

create_file "infrastructure/local/scripts/start.sh" "Start local environment" "text"
create_file "infrastructure/local/scripts/stop.sh" "Stop local environment" "text"
create_file "infrastructure/local/scripts/reset.sh" "Reset environment" "text"
create_file "infrastructure/local/scripts/health-check.sh" "Health check script" "text"

echo "🧪 Creating test structure..."

# Tests
create_file "tests/integration/auth-workflows/user_onboarding_test.rs" "User onboarding test" "rust"
create_file "tests/integration/auth-workflows/password_reset_test.rs" "Password reset test" "rust"

create_file "tests/integration/file-workflows/upload_processing_test.rs" "Upload processing test" "rust"
create_file "tests/integration/file-workflows/virus_scanning_test.rs" "Virus scanning test" "rust"

create_file "tests/integration/api/auth_api_test.rs" "Auth API integration test" "rust"
create_file "tests/integration/api/workflow_api_test.rs" "Workflow API test" "rust"
create_file "tests/integration/api/file_api_test.rs" "File API test" "rust"

create_file "tests/e2e/cypress/integration/auth-flow.spec.ts" "Auth flow E2E test" "typescript"
create_file "tests/e2e/cypress/integration/file-upload.spec.ts" "File upload E2E test" "typescript"
create_file "tests/e2e/cypress/integration/workflow-execution.spec.ts" "Workflow execution E2E test" "typescript"

echo "📝 Creating scripts structure..."

# Scripts
create_file "scripts/dev/setup/install-deps.sh" "Install dependencies script" "text"
create_file "scripts/dev/setup/setup-docker.sh" "Docker Desktop setup" "text"
create_file "scripts/dev/setup/init-database.sh" "Database initialization" "text"

create_file "scripts/dev/start/start-all.sh" "Start all services" "text"
create_file "scripts/dev/start/start-backend.sh" "Start backend services" "text"
create_file "scripts/dev/start/start-frontend.sh" "Start frontend apps" "text"

create_file "scripts/dev/database/migrate.sh" "Run migrations" "text"
create_file "scripts/dev/database/seed.sh" "Seed development data" "text"
create_file "scripts/dev/database/reset.sh" "Reset database" "text"

create_file "scripts/dev/testing/test-all.sh" "Run all tests" "text"
create_file "scripts/dev/testing/test-unit.sh" "Run unit tests" "text"
create_file "scripts/dev/testing/test-integration.sh" "Run integration tests" "text"

create_file "scripts/dev/utils/health-check.sh" "Health check utilities" "text"
create_file "scripts/dev/utils/logs.sh" "Log aggregation" "text"
create_file "scripts/dev/utils/clean.sh" "Clean build artifacts" "text"

create_file "scripts/build/build-all.sh" "Build all components" "text"
create_file "scripts/build/build-backend.sh" "Build backend services" "text"
create_file "scripts/build/build-frontend.sh" "Build frontend apps" "text"
create_file "scripts/build/build-docker.sh" "Build Docker images" "text"

echo "⚙️ Creating root configuration files..."

# Root Configuration Files
create_file "Makefile" "Development automation" "makefile"
create_file "docker-compose.yml" "Root Docker Compose" "yaml"
create_file ".env.example" "Root environment template" "text"
create_file ".gitignore" "Git ignore patterns" "text"
create_file "README.md" "Project README" "text"

echo "✅ MVP Foundation structure generation complete!"
echo ""
echo "📊 Summary:"
echo "- Backend services: Auth, Workflow, File, Tenant, API Gateway"
echo "- Frontend apps: Shell, Auth, Workflow, File, Tenant"
echo "- Shared libraries: Types, Temporal, Database, Auth (backend), UI Components, API Client (frontend)"
echo "- Infrastructure: Local Docker setup, monitoring, scripts"
echo "- Database: Migrations, seeds, scripts"
echo "- Tests: Integration, E2E, performance"
echo "- Scripts: Development, build, deploy automation"
echo ""
echo "🚀 Next steps:"
echo "1. Review generated structure with: find . -name '*.rs' -o -name '*.ts' -o -name '*.tsx' | head -20"
echo "2. Initialize Rust workspace: cargo init --lib"
echo "3. Install frontend dependencies: npm install"
echo "4. Setup local environment: make init"
echo "5. Start development: make dev"
echo ""
echo "📚 For implementation details, see docs/development/mvp-foundation-guide.md"
