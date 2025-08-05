# ADX CORE Event-Driven Hooks System

This directory contains event-driven hooks that automatically trigger when specific events occur in the ADX CORE project. These hooks help maintain code quality, automate repetitive tasks, and ensure consistent development practices.

## Overview

The hooks system is designed to:
- **Automate Testing**: Generate test stubs when new files are created
- **Ensure Quality**: Run validations and checks automatically
- **Maintain Consistency**: Enforce coding standards and patterns
- **Streamline Deployment**: Trigger CI/CD pipelines on main branch pushes
- **Handle Migrations**: Automatically validate and apply database migrations

## Available Hooks

### 1. Pre-Git Hooks

#### `pre-commit.kiro.hook`

**Triggers**: Before each git commit
**Purpose**: Enforces code quality, security, and project standards

**Features**:
- Validates conventional commit message format
- Checks for sensitive data (passwords, API keys, tokens)
- Runs Rust code formatting and linting (cargo fmt, clippy)
- Validates TypeScript/JavaScript code (ESLint, TypeScript compilation)
- Runs relevant tests for changed files
- Validates database migrations for safety and tenant isolation
- Checks documentation for broken links and TODOs
- Monitors file sizes and warns about large files
- Updates project tracking information

**Configuration Options**:
```bash
ALLOW_SKIP=false          # Allow bypassing hooks
SKIP_TESTS=false          # Skip test execution
VERBOSE=false             # Enable detailed output
```

#### `pre-push.kiro.hook`

**Triggers**: Before each git push to remote
**Purpose**: Performs final validation before code reaches remote repository

**Features**:
- Checks push permissions and prevents unauthorized force pushes
- Validates commit history for conventional commit compliance
- Runs comprehensive test suite for main/develop branches
- Validates build artifacts and checks sizes
- Ensures deployment readiness for production branches
- Checks branch naming conventions and policies
- Sends pre-push notifications to team channels

**Configuration Options**:
```bash
ALLOW_FORCE_PUSH=false           # Allow force pushes
SKIP_INTEGRATION_TESTS=false     # Skip heavy integration tests
VERBOSE=false                    # Enable detailed output
```

#### `prepare-commit-msg.kiro.hook`

**Triggers**: After commit message is prepared but before editor opens
**Purpose**: Assists with conventional commit formatting and provides context

**Features**:
- Auto-detects commit type and scope based on changed files
- Generates conventional commit message templates
- Provides comprehensive commit guidelines and examples
- Shows summary of changed files by type
- Displays commit statistics (insertions/deletions)
- Adds recent commit context for reference
- Shows branch information and upstream status
- Detects potential issues (large files, TODOs, console.logs)

**Configuration Options**:
```bash
ENABLE_AUTO_SCOPE=true     # Auto-detect scope from files
ENABLE_TEMPLATES=true      # Generate commit templates
VERBOSE=false              # Enable detailed output
```

### 2. File Creation Hooks

#### `on_rust_file_created.kiro.hook`

**Triggers**: When a new `.rs` file is created in the project
**Purpose**: Automatically generates appropriate test stubs for Rust files

**Features**:
- Detects file type (handler, repository, model, service)
- Generates context-appropriate test templates
- Creates integration tests for service files
- Adds test dependencies to Cargo.toml
- Includes tenant isolation test patterns

**Example Usage**:
```bash
# When you create: adx-core/services/auth-service/src/handlers/login.rs
# Hook automatically creates: adx-core/services/auth-service/src/handlers/login.rs (with tests appended)
# And potentially: adx-core/services/auth-service/tests/integration_test.rs
```

#### `on_frontend_file_created.kiro.hook`

**Triggers**: When a new `.ts`, `.tsx`, `.js`, or `.jsx` file is created in frontend directories
**Purpose**: Automatically generates test stubs for frontend components and utilities

**Features**:
- Detects file type (React component, hook, utility, API service, store, BFF)
- Generates appropriate test frameworks (Vitest, React Testing Library)
- Includes accessibility and tenant isolation tests
- Creates test setup files and directory structure
- Supports both micro-frontend and BFF service patterns

**Example Usage**:
```bash
# When you create: micro-frontends/auth-micro-app/src/components/LoginForm.tsx
# Hook automatically creates: micro-frontends/auth-micro-app/src/components/LoginForm.test.tsx
```

### 3. Deployment Hooks

#### `on_push_to_main.kiro.hook`

**Triggers**: When code is pushed to the main branch
**Purpose**: Executes the complete CI/CD deployment pipeline

**Features**:
- Validates deployment environment
- Runs comprehensive test suite (unit, integration, E2E)
- Builds and pushes Docker images to registry
- Deploys to Kubernetes cluster
- Runs smoke tests to verify deployment
- Updates monitoring and documentation
- Sends Slack notifications
- Performs cleanup of old deployments

**Pipeline Steps**:
1. Environment validation
2. Test execution (Rust + Frontend)
3. Docker image building
4. Kubernetes deployment
5. Smoke testing
6. Documentation updates
7. Cleanup

### 4. Database Hooks

#### `on_migration_created.kiro.hook`

