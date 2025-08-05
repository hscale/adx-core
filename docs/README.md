# ADX Core AI - Documentation Hub

Welcome to the comprehensive documentation for ADX Core AI Platform - a next-generation multi-tenant SaaS ecosystem powered by AI workflow automation and advanced analytics.

## 🚀 Quick Start

**New to the project?** Start here:
- [**30-Second Setup**](onboarding/quick-start.md) - Get running immediately
- [**Development Environment**](onboarding/development-setup.md) - Complete local setup
- [**Your First Contribution**](onboarding/first-contribution.md) - Make your first change

**Returning developer?**
```bash
# Start everything
pnpm dev

# Check system health
pnpm health-check
```

## 📚 Documentation Categories

### 🎯 Onboarding & Getting Started
- [Quick Start Guide](onboarding/quick-start.md) - 30-second setup
- [Development Environment Setup](onboarding/development-setup.md) - Complete local environment
- [Team Onboarding](onboarding/team-onboarding.md) - For new team members
- [First Contribution Guide](onboarding/first-contribution.md) - Your first PR
- [IDE Configuration](onboarding/ide-setup.md) - VS Code, JetBrains, etc.

### 🏗️ Architecture & Design
- [System Overview](architecture/system-overview.md) - High-level architecture
- [Microservices Architecture](architecture/microservices.md) - Backend services design
- [Frontend Architecture](architecture/frontend.md) - Micro-frontends & BFF pattern
- [Database Design](architecture/database.md) - Multi-tenant data architecture
- [Security Architecture](architecture/security.md) - Authentication & authorization
- [Event-Driven Architecture](architecture/events.md) - Event bus & messaging
- [AI Integration](architecture/ai-integration.md) - AI/ML pipeline architecture

### 📡 API Documentation
- [API Overview](api/overview.md) - REST API principles
- [Authentication APIs](api/auth.md) - Login, logout, tokens
- [User Management APIs](api/users.md) - User CRUD operations
- [Tenant APIs](api/tenants.md) - Multi-tenant operations
- [File Management APIs](api/files.md) - File upload, processing
- [Workflow APIs](api/workflows.md) - Workflow orchestration
- [WebSocket APIs](api/websockets.md) - Real-time communication

### ⚙️ Operations & DevOps
- [Deployment Guide](operations/deployment.md) - Production deployment
- [Monitoring & Observability](operations/monitoring.md) - Logs, metrics, tracing
- [Database Operations](operations/database.md) - Migrations, backups
- [Security Operations](operations/security.md) - Security best practices
- [Troubleshooting](operations/troubleshooting.md) - Common issues & solutions
- [Performance Tuning](operations/performance.md) - Optimization guide

## 🎯 Quick Navigation by Role

### 🧑‍💻 **Backend Developers**
- [Backend Architecture](architecture/microservices.md)
- [API Development Guide](api/overview.md)
- [Database Schema](architecture/database.md)
- [Testing Strategy](onboarding/testing.md)

### 🎨 **Frontend Developers**
- [Frontend Architecture](architecture/frontend.md)
- [Micro-Frontend Development](onboarding/microfrontend-dev.md)
- [Design System](api/design-system.md)
- [BFF Integration](api/bff-integration.md)

### 🚀 **DevOps Engineers**
- [Infrastructure Setup](operations/infrastructure.md)
- [CI/CD Pipelines](operations/cicd.md)
- [Monitoring Setup](operations/monitoring.md)
- [Security Configuration](operations/security.md)

### 👑 **Product Managers**
- [Feature Development Process](onboarding/feature-process.md)
- [API Capabilities](api/overview.md)
- [Performance Metrics](operations/metrics.md)
- [User Analytics](operations/analytics.md)

### 🎯 **Team Leads**
- [Code Review Guidelines](onboarding/code-review.md)
- [Architecture Decisions](architecture/decisions.md)
- [Team Processes](onboarding/team-processes.md)
- [Quality Standards](onboarding/quality-standards.md)

## 🔧 Development Workflows

### Daily Development
```bash
# Start development environment
pnpm dev

# Run tests
pnpm test

# Build everything
pnpm build

# Check code quality
pnpm lint && pnpm type-check
```

### Common Tasks
- [Adding a New Service](onboarding/new-service.md)
- [Creating a Micro-Frontend](onboarding/new-microfrontend.md)
- [Adding Database Migrations](operations/migrations.md)
- [Implementing APIs](api/implementation-guide.md)

## 📊 System Status

### Service Health
- **API Gateway**: ✅ Operational (Port 8080)
- **Authentication**: ✅ Operational (Port 8081)
- **User Service**: ✅ Operational (Port 8082)
- **File Service**: ✅ Operational (Port 8083)
- **Workflow Engine**: ✅ Operational (Port 8084)

### Key Metrics
- **Uptime**: 99.9%
- **Response Time**: <100ms (p95)
- **Error Rate**: <0.1%
- **Test Coverage**: >85%

## 🆘 Getting Help

### Immediate Help
- **Blockers**: #engineering-blockers (Slack)
- **Architecture Questions**: @system-architect
- **DevOps Issues**: @devops-team

### Self-Service Resources
1. [Troubleshooting Guide](operations/troubleshooting.md)
2. [FAQ](onboarding/faq.md)
3. [Common Error Solutions](operations/error-solutions.md)

### Office Hours
- **Architecture Review**: Wednesdays 2-3 PM PST
- **Code Review Sessions**: Fridays 10-11 AM PST
- **DevOps Support**: Daily 9-10 AM PST

## 🎯 Current Sprint Goals

### Backend Team
- [ ] Implement tenant isolation improvements
- [ ] Add real-time notification system
- [ ] Performance optimization (sub-100ms targets)

### Frontend Team
- [ ] Complete micro-frontend migration
- [ ] Implement design system v2
- [ ] Add offline-first capabilities

### DevOps Team
- [ ] Kubernetes migration
- [ ] Enhanced monitoring dashboard
- [ ] Automated security scanning

## 📋 Contributing

1. **Read**: [Contribution Guidelines](onboarding/contributing.md)
2. **Setup**: [Development Environment](onboarding/development-setup.md)
3. **Code**: Follow [Code Standards](onboarding/code-standards.md)
4. **Test**: Run full test suite
5. **Submit**: Create PR with [PR Template](onboarding/pr-template.md)

## 📞 Emergency Contacts

- **System Down**: @oncall-engineer (PagerDuty)
- **Security Incident**: @security-team
- **Data Issues**: @data-team
- **Customer Impact**: @support-team

---

## 📈 Metrics & KPIs

- **Developer Velocity**: 95th percentile
- **System Reliability**: 99.9% uptime
- **Customer Satisfaction**: 4.8/5.0
- **Security Score**: AAA rating

---

**Need to update this documentation?** 
See our [Documentation Guidelines](onboarding/documentation-guidelines.md) and submit a PR!

*Last updated: [Auto-generated timestamp]*