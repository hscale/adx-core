# ADX CORE - Contributing Guidelines

## Welcome Contributors

Thank you for your interest in contributing to ADX CORE! This document provides guidelines for contributing to our enterprise workflow orchestration platform. Whether you're fixing bugs, adding features, or improving documentation, we appreciate your help in making ADX CORE better.

## Table of Contents

- [Code of Conduct](#code-of-conduct)
- [Getting Started](#getting-started)
- [Development Environment](#development-environment)
- [Contribution Workflow](#contribution-workflow)
- [Coding Standards](#coding-standards)
- [Testing Requirements](#testing-requirements)
- [Documentation Guidelines](#documentation-guidelines)
- [Pull Request Process](#pull-request-process)
- [Issue Guidelines](#issue-guidelines)
- [Security Contributions](#security-contributions)

## Code of Conduct

ADX CORE is committed to providing a welcoming and inclusive environment for all contributors. We expect all participants to adhere to our code of conduct:

- **Be respectful:** Treat all community members with respect and courtesy
- **Be inclusive:** Welcome newcomers and help them succeed
- **Be collaborative:** Work together to solve problems and share knowledge
- **Be professional:** Maintain professional communication in all interactions

## Getting Started

### Prerequisites

Before contributing, ensure you have the following installed:

#### Required Tools
- **Rust:** Latest stable version (1.70+)
- **Node.js:** Version 18+ with npm/yarn
- **Docker:** For containerized development
- **Git:** Version 2.30+
- **PostgreSQL:** Version 14+ for local development

#### Development Tools
- **IDE:** VS Code with Rust and TypeScript extensions recommended
- **Database Tools:** pgAdmin or similar for database management
- **API Testing:** Postman or curl for API testing
- **Container Tools:** Docker Desktop or equivalent

### Repository Setup

1. **Fork the Repository**
   ```bash
   git clone https://github.com/your-username/adx-core.git
   cd adx-core
   ```

2. **Set Up Remote**
   ```bash
   git remote add upstream https://github.com/adx-core/adx-core.git
   git remote -v
   ```

3. **Install Dependencies**
   ```bash
   # Rust dependencies
   cargo build
   
   # Node.js dependencies
   npm install
   
   # Set up development database
   ./scripts/setup-dev-db.sh
   ```

## Development Environment

### Local Development Setup

#### Database Setup
```bash
# Start PostgreSQL container
docker run --name adx-postgres \
  -e POSTGRES_PASSWORD=development \
  -e POSTGRES_DB=adx_dev \
  -p 5432:5432 \
  -d postgres:14

# Run migrations
cargo run --bin migrate
```

#### Service Development
```bash
# Start all services in development mode
./scripts/dev-start.sh

# Or start individual services
cd services/auth && cargo run
cd services/user && cargo run
cd services/file && cargo run
```

#### Frontend Development
```bash
# Start shell application
cd apps/shell && npm run dev

# Start micro-frontends
cd apps/auth && npm run dev
cd apps/workflow && npm run dev
```

### Environment Variables

Create a `.env` file in the project root:

```env
# Database
DATABASE_URL=postgresql://postgres:development@localhost:5432/adx_dev

# Temporal
TEMPORAL_URL=localhost:7233

# Redis
REDIS_URL=redis://localhost:6379

# JWT
JWT_SECRET=your-development-secret

# File Storage
STORAGE_PROVIDER=local
STORAGE_PATH=./storage

# Logging
RUST_LOG=debug
```

## Contribution Workflow

### 1. Choose Your Contribution

#### Bug Fixes
- Look for issues labeled `good first issue` or `bug`
- Reproduce the issue locally before fixing
- Include test cases that verify the fix

#### Feature Development
- Check existing feature requests or create a new issue
- Discuss the approach with maintainers before starting
- Break large features into smaller, reviewable pieces

#### Documentation
- Improve existing documentation clarity
- Add missing documentation for new features
- Fix typos and formatting issues

### 2. Create a Branch

Use descriptive branch names that indicate the type and scope of your contribution:

```bash
# Feature branches
git checkout -b feature/auth/sso-integration
git checkout -b feature/workflow/approval-chains

# Bug fix branches
git checkout -b bugfix/file/upload-timeout
git checkout -b bugfix/user/duplicate-email

# Documentation branches
git checkout -b docs/api/openapi-updates
git checkout -b docs/readme/setup-instructions
```

### 3. Development Process

#### Make Changes
- Follow the coding standards outlined below
- Write tests for new functionality
- Update documentation as needed
- Ensure all tests pass locally

#### Commit Guidelines
Follow conventional commit format:

```
type(scope): description

[optional body]

[optional footer]
```

**Types:**
- `feat`: New feature
- `fix`: Bug fix
- `docs`: Documentation changes
- `style`: Code style changes (formatting, etc.)
- `refactor`: Code refactoring
- `test`: Adding or updating tests
- `chore`: Maintenance tasks

**Examples:**
```bash
git commit -m "feat(auth): add SAML SSO integration"
git commit -m "fix(workflow): resolve timeout issue in long-running workflows"
git commit -m "docs(api): update authentication endpoint documentation"
```

## Coding Standards

### Rust Standards

#### Code Style
```rust
// Use descriptive names
pub struct UserService {
    repository: Arc<dyn UserRepository>,
    event_bus: EventBus,
}

// Document public APIs
/// Creates a new user with the provided information.
/// 
/// # Arguments
/// * `request` - The user creation request containing email, name, and tenant info
/// 
/// # Returns
/// Returns the created user or an error if creation fails
pub async fn create_user(&self, request: CreateUserRequest) -> Result<User, ServiceError> {
    // Implementation
}

// Use proper error handling
match self.repository.create(user).await {
    Ok(user) => {
        info!(user_id = %user.id, "User created successfully");
        Ok(user)
    }
    Err(e) => {
        error!(error = %e, "Failed to create user");
        Err(ServiceError::CreationFailed(e))
    }
}
```

#### Performance Guidelines
- Use `Arc` for shared data across async boundaries
- Prefer `tokio::spawn` for CPU-intensive tasks
- Use connection pooling for database access
- Implement proper error handling with structured logging

### TypeScript Standards

#### Code Style
```typescript
// Use descriptive interfaces
interface CreateUserRequest {
  email: string;
  name: string;
  tenantId: string;
  permissions: Permission[];
}

// Document complex functions
/**
 * Creates a new user with the specified information.
 * 
 * @param request - User creation request
 * @returns Promise resolving to the created user
 * @throws {ValidationError} When request data is invalid
 */
export async function createUser(request: CreateUserRequest): Promise<User> {
  // Implementation
}

// Use proper error handling
try {
  const user = await userService.createUser(request);
  return user;
} catch (error) {
  if (error instanceof ValidationError) {
    throw new BadRequestError(error.message);
  }
  throw error;
}
```

#### React Components
```typescript
// Use functional components with TypeScript
interface UserListProps {
  users: User[];
  onUserSelect: (user: User) => void;
  loading?: boolean;
}

export const UserList: React.FC<UserListProps> = ({
  users,
  onUserSelect,
  loading = false
}) => {
  if (loading) {
    return <LoadingSpinner />;
  }

  return (
    <div className="user-list">
      {users.map(user => (
        <UserCard
          key={user.id}
          user={user}
          onClick={() => onUserSelect(user)}
        />
      ))}
    </div>
  );
};
```

## Testing Requirements

### Test Coverage Standards

- **Unit Tests:** 90% coverage for business logic
- **Integration Tests:** All API endpoints covered
- **E2E Tests:** Critical user workflows covered

### Rust Testing

#### Unit Tests
```rust
#[cfg(test)]
mod tests {
    use super::*;
    use mockall::predicate::*;

    #[tokio::test]
    async fn test_create_user_success() {
        // Arrange
        let mut mock_repo = MockUserRepository::new();
        mock_repo
            .expect_create()
            .with(eq(expected_request))
            .times(1)
            .returning(|_| Ok(expected_user));

        let service = UserService::new(Arc::new(mock_repo));

        // Act
        let result = service.create_user(request).await;

        // Assert
        assert!(result.is_ok());
        let user = result.unwrap();
        assert_eq!(user.email, "test@example.com");
    }
}
```

#### Integration Tests
```rust
#[tokio::test]
async fn test_user_creation_workflow() {
    let test_env = TestEnvironment::new().await;
    
    let request = CreateUserRequest {
        email: "test@example.com".to_string(),
        name: "Test User".to_string(),
        tenant_id: test_env.test_tenant_id,
    };

    let result = test_env.user_service
        .create_user(request)
        .await
        .expect("User creation should succeed");

    assert_eq!(result.email, "test@example.com");
}
```

### TypeScript Testing

#### Component Tests
```typescript
describe('UserList', () => {
  it('should render users correctly', () => {
    const mockUsers = [
      { id: '1', email: 'user1@example.com', name: 'User 1' },
      { id: '2', email: 'user2@example.com', name: 'User 2' },
    ];

    render(
      <UserList
        users={mockUsers}
        onUserSelect={jest.fn()}
      />
    );

    expect(screen.getByText('User 1')).toBeInTheDocument();
    expect(screen.getByText('User 2')).toBeInTheDocument();
  });

  it('should call onUserSelect when user is clicked', () => {
    const mockOnSelect = jest.fn();
    const mockUsers = [
      { id: '1', email: 'user1@example.com', name: 'User 1' },
    ];

    render(
      <UserList
        users={mockUsers}
        onUserSelect={mockOnSelect}
      />
    );

    fireEvent.click(screen.getByText('User 1'));
    expect(mockOnSelect).toHaveBeenCalledWith(mockUsers[0]);
  });
});
```

## Documentation Guidelines

### Code Documentation

#### Rust Documentation
- Use `///` for public API documentation
- Include examples for complex functions
- Document error conditions and return types
- Use `#[doc(hidden)]` for internal APIs

#### TypeScript Documentation
- Use JSDoc comments for exported functions
- Document component props with TypeScript interfaces
- Include usage examples in component documentation
- Document API endpoints with OpenAPI specifications

### API Documentation

#### OpenAPI Specifications
```yaml
/api/users:
  post:
    summary: Create a new user
    description: Creates a new user in the specified tenant
    requestBody:
      required: true
      content:
        application/json:
          schema:
            $ref: '#/components/schemas/CreateUserRequest'
    responses:
      201:
        description: User created successfully
        content:
          application/json:
            schema:
              $ref: '#/components/schemas/User'
      400:
        description: Invalid request data
      409:
        description: User already exists
```

### README Updates

When adding new features or changing functionality:

1. Update the main README.md with new installation or usage instructions
2. Update service-specific READMEs in their respective directories
3. Add or update examples in the `docs/examples/` directory
4. Update the changelog with your changes

## Pull Request Process

### Before Submitting

1. **Rebase on Latest Main**
   ```bash
   git fetch upstream
   git rebase upstream/main
   ```

2. **Run All Tests**
   ```bash
   # Rust tests
   cargo test --workspace
   
   # TypeScript tests
   npm test
   
   # Integration tests
   ./scripts/run-integration-tests.sh
   ```

3. **Check Code Quality**
   ```bash
   # Rust linting
   cargo clippy --all-targets --all-features
   cargo fmt --check
   
   # TypeScript linting
   npm run lint
   npm run type-check
   ```

### Pull Request Template

When creating a pull request, use this template:

```markdown
## Description
Brief description of the changes and why they were made.

## Type of Change
- [ ] Bug fix (non-breaking change that fixes an issue)
- [ ] New feature (non-breaking change that adds functionality)
- [ ] Breaking change (fix or feature that would cause existing functionality to not work as expected)
- [ ] Documentation update

## Testing
- [ ] Unit tests added/updated
- [ ] Integration tests added/updated
- [ ] Manual testing completed
- [ ] All tests pass

## Checklist
- [ ] Code follows project style guidelines
- [ ] Self-review completed
- [ ] Code is commented appropriately
- [ ] Documentation updated
- [ ] No new warnings introduced
- [ ] Related issues linked

## Screenshots (if applicable)
Add screenshots to help explain your changes.

## Additional Notes
Any additional information that reviewers should know.
```

### Review Process

1. **Automated Checks:** CI/CD pipeline runs automatically
2. **Code Review:** At least 2 reviewers required for most changes
3. **Security Review:** Required for authentication, authorization, or security-related changes
4. **Performance Review:** Required for changes affecting critical paths
5. **Final Approval:** Maintainer approval required before merge

## Issue Guidelines

### Bug Reports

When reporting bugs, include:

```markdown
## Bug Description
Clear description of what the bug is.

## Steps to Reproduce
1. Go to '...'
2. Click on '....'
3. Scroll down to '....'
4. See error

## Expected Behavior
What you expected to happen.

## Actual Behavior
What actually happened.

## Environment
- OS: [e.g., macOS 12.0]
- Browser: [e.g., Chrome 95.0]
- Version: [e.g., v1.2.3]

## Additional Context
Add any other context about the problem.

## Logs
```
Paste relevant logs here
```
```

### Feature Requests

When requesting features, include:

```markdown
## Feature Description
Clear description of the proposed feature.

## Use Case
Describe the business case or user need.

## Proposed Solution
Describe how you envision the feature working.

## Alternatives Considered
Describe alternative solutions you've considered.

## Additional Context
Add any other context or mockups.
```

## Security Contributions

### Security-Related Changes

For security-related contributions:

1. **Do not** disclose security vulnerabilities in public issues
2. **Contact** security@adxcore.com for vulnerability reports
3. **Include** security review in all authentication/authorization changes
4. **Test** security implications thoroughly
5. **Document** security considerations in pull requests

### Security Review Checklist

- [ ] Input validation implemented
- [ ] Authentication/authorization properly enforced
- [ ] Sensitive data properly protected
- [ ] Audit logging included
- [ ] Security headers configured
- [ ] No secrets in code
- [ ] Dependency vulnerabilities checked

## Getting Help

### Communication Channels

- **GitHub Issues:** For bug reports and feature requests
- **GitHub Discussions:** For questions and general discussion
- **Discord:** Real-time chat with the community
- **Email:** contact@adxcore.com for business inquiries

### Documentation Resources

- **Architecture Guide:** `/docs/architecture/`
- **API Documentation:** `/docs/api/`
- **Deployment Guide:** `/docs/deployment/`
- **Examples:** `/docs/examples/`

### Mentorship Program

New contributors can request mentorship:

1. Comment on an issue expressing interest in contributing
2. Mention that you'd like mentorship support
3. A maintainer will be assigned to help guide your contribution
4. Regular check-ins will be scheduled to ensure success

## Recognition

We believe in recognizing our contributors:

- **Contributors List:** All contributors are listed in CONTRIBUTORS.md
- **Release Notes:** Significant contributions are highlighted in release notes
- **Community Spotlight:** Outstanding contributors featured in community updates
- **Swag Program:** Contributors receive ADX CORE swag
- **Conference Opportunities:** Speaking opportunities at conferences for major contributors

## Thank You

Thank you for contributing to ADX CORE! Your efforts help make enterprise workflow orchestration more reliable, secure, and accessible for organizations worldwide.

---

**Questions?** Reach out to us at contributing@adxcore.com or create a discussion on GitHub.

**Document Owner:** Open Source Program Office  
**Last Updated:** January 2025  
**Next Review:** Quarterly