# Contributing to ADX CORE

Welcome to ADX CORE! This document provides guidelines for contributing to our multi-tenant SaaS platform built with Rust backend microservices and React micro-frontends.

## Table of Contents

1. [Getting Started](#getting-started)
2. [Development Workflow](#development-workflow)
3. [Commit Message Format](#commit-message-format)
4. [Code Standards](#code-standards)
5. [Testing Requirements](#testing-requirements)
6. [Pull Request Process](#pull-request-process)
7. [Architecture Guidelines](#architecture-guidelines)
8. [Security Guidelines](#security-guidelines)

## Getting Started

### Prerequisites

- **Node.js**: >=18.0.0
- **npm**: >=9.0.0
- **Rust**: 1.88+ with cargo
- **Docker**: Latest stable version
- **Git**: Latest stable version

### Initial Setup

1. **Fork and Clone**
   ```bash
   git clone https://github.com/your-username/adx-core-ai.git
   cd adx-core-ai
   ```

2. **Install Dependencies**
   ```bash
   npm run install:all
   ```

3. **Start Development Environment**
   ```bash
   # Start infrastructure (PostgreSQL, Redis, Temporal)
   cd adx-core
   docker compose -f infrastructure/docker/docker-compose.dev.yml up -d
   
   # Start all services
   ./scripts/dev-start.sh
   ```

4. **Verify Setup**
   ```bash
   ./status.sh
   ```

## Development Workflow

### Branch Naming Convention

Use descriptive branch names that reflect the type of work:

- `feat/auth-jwt-refresh` - New features
- `fix/login-validation-error` - Bug fixes
- `docs/api-documentation` - Documentation updates
- `refactor/database-abstraction` - Code refactoring
- `test/integration-workflows` - Test additions
- `chore/dependency-updates` - Maintenance tasks

### Conventional Commits

We follow the [Conventional Commits](https://www.conventionalcommits.org/) specification for commit messages.

## Commit Message Format

```
<type>[optional scope]: <description>

[optional body]

[optional footer(s)]
```

### Types

- **feat**: A new feature
- **fix**: A bug fix
- **docs**: Documentation only changes
- **style**: Changes that do not affect the meaning of the code (white-space, formatting, missing semi-colons, etc)
- **refactor**: A code change that neither fixes a bug nor adds a feature
- **perf**: A code change that improves performance
- **test**: Adding missing tests or correcting existing tests
- **chore**: Changes to the build process or auxiliary tools and libraries such as documentation generation

### Scopes

Use the following scopes to indicate which part of the system is affected:

#### Backend Services
- `auth`: Authentication service
- `user`: User management service
- `tenant`: Tenant management service
- `file`: File management service
- `workflow`: Workflow service
- `gateway`: API Gateway
- `shared`: Shared libraries

#### Frontend Components
- `shell`: Shell application
- `auth-ui`: Auth micro-frontend
- `tenant-ui`: Tenant micro-frontend
- `file-ui`: File micro-frontend
- `user-ui`: User micro-frontend
- `workflow-ui`: Workflow micro-frontend
- `dashboard-ui`: Dashboard micro-frontend

#### BFF Services
- `auth-bff`: Auth BFF service
- `tenant-bff`: Tenant BFF service
- `file-bff`: File BFF service
- `user-bff`: User BFF service
- `workflow-bff`: Workflow BFF service

#### Infrastructure & Tools
- `docker`: Docker configuration
- `ci`: Continuous Integration
- `deps`: Dependencies
- `config`: Configuration files
- `scripts`: Build/development scripts

### Examples

```bash
# Feature additions
feat(auth): implement JWT refresh token mechanism
feat(workflow-ui): add real-time workflow status updates
feat(tenant): add multi-database tenant isolation

# Bug fixes
fix(auth): resolve login validation error for special characters
fix(file-ui): handle upload progress correctly for large files
fix(gateway): prevent request timeout on slow upstream services

# Documentation
docs(api): add OpenAPI specification for auth endpoints
docs(setup): update development environment setup guide

# Refactoring
refactor(shared): extract common database traits
refactor(auth-ui): modernize component architecture with hooks

# Performance improvements
perf(file): optimize S3 upload chunking algorithm
perf(workflow): reduce database queries in status polling

# Tests
test(auth): add integration tests for JWT token validation
test(tenant-ui): add unit tests for tenant creation form

# Chores
chore(deps): update Rust dependencies to latest stable
chore(ci): optimize build pipeline caching
```

### Breaking Changes

If your commit introduces breaking changes, add `!` after the type/scope and include `BREAKING CHANGE:` in the footer:

```
feat(auth)!: change JWT token structure

BREAKING CHANGE: JWT tokens now include tenant_id claim which requires
frontend applications to update token validation logic.
```

## Code Standards

### Rust Backend

1. **Formatting**: Use `cargo fmt` before committing
2. **Linting**: Ensure `cargo clippy` passes without warnings
3. **Error Handling**: Use `Result<T, E>` consistently, avoid `unwrap()` in production code
4. **Async**: Use `async/await` for I/O operations
5. **Logging**: Use structured logging with `tracing` crate
6. **Documentation**: Document public APIs with doc comments

```rust
/// Authenticates a user with email and password.
/// 
/// # Arguments
/// * `email` - User's email address
/// * `password` - User's plain text password
/// 
/// # Returns
/// * `Ok(AuthResponse)` - Successful authentication with JWT token
/// * `Err(AuthError)` - Authentication failure
pub async fn authenticate_user(
    email: &str, 
    password: &str
) -> Result<AuthResponse, AuthError> {
    // Implementation
}
```

### TypeScript Frontend

1. **Formatting**: Use Prettier configuration
2. **Linting**: Ensure ESLint passes without errors
3. **Types**: Use TypeScript strictly, avoid `any` type
4. **Components**: Use functional components with hooks
5. **State Management**: Use Zustand for global state, React Query for server state
6. **Testing**: Write unit tests for utilities, integration tests for components

```typescript
interface AuthState {
  user: User | null;
  token: string | null;
  isAuthenticated: boolean;
  login: (credentials: LoginCredentials) => Promise<void>;
  logout: () => void;
}

export const useAuthStore = create<AuthState>((set, get) => ({
  user: null,
  token: null,
  isAuthenticated: false,
  login: async (credentials) => {
    // Implementation
  },
  logout: () => {
    // Implementation
  },
}));
```

### File Organization

#### Backend Structure
```
adx-core/
├── services/
│   ├── auth-service/
│   │   ├── src/
│   │   │   ├── handlers/
│   │   │   ├── models/
│   │   │   ├── repositories/
│   │   │   └── main.rs
│   │   └── Cargo.toml
│   └── ...
├── shared/
│   ├── src/
│   │   ├── database/
│   │   ├── auth/
│   │   └── types/
│   └── Cargo.toml
└── Cargo.toml
```

#### Frontend Structure
```
micro-frontends/
├── shell/
│   ├── src/
│   │   ├── components/
│   │   ├── pages/
│   │   ├── stores/
│   │   └── main.tsx
│   └── package.json
├── auth-micro-app/
│   ├── src/
│   │   ├── components/
│   │   ├── hooks/
│   │   ├── services/
│   │   └── index.tsx
│   └── package.json
└── ...
```

## Testing Requirements

### Backend Tests

1. **Unit Tests**: Test individual functions and modules
   ```bash
   cargo test --lib
   ```

2. **Integration Tests**: Test service interactions
   ```bash
   cargo test --test integration
   ```

3. **Coverage**: Maintain >80% test coverage for critical paths

### Frontend Tests

1. **Unit Tests**: Test components and utilities
   ```bash
   npm run test:unit
   ```

2. **Integration Tests**: Test micro-frontend integration
   ```bash
   npm run test:integration
   ```

3. **E2E Tests**: Test complete user workflows
   ```bash
   npm run test:e2e
   ```

### Test Requirements for PRs

- All new features must include tests
- Bug fixes must include regression tests
- Tests must pass in CI/CD pipeline
- Critical paths require both unit and integration tests

## Pull Request Process

### Before Creating a PR

1. **Sync with main branch**
   ```bash
   git checkout main
   git pull origin main
   git checkout your-feature-branch
   git rebase main
   ```

2. **Run quality checks**
   ```bash
   # Backend
   cargo fmt
   cargo clippy
   cargo test

   # Frontend
   npm run lint
   npm run test
   npm run build
   ```

3. **Update documentation** if necessary

### PR Template

Use this template for pull request descriptions:

```markdown
## Description
Brief description of changes made.

## Type of Change
- [ ] Bug fix (non-breaking change which fixes an issue)
- [ ] New feature (non-breaking change which adds functionality)
- [ ] Breaking change (fix or feature that would cause existing functionality to not work as expected)
- [ ] Documentation update

## Testing
- [ ] Unit tests pass
- [ ] Integration tests pass
- [ ] E2E tests pass (if applicable)
- [ ] Manual testing completed

## Checklist
- [ ] Code follows style guidelines
- [ ] Self-review completed
- [ ] Comments added for complex logic
- [ ] Documentation updated
- [ ] No new warnings introduced
```

### Review Process

1. **Automated Checks**: All CI checks must pass
2. **Code Review**: At least one approval required
3. **Security Review**: Required for authentication/authorization changes
4. **Architecture Review**: Required for significant structural changes

## Architecture Guidelines

### Backend Microservices

1. **Service Boundaries**: Align with business domains
2. **Communication**: Use async messaging for inter-service communication
3. **Data Ownership**: Each service owns its data
4. **Error Handling**: Implement circuit breakers and retries
5. **Observability**: Add tracing, metrics, and structured logging

### Frontend Micro-Frontends

1. **Independence**: Each micro-frontend should be deployable independently
2. **Shared Dependencies**: Minimize shared runtime dependencies
3. **Communication**: Use event bus for cross-micro-frontend communication
4. **Routing**: Use shell application for navigation coordination
5. **State Management**: Keep state local to micro-frontend when possible

### Database Design

1. **Multi-tenancy**: Use tenant_id for data isolation
2. **Migrations**: Use versioned migrations with rollback capability
3. **Indexing**: Add appropriate indexes for query performance
4. **Constraints**: Use database constraints for data integrity

## Security Guidelines

### Authentication & Authorization

1. **JWT Tokens**: Include tenant_id in token claims
2. **Password Hashing**: Use bcrypt with appropriate salt rounds
3. **Token Expiry**: Implement reasonable token expiration times
4. **CORS**: Configure CORS policies appropriately

### Data Protection

1. **Input Validation**: Validate all user inputs
2. **SQL Injection**: Use parameterized queries
3. **XSS Prevention**: Sanitize user-generated content
4. **Secrets Management**: Never commit secrets to repository

### API Security

1. **Rate Limiting**: Implement rate limiting on public endpoints
2. **Request Validation**: Validate request schemas
3. **Error Messages**: Don't leak sensitive information in error messages
4. **Audit Logging**: Log security-relevant events

## Questions and Support

- **Documentation**: Check existing docs in `.kiro/` directory
- **Issues**: Create GitHub issues for bugs or feature requests
- **Discussions**: Use GitHub Discussions for questions and ideas
- **Team Chat**: Contact maintainers directly for urgent issues

## License

By contributing to ADX CORE, you agree that your contributions will be licensed under the same license as the project.

---

Thank you for contributing to ADX CORE! 🚀