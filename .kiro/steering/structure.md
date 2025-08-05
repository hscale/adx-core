# ADX CORE - Structure Steering Document

## Repository Organization

### Monorepo Architecture

ADX CORE follows a monorepo structure that optimizes for development velocity while maintaining clear service boundaries and team ownership. The structure balances shared tooling benefits with service independence.

```
adx-core/
├── services/                      # Rust microservices
│   ├── auth/                     # Authentication and authorization
│   ├── user/                     # User management
│   ├── tenant/                   # Multi-tenant management
│   ├── file/                     # File storage and processing
│   ├── workflow/                 # Workflow orchestration
│   └── api-gateway/              # API gateway and routing
├── apps/                         # Frontend applications
│   ├── shell/                    # Module Federation host
│   ├── auth/                     # Authentication UI
│   ├── workflow/                 # Workflow designer
│   ├── file/                     # File management
│   ├── user/                     # User management UI
│   └── settings/                 # Platform settings
├── bff/                          # Backend for Frontend services
│   ├── auth-bff/                 # Auth data aggregation
│   ├── workflow-bff/             # Workflow data aggregation
│   ├── file-bff/                 # File data aggregation
│   ├── user-bff/                 # User data aggregation
│   └── settings-bff/             # Settings data aggregation
├── packages/                     # Shared libraries
│   ├── shared-types/             # Common type definitions
│   ├── ui-components/            # Shared React components
│   ├── temporal-workflows/       # Workflow definitions
│   ├── database-schemas/         # Database schema definitions
│   └── common-utils/             # Shared utilities
├── tools/                        # Development and build tools
│   ├── codegen/                  # Code generation tools
│   ├── migration/                # Database migration tools
│   ├── testing/                  # Testing utilities
│   └── deployment/               # Deployment scripts
├── infrastructure/               # Infrastructure as Code
│   ├── terraform/                # Infrastructure provisioning
│   ├── k8s/                      # Kubernetes manifests
│   ├── docker/                   # Container definitions
│   └── monitoring/               # Observability configuration
└── docs/                         # Documentation
    ├── api/                      # API documentation
    ├── architecture/             # Architecture decisions
    ├── deployment/               # Deployment guides
    └── user/                     # User documentation
```

## Team Structure and Ownership

### Vertical Team Organization

Teams are organized around enterprise workflow domains with full-stack ownership, enabling rapid iteration and clear accountability for each area of the workflow orchestration platform.
Each team owns a complete vertical slice of the platform, including backend service, frontend application, BFF service, and related infrastructure.

#### Auth Team
**Responsibility:** Authentication, authorization, and security
- **Backend:** `services/auth/`
- **Frontend:** `apps/auth/`
- **BFF:** `bff/auth-bff/`
- **Shared:** User authentication flows, security policies
- **Team Size:** 3-4 engineers

#### Workflow Team
**Responsibility:** Workflow orchestration and management
- **Backend:** `services/workflow/`
- **Frontend:** `apps/workflow/`
- **BFF:** `bff/workflow-bff/`
- **Shared:** Temporal workflow definitions, workflow templates
- **Team Size:** 4-5 engineers

#### File Team
**Responsibility:** File storage, processing, and management
- **Backend:** `services/file/`
- **Frontend:** `apps/file/`
- **BFF:** `bff/file-bff/`
- **Shared:** File processing workflows, storage abstractions
- **Team Size:** 3-4 engineers

#### User Team
**Responsibility:** User and tenant management
- **Backend:** `services/user/`, `services/tenant/`
- **Frontend:** `apps/user/`, `apps/settings/`
- **BFF:** `bff/user-bff/`, `bff/settings-bff/`
- **Shared:** User management workflows, tenant isolation
- **Team Size:** 3-4 engineers

#### Platform Team
**Responsibility:** Shared infrastructure and platform services
- **Backend:** `services/api-gateway/`
- **Frontend:** `apps/shell/`
- **Shared:** All `packages/`, `tools/`, `infrastructure/`
- **Team Size:** 5-6 engineers

### Cross-Team Coordination

#### Architecture Council
- **Members:** Technical leads from each team + platform architects
- **Frequency:** Weekly
- **Purpose:** Architecture decisions, cross-team coordination, technical debt
- **Authority:** Final decision on architectural changes

#### Integration Team
- **Members:** One engineer from each team (rotating monthly)
- **Frequency:** Daily during integration phases
- **Purpose:** Cross-service integration testing and coordination
- **Authority:** Integration approval for releases

## Development Workflow

### Branch Strategy

#### Main Branches
- **`main`:** Production-ready code, always deployable
- **`develop`:** Integration branch for ongoing development
- **`release/vX.Y.Z`:** Release preparation and hotfixes

#### Feature Branches
```
feature/{team-name}/{feature-description}
├── feature/auth/sso-integration
├── feature/workflow/approval-chains
├── feature/file/virus-scanning
└── feature/platform/monitoring-dashboard
```

#### Cross-Team Changes
```
feature/cross-team/{change-description}
├── feature/cross-team/user-workflow-integration
└── feature/cross-team/new-shared-types
```

### Code Review Process

#### Review Requirements
- **Single Team Changes:** 2 approvals from team members
- **Cross-Team Changes:** 1 approval from each affected team
- **Shared Package Changes:** 1 approval from platform team + 1 from affected teams
- **Infrastructure Changes:** 2 approvals from platform team

#### Review Checklist
- [ ] Code follows team style guidelines
- [ ] Tests added for new functionality
- [ ] Documentation updated
- [ ] Breaking changes documented
- [ ] Security review for auth/security changes
- [ ] Performance impact assessed

### Release Coordination

#### Service Versioning
```
services/{service-name}/
├── Cargo.toml                    # Version: 1.2.3
├── CHANGELOG.md                  # Release notes
└── migrations/                   # Database migrations
    ├── 001_initial.sql
    └── 002_add_features.sql
```

#### Release Process
1. **Feature Complete:** All features for release merged to `develop`
2. **Integration Testing:** Cross-service integration tests pass
3. **Release Branch:** Create `release/vX.Y.Z` from `develop`
4. **Staging Deployment:** Deploy to staging environment
5. **User Acceptance:** Product team approval
6. **Production Deployment:** Deploy services in dependency order
7. **Release Notes:** Update documentation and communication

## Code Organization Standards

### Service Structure

#### Rust Microservice Template
```
services/{service-name}/
├── Cargo.toml                    # Dependencies and metadata
├── src/
│   ├── main.rs                   # Service entry point
│   ├── lib.rs                    # Public API
│   ├── config.rs                 # Configuration management
│   ├── routes/                   # HTTP route handlers
│   │   ├── mod.rs
│   │   ├── health.rs
│   │   └── {resource}.rs
│   ├── services/                 # Business logic
│   │   ├── mod.rs
│   │   └── {domain}_service.rs
│   ├── repositories/             # Data access layer
│   │   ├── mod.rs
│   │   └── {entity}_repository.rs
│   ├── models/                   # Domain models
│   │   ├── mod.rs
│   │   └── {entity}.rs
│   ├── workflows/                # Temporal workflows
│   │   ├── mod.rs
│   │   └── {workflow}_workflow.rs
│   └── utils/                    # Service-specific utilities
├── tests/                        # Integration tests
├── migrations/                   # Database migrations
├── Dockerfile                    # Container definition
└── README.md                     # Service documentation
```

#### Frontend Application Template
```
apps/{app-name}/
├── package.json                  # Dependencies and scripts
├── webpack.config.js             # Module Federation config
├── src/
│   ├── index.tsx                 # Application entry point
│   ├── App.tsx                   # Main application component
│   ├── routes/                   # Route definitions
│   ├── components/               # React components
│   │   ├── {Feature}/
│   │   │   ├── index.ts
│   │   │   ├── {Feature}.tsx
│   │   │   └── {Feature}.test.tsx
│   │   └── common/               # Reusable components
│   ├── hooks/                    # Custom React hooks
│   ├── services/                 # API communication
│   ├── stores/                   # State management
│   ├── types/                    # TypeScript type definitions
│   └── utils/                    # Application utilities
├── public/                       # Static assets
├── tests/                        # Test files
└── README.md                     # Application documentation
```

### Shared Package Structure

#### Shared Types Package
```
packages/shared-types/
├── Cargo.toml                    # Rust workspace member
├── package.json                  # TypeScript package
├── src/
│   ├── lib.rs                    # Rust exports
│   ├── index.ts                  # TypeScript exports
│   ├── api/                      # API request/response types
│   ├── entities/                 # Domain entity types
│   ├── events/                   # Event types
│   └── errors/                   # Error types
├── codegen/                      # Type generation scripts
└── README.md
```

## Development Standards

### Naming Conventions

#### Rust Services
- **Files:** `snake_case.rs`
- **Functions:** `snake_case`
- **Types:** `PascalCase`
- **Constants:** `SCREAMING_SNAKE_CASE`
- **Modules:** `snake_case`

#### TypeScript Applications
- **Files:** `PascalCase.tsx` for components, `camelCase.ts` for utilities
- **Components:** `PascalCase`
- **Functions:** `camelCase`
- **Types:** `PascalCase`
- **Constants:** `SCREAMING_SNAKE_CASE`

#### Database Schema
- **Tables:** `snake_case`
- **Columns:** `snake_case`
- **Indexes:** `idx_{table}_{column}`
- **Foreign Keys:** `fk_{table}_{referenced_table}`

### Testing Standards

#### Test Organization
```
tests/
├── unit/                         # Unit tests (70% of tests)
├── integration/                  # Service integration tests (20%)
├── e2e/                          # End-to-end tests (10%)
└── fixtures/                     # Test data and utilities
```

#### Test Naming
- **Rust:** `#[tokio::test] async fn test_{functionality}_{scenario}()`
- **TypeScript:** `describe('{Component}', () => { it('should {behavior}', () => {}) })`

#### Coverage Requirements
- **Unit Tests:** 90% code coverage
- **Integration Tests:** All API endpoints
- **E2E Tests:** Critical user journeys

### Documentation Standards

#### Code Documentation
- **Rust:** Comprehensive `///` documentation for public APIs
- **TypeScript:** JSDoc comments for exported functions and components
- **API:** OpenAPI/Swagger specifications for all endpoints

#### Architecture Documentation
- **ADRs:** Architecture Decision Records for significant decisions
- **Runbooks:** Operational procedures and troubleshooting guides
- **Onboarding:** Team-specific onboarding documentation

## Deployment Architecture

### Environment Structure

#### Development Environments
- **Local:** Individual developer environments
- **Shared Dev:** Integration testing environment
- **Staging:** Production-like environment for final testing
- **Production:** Live customer environment

#### Service Deployment

##### Container Strategy
- **Base Images:** Distroless containers for security
- **Multi-stage Builds:** Optimize for size and security
- **Health Checks:** Kubernetes-native health monitoring
- **Resource Limits:** Memory and CPU limits per service

##### Kubernetes Organization
```
k8s/
├── base/                         # Base Kubernetes manifests
│   ├── namespace.yaml
│   ├── configmap.yaml
│   └── secret.yaml
├── overlays/                     # Environment-specific overlays
│   ├── development/
│   ├── staging/
│   └── production/
└── services/                     # Per-service manifests
    ├── auth-service/
    ├── user-service/
    └── file-service/
```

### Infrastructure Management

#### Terraform Organization
```
infrastructure/terraform/
├── modules/                      # Reusable infrastructure modules
│   ├── database/
│   ├── kubernetes/
│   └── monitoring/
├── environments/                 # Environment-specific configs
│   ├── development/
│   ├── staging/
│   └── production/
└── global/                       # Global infrastructure
```

#### State Management
- **Backend:** S3 with DynamoDB locking
- **Workspaces:** Environment separation
- **Modules:** Reusable infrastructure components

## Quality Assurance

### Code Quality Gates

#### Pre-commit Hooks
- **Rust:** `cargo fmt`, `cargo clippy`, `cargo test`
- **TypeScript:** `prettier`, `eslint`, `jest`
- **General:** License headers, commit message format

#### CI/CD Pipeline
1. **Lint:** Code style and quality checks
2. **Test:** Unit and integration tests
3. **Build:** Service and application builds
4. **Security:** Vulnerability scanning
5. **Deploy:** Automated deployment to environments

### Performance Standards

#### Service Performance
- **Response Time:** 95th percentile < 500ms
- **Throughput:** 1000+ requests per second per service
- **Memory Usage:** < 512MB per service instance
- **CPU Usage:** < 1 CPU core per service instance

#### Frontend Performance
- **Initial Load:** < 3 seconds for shell application
- **Module Loading:** < 1 second for micro-frontend modules
- **Bundle Size:** < 500KB per micro-frontend
- **Core Web Vitals:** Green scores across all metrics

## Security Standards

### Security by Design

#### Data Protection
- **Encryption:** AES-256 at rest, TLS 1.3 in transit
- **Access Control:** Role-based with principle of least privilege
- **Audit Logging:** All data access and modifications logged
- **Data Retention:** Configurable retention policies per tenant

#### Service Security
- **Authentication:** JWT tokens with short expiration
- **Authorization:** Resource-level permissions checking
- **Network Security:** Service mesh with mTLS
- **Container Security:** Non-root users, minimal attack surface

#### Development Security
- **Dependency Scanning:** Automated vulnerability scanning
- **Secret Management:** No secrets in code, secure secret storage
- **Code Review:** Security-focused review for sensitive changes
- **Penetration Testing:** Regular third-party security assessments

## Conclusion

The ADX CORE structure is designed to maximize development velocity while maintaining clear boundaries, security, and operational excellence. The monorepo approach provides shared tooling benefits while vertical team ownership ensures accountability and domain expertise.

Key structural advantages:
- **Team Autonomy:** Each team owns complete vertical stack
- **Shared Standards:** Consistent patterns across all services
- **Type Safety:** Compile-time guarantees across service boundaries
- **Operational Excellence:** Infrastructure as code with comprehensive monitoring

This structure supports rapid development and deployment while ensuring enterprise-grade security, reliability, and maintainability.

---

**Document Owner:** Engineering Leadership  
**Review Cycle:** Quarterly structure review with monthly updates  
**Last Updated:** January 2025  
**Next Review:** April 2025