**Triggers**: When a new SQL migration file is created
**Purpose**: Automatically handles database schema changes with validation and safety checks

**Features**:
- Validates migration file syntax and safety
- Creates database backups before applying
- Runs migrations on test database first
- Validates migration results and performance impact
- Generates rollback scripts automatically
- Ensures tenant isolation compliance
- Updates migration documentation
- Tracks migration history

**Safety Checks**:
- Prevents dangerous operations (DROP DATABASE/SCHEMA)
- Validates tenant isolation patterns
- Checks for proper indexing
- Analyzes performance impact
- Generates rollback templates

### Installation and Setup

Use the provided installer script to set up git hooks:

```bash
# Install all git hooks
./.kiro/hooks/install-git-hooks.sh

# Install with force overwrite
./.kiro/hooks/install-git-hooks.sh --force

# Install with verbose output
./.kiro/hooks/install-git-hooks.sh --verbose

# Test installed hooks
./.kiro/hooks/install-git-hooks.sh --test

# Uninstall hooks
./.kiro/hooks/install-git-hooks.sh --uninstall
```

The installer will:
- Backup existing git hooks
- Install wrapper scripts in `.git/hooks/`
- Configure git settings and aliases
- Create a commit message template
- Set up hook configuration file

## Hook Configuration

### Environment Variables

Each hook supports configuration through environment variables:

```bash
# Database configuration
DATABASE_URL="postgresql://user:pass@localhost:5432/db"
TEST_DATABASE_URL="postgresql://user:pass@localhost:5432/test_db"

# Deployment configuration
DEPLOYMENT_ENV="production"
DOCKER_REGISTRY="ghcr.io"
KUBERNETES_NAMESPACE="adx-core-prod"
GITHUB_REPOSITORY="your-org/adx-core-ai"

# Notification configuration
SLACK_WEBHOOK_URL="https://hooks.slack.com/services/..."

# Backup configuration
BACKUP_DIR="/path/to/backups"
```

### File Naming Conventions

Hooks follow the naming pattern: `on_<event>_<trigger>.kiro.hook`

Examples:
- `pre-commit.kiro.hook` - Pre-commit validation
- `pre-push.kiro.hook` - Pre-push validation  
- `prepare-commit-msg.kiro.hook` - Commit message assistance
- `on_rust_file_created.kiro.hook` - Rust file creation
- `on_frontend_file_created.kiro.hook` - Frontend file creation
- `on_push_to_main.kiro.hook` - Main branch deployment
- `on_migration_created.kiro.hook` - Database migration handling

## How Hooks Work

### Event Detection

Hooks are triggered by:
1. **File System Events**: New file creation, modification
2. **Git Events**: Push to branches, commit creation
3. **Database Events**: Migration file detection
4. **Manual Triggers**: Direct script execution

### Execution Flow

1. **Event Occurs**: File created, git push, etc.
2. **Hook Detection**: System identifies relevant hooks
3. **Validation**: Hook validates preconditions
4. **Processing**: Hook executes its specific logic
5. **Notification**: Results communicated (Slack, logs)
6. **Cleanup**: Temporary resources cleaned up

### Error Handling

All hooks include comprehensive error handling:
- **Validation Errors**: Stop execution with clear messages
- **Runtime Errors**: Graceful degradation with notifications
- **Rollback Support**: Ability to undo changes when possible
- **Logging**: Detailed logs for debugging

## Testing Hooks

### Manual Testing

You can test hooks manually:

```bash
# Test pre-commit hook
echo "test content" | ./.kiro/hooks/pre-commit.kiro.hook

# Test pre-push hook
echo "refs/heads/main abc123 refs/heads/main def456" | ./.kiro/hooks/pre-push.kiro.hook origin https://github.com/user/repo.git

# Test prepare-commit-msg hook
echo "initial message" > /tmp/test_commit_msg
./.kiro/hooks/prepare-commit-msg.kiro.hook /tmp/test_commit_msg

# Test file creation hooks
./.kiro/hooks/on_rust_file_created.kiro.hook "adx-core/services/test-service/src/test.rs"
./.kiro/hooks/on_frontend_file_created.kiro.hook "micro-frontends/test-app/src/TestComponent.tsx"

# Test deployment and migration hooks
./.kiro/hooks/on_push_to_main.kiro.hook "abc123" "test commit" "main"
./.kiro/hooks/on_migration_created.kiro.hook "adx-core/migrations/20240101_000000_test.sql"
```

### Hook Development

When developing new hooks:

1. **Follow Naming Convention**: `on_<event>_<action>.kiro.hook`
2. **Include Metadata**: Hook name, version, description
3. **Add Error Handling**: Comprehensive error management
4. **Implement Logging**: Clear, structured logging
5. **Support Dry Run**: Allow testing without side effects
6. **Document Parameters**: Clear parameter documentation

### Hook Template

```bash
#!/bin/bash
# .kiro/hooks/on_<event>_<action>.kiro.hook
# Event-driven hook that <description>

set -euo pipefail

# Hook metadata
HOOK_NAME="on_<event>_<action>"
HOOK_VERSION="1.0.0"
HOOK_DESCRIPTION="<Description of what this hook does>"

# Configuration
PARAM1="${1:-default_value}"
PROJECT_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"

# Logging functions
log_info() {
    echo -e "\033[0;34mℹ️  [${HOOK_NAME}] $1\033[0m"
}

log_success() {
    echo -e "\033[0;32m✅ [${HOOK_NAME}] $1\033[0m"
}

log_error() {
    echo -e "\033[0;31m❌ [${HOOK_NAME}] $1\033[0m"
}

# Main logic
main() {
    log_info "Starting hook execution..."
    
    # Hook implementation here
    
    log_success "Hook completed successfully"
}

# Error handling
trap 'log_error "Hook failed at line $LINENO"' ERR

# Execute
main "$@"
```

## Integration with Development Workflow

### IDE Integration

Many IDEs can be configured to trigger hooks automatically:
- **VS Code**: Use file watchers and tasks
- **IntelliJ/CLion**: Configure file templates and external tools
- **Vim/Neovim**: Use autocmd for file events

### Git Integration

The hooks are automatically integrated with git through the installer:

```bash
# Git hooks are installed as wrappers in .git/hooks/
ls .git/hooks/
# pre-commit -> calls .kiro/hooks/pre-commit.kiro.hook
# pre-push -> calls .kiro/hooks/pre-push.kiro.hook  
# prepare-commit-msg -> calls .kiro/hooks/prepare-commit-msg.kiro.hook

# You can also set up additional git hooks manually:
# .git/hooks/post-receive
#!/bin/bash
# Trigger deployment hooks after push
./.kiro/hooks/on_push_to_main.kiro.hook
```

### Git Configuration

The installer also configures useful git settings and aliases:

```bash
# View configured aliases
git config --list | grep alias

# Useful aliases installed:
git ll        # Nice commit graph
git cm "msg"  # Quick commit with message
git cam "msg" # Quick commit all with message
git st        # Status
git co        # Checkout
git br        # Branch
```

### CI/CD Integration

Hooks complement CI/CD pipelines:
- **GitHub Actions**: Call hooks from workflow steps
- **Jenkins**: Execute hooks in pipeline stages
- **GitLab CI**: Include hooks in job scripts

## Monitoring and Observability

### Logging

All hooks generate structured logs:
- **Info**: General operation progress
- **Success**: Successful completion
- **Warning**: Non-fatal issues
- **Error**: Fatal errors requiring attention

### Notifications

Hooks support multiple notification channels:
- **Slack**: Real-time team notifications
- **Email**: Critical error notifications
- **GitHub**: PR comments and status updates

### Metrics

Key metrics tracked:
- Hook execution frequency
- Success/failure rates
- Execution duration
- Error categories

## Security Considerations

### Access Control

- Hooks run with repository permissions
- Sensitive operations require environment validation
- Database operations use dedicated service accounts

### Secret Management

- No secrets in hook files
- Environment variables for sensitive data
- Secure communication channels (HTTPS, TLS)

### Audit Trail

- All hook executions logged
- Database changes tracked
- Deployment history maintained

## Troubleshooting

### Common Issues

1. **Permission Errors**
   ```bash
   chmod +x .kiro/hooks/*.hook .kiro/hooks/*.sh
   ```

2. **Missing Dependencies**
   ```bash
   # Check required tools
   command -v git bash curl docker kubectl helm sqlx cargo npm
   ```

3. **Environment Variables**
   ```bash
   # Verify configuration
   echo $DATABASE_URL $SLACK_WEBHOOK_URL
   
   # Check hook configuration
   cat .kiro/hooks/config.env
   ```

4. **Git Hook Issues**
   ```bash
   # Check if hooks are installed
   ls -la .git/hooks/
   
   # Test hooks individually
   ./.kiro/hooks/install-git-hooks.sh --test
   
   # Reinstall if needed
   ./.kiro/hooks/install-git-hooks.sh --force
   ```

5. **Bypassing Hooks (Not Recommended)**
   ```bash
   # Skip pre-commit and pre-push hooks
   git commit --no-verify
   git push --no-verify
   
   # Or set environment variables
   ALLOW_SKIP=true git commit
   SKIP_TESTS=true git commit
   ```

### Debug Mode

Enable debug output:
```bash
export HOOK_DEBUG=1
./.kiro/hooks/on_rust_file_created.kiro.hook "test.rs"
```

### Log Analysis

Check hook logs:
```bash
# View recent hook executions
tail -f /var/log/kiro-hooks.log

# Search for specific hook
grep "on_push_to_main" /var/log/kiro-hooks.log
```

## Contributing

To contribute new hooks or improve existing ones:

1. Follow the hook development guidelines
2. Include comprehensive tests
3. Update this documentation
4. Submit a pull request with clear description

## Support

For issues with hooks:
- Check this documentation
- Review hook logs
- Create GitHub issue with reproduction steps
- Contact the development team

---

The event-driven hooks system is designed to enhance developer productivity while maintaining code quality and operational excellence. Each hook is carefully designed to be reliable, fast, and informative.