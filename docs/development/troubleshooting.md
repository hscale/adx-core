# ADX CORE - MVP Foundation Troubleshooting Guide

## Overview

This guide provides solutions to common issues encountered during local development of the ADX CORE MVP Foundation with Docker Desktop on macOS. It covers setup problems, service connectivity issues, workflow debugging, and performance optimization.

## Quick Diagnostics

### System Health Check
```bash
# Run complete system health check
make health-check

# Check individual components
./scripts/dev/utils/health-check.sh

# Verify Docker Desktop status
docker info
docker-compose ps
```

### Service Status Verification
```bash
# Check all services are running
docker-compose -f infrastructure/local/docker-compose.yml ps

# Test service connectivity
curl http://localhost:8080/health  # Auth service
curl http://localhost:8081/health  # Workflow service
curl http://localhost:8082/health  # File service
curl http://localhost:8083/health  # Tenant service

# Check Temporal cluster
temporal server health
curl http://localhost:8088/health  # Temporal UI
```

## Common Issues and Solutions

### 1. Docker Desktop Issues

#### Issue: Docker Desktop Not Starting
**Symptoms:**
- Docker commands fail with "Cannot connect to the Docker daemon"
- Services won't start with docker-compose

**Solutions:**
```bash
# Restart Docker Desktop
pkill -f Docker
open -a Docker

# Wait for Docker to fully start
until docker info >/dev/null 2>&1; do
    echo "Waiting for Docker to start..."
    sleep 2
done

# Increase Docker Desktop resources if needed
# Go to Docker Desktop > Settings > Resources
# Recommended: 8GB RAM, 4 CPUs for ADX CORE
```

#### Issue: Port Conflicts
**Symptoms:**
- "Port already in use" errors
- Services fail to bind to ports

**Solutions:**
```bash
# Check what's using the ports
lsof -i :5432  # PostgreSQL
lsof -i :6379  # Redis
lsof -i :7233  # Temporal
lsof -i :8088  # Temporal UI

# Kill processes using required ports
sudo lsof -ti:5432 | xargs kill -9

# Use alternative ports if needed
# Edit infrastructure/local/docker-compose.yml
```

### 2. Database Issues

#### Issue: PostgreSQL Connection Failures
**Symptoms:**
- Services can't connect to database
- "Connection refused" errors
- Database migrations fail

**Solutions:**
```bash
# Check PostgreSQL container status
docker logs adx-postgres

# Restart PostgreSQL container
docker-compose -f infrastructure/local/docker-compose.yml restart postgres

# Verify database is accessible
psql -h localhost -U adx -d adx_core -c "SELECT 1;"

# Reset database if corrupted
docker-compose -f infrastructure/local/docker-compose.yml down -v
docker-compose -f infrastructure/local/docker-compose.yml up -d postgres
./scripts/dev/database/migrate.sh
./scripts/dev/database/seed.sh
```

#### Issue: Database Migration Failures
**Symptoms:**
- Migration commands fail
- Schema inconsistencies
- "relation does not exist" errors

**Solutions:**
```bash
# Check migration status
cd backend
sqlx migrate info

# Revert and reapply migrations
sqlx migrate revert
sqlx migrate run

# Reset database completely
./scripts/dev/database/reset.sh

# Manually run migrations
sqlx migrate run --source database/migrations
```

### 3. Temporal Cluster Issues

#### Issue: Temporal Server Not Starting
**Symptoms:**
- Temporal UI inaccessible
- Workflows fail to start
- "rpc error: code = Unavailable" messages

**Solutions:**
```bash
# Check Temporal container logs
docker logs adx-temporal

# Restart Temporal cluster
docker-compose -f infrastructure/local/docker-compose.yml restart temporal temporal-ui

# Verify Temporal health
temporal server health

# Check Temporal database connection
docker exec adx-temporal temporal admin cluster describe

# Reset Temporal if needed
docker-compose -f infrastructure/local/docker-compose.yml down temporal temporal-ui
docker volume rm adx-core_temporal_data
docker-compose -f infrastructure/local/docker-compose.yml up -d temporal temporal-ui
```

#### Issue: Workflow Execution Failures
**Symptoms:**
- Workflows stuck in running state
- Activities timing out
- Workflow history showing errors

**Debugging Steps:**
```bash
# Check workflow service logs
docker logs adx-workflow-service

# Access Temporal UI for debugging
open http://localhost:8088

# Check worker status
temporal workflow list --namespace default

# Restart workflow workers
docker-compose -f infrastructure/local/docker-compose.yml restart workflow-service

# Enable debug logging
export RUST_LOG=debug
cargo run --bin workflow-service
```

### 4. Service Connectivity Issues

#### Issue: Services Can't Communicate
**Symptoms:**
- API calls between services fail
- "Connection refused" or timeout errors
- Authentication failures

**Solutions:**
```bash
# Check Docker network
docker network ls
docker network inspect adx-core_adx-network

# Verify service discovery
docker exec adx-auth-service nslookup postgres
docker exec adx-auth-service nslookup temporal

# Test inter-service connectivity
docker exec adx-auth-service curl http://workflow-service:8080/health

# Restart networking
docker-compose -f infrastructure/local/docker-compose.yml down
docker-compose -f infrastructure/local/docker-compose.yml up -d
```

#### Issue: API Gateway Routing Problems
**Symptoms:**
- 404 errors for API endpoints
- Requests not reaching backend services
- CORS errors in frontend

**Solutions:**
```bash
# Check Nginx configuration
docker exec adx-nginx nginx -t

# Reload Nginx configuration
docker exec adx-nginx nginx -s reload

# Check upstream services
docker exec adx-nginx curl http://auth-service:8080/health

# View Nginx logs
docker logs adx-nginx

# Test direct service access
curl http://localhost:8080/api/auth/health
```

### 5. Frontend Development Issues

#### Issue: Frontend Apps Won't Start
**Symptoms:**
- npm/yarn start fails
- Module federation errors
- TypeScript compilation errors

**Solutions:**
```bash
# Clear node modules and reinstall
cd frontend/apps/shell
rm -rf node_modules package-lock.json
npm install

# Check Node.js version
node --version  # Should be 18+

# Clear build cache
npm run clean
rm -rf .vite/

# Start with verbose logging
npm run dev -- --debug

# Check for port conflicts
lsof -i :3000  # Shell app
lsof -i :3001  # Auth app
```

#### Issue: Module Federation Loading Errors
**Symptoms:**
- Remote modules fail to load
- "Loading chunk failed" errors
- Blank pages in micro-frontends

**Solutions:**
```bash
# Verify all micro-frontends are running
curl http://localhost:3001/remoteEntry.js  # Auth app
curl http://localhost:3002/remoteEntry.js  # Workflow app

# Check network connectivity
# Open browser dev tools and check network tab

# Clear browser cache
# Hard refresh (Cmd+Shift+R)

# Restart all frontend apps
./scripts/dev/start/start-frontend.sh
```

### 6. Performance Issues

#### Issue: Slow Local Development
**Symptoms:**
- Services take long to start
- Hot reload is slow
- High CPU/memory usage

**Solutions:**
```bash
# Check Docker Desktop resource allocation
# Increase to 8GB RAM, 4 CPUs minimum

# Optimize Docker for macOS
# Enable "Use gRPC FUSE for file sharing"
# Enable "Use Rosetta for x86/amd64 emulation" (Apple Silicon)

# Clean up Docker resources
docker system prune -f
docker volume prune -f

# Use cargo-watch for faster Rust rebuilds
cd backend/services/auth-service
cargo install cargo-watch
cargo watch -x run

# Optimize file watching
# Add to .gitignore:
target/
node_modules/
.DS_Store
```

#### Issue: Database Performance Problems
**Symptoms:**
- Slow query execution
- High database CPU usage
- Connection timeouts

**Solutions:**
```bash
# Check database configuration
docker exec adx-postgres cat /etc/postgresql/postgresql.conf

# Monitor database performance
docker exec adx-postgres pg_stat_activity

# Optimize PostgreSQL settings
# Edit infrastructure/local/postgres/postgresql.conf:
shared_buffers = 256MB
effective_cache_size = 1GB
maintenance_work_mem = 64MB

# Restart PostgreSQL
docker-compose -f infrastructure/local/docker-compose.yml restart postgres
```

### 7. File and Volume Issues

#### Issue: Permission Denied Errors
**Symptoms:**
- Cannot write to mounted volumes
- File operations fail
- "Permission denied" errors

**Solutions:**
```bash
# Check file permissions
ls -la backend/services/auth-service/

# Fix ownership issues
sudo chown -R $(whoami) .

# Check Docker volume mounts
docker inspect adx-auth-service | grep Mounts -A 20

# Use proper volume syntax in docker-compose.yml
volumes:
  - ./backend/services/auth-service/src:/app/src:rw
```

#### Issue: File Changes Not Detected
**Symptoms:**
- Hot reload not working
- Changes don't trigger rebuilds
- Stale code running

**Solutions:**
```bash
# Check file watching configuration
# For cargo-watch:
cargo watch -x run -w src

# For frontend apps:
npm run dev -- --host 0.0.0.0

# Verify volume mounts are correct
docker exec adx-auth-service ls -la /app/src

# Restart services with clean volumes
docker-compose -f infrastructure/local/docker-compose.yml down -v
docker-compose -f infrastructure/local/docker-compose.yml up -d
```

### 8. Environment Configuration Issues

#### Issue: Environment Variables Not Loading
**Symptoms:**
- Services can't find configuration
- "Environment variable not set" errors
- Services using default values

**Solutions:**
```bash
# Check .env file exists and is properly formatted
ls -la infrastructure/local/.env
cat infrastructure/local/.env

# Verify environment variables in containers
docker exec adx-auth-service env | grep ADX_

# Restart services to reload environment
docker-compose -f infrastructure/local/docker-compose.yml restart

# Use env_file in docker-compose.yml
services:
  auth-service:
    env_file:
      - .env
```

#### Issue: Secret Management Problems
**Symptoms:**
- JWT secret errors
- Database password mismatches
- Service authentication failures

**Solutions:**
```bash
# Generate new secrets
openssl rand -hex 32  # JWT secret
openssl rand -base64 32  # Database password

# Update .env file
echo "ADX_JWT_SECRET=$(openssl rand -hex 32)" >> infrastructure/local/.env

# Restart all services
make clean && make dev
```

## Debugging Techniques

### 1. Structured Logging
```bash
# Enable debug logging for Rust services
export RUST_LOG=debug,sqlx=info

# For specific modules
export RUST_LOG=adx_auth_service=debug,temporal_sdk=info

# JSON structured logging
export ADX_LOG_FORMAT=json
```

### 2. Temporal Workflow Debugging
```bash
# List all workflows
temporal workflow list --namespace default

# Describe specific workflow
temporal workflow describe --workflow-id <workflow-id>

# Show workflow history
temporal workflow show --workflow-id <workflow-id>

# Cancel stuck workflow
temporal workflow cancel --workflow-id <workflow-id>
```

### 3. Database Query Analysis
```sql
-- Check active connections
SELECT * FROM pg_stat_activity WHERE datname = 'adx_core';

-- Monitor query performance
SELECT query, mean_exec_time, calls 
FROM pg_stat_statements 
ORDER BY mean_exec_time DESC 
LIMIT 10;

-- Check locks
SELECT * FROM pg_locks WHERE NOT granted;
```

### 4. API Debugging
```bash
# Test API endpoints with curl
curl -v http://localhost:8080/api/auth/health

# Check request/response headers
curl -I http://localhost:8080/api/auth/health

# Test with authentication
curl -H "Authorization: Bearer <token>" \
     http://localhost:8080/api/workflows
```

## Prevention and Best Practices

### 1. Regular Maintenance
```bash
# Weekly cleanup routine
make clean
docker system prune -f
docker volume prune -f

# Update dependencies
cd backend && cargo update
cd frontend/apps/shell && npm update

# Backup local data
./scripts/dev/maintenance/backup.sh
```

### 2. Development Workflow
```bash
# Start fresh development session
make clean
make init
make dev

# Before committing changes
make test
make lint
make format
```

### 3. Resource Monitoring
```bash
# Monitor Docker resource usage
docker stats

# Check system resources
top -o cpu

# Monitor disk usage
df -h
du -sh adx-core-ai/
```

## Getting Help

### 1. Log Collection
```bash
# Collect all service logs
./scripts/dev/utils/collect-logs.sh

# Generate diagnostic report
./scripts/dev/utils/diagnostic-report.sh
```

### 2. Community Resources
- **Temporal Documentation**: https://docs.temporal.io/
- **Rust Documentation**: https://doc.rust-lang.org/
- **Docker Desktop Issues**: https://docs.docker.com/desktop/troubleshoot/
- **PostgreSQL Troubleshooting**: https://www.postgresql.org/docs/current/

### 3. Team Support
- Check team documentation in `docs/development/team-manuals/`
- Review architecture documentation in `docs/architecture/`
- Consult API documentation in `docs/api/`

### 4. Emergency Recovery
```bash
# Complete environment reset
make emergency-reset

# This will:
# 1. Stop all services
# 2. Remove all volumes
# 3. Clean Docker system
# 4. Rebuild from scratch
# 5. Apply migrations
# 6. Seed test data
```

## Troubleshooting Checklist

Before seeking help, verify you've tried:

- [ ] Checked service health with `make health-check`
- [ ] Restarted Docker Desktop
- [ ] Verified all required ports are available
- [ ] Checked service logs with `docker logs <container-name>`
- [ ] Tested database connectivity
- [ ] Verified Temporal cluster is healthy
- [ ] Cleared browser cache and hard-refreshed
- [ ] Checked file permissions and ownership
- [ ] Verified environment variables are set correctly
- [ ] Tried restarting the specific failing service
- [ ] Attempted a clean rebuild with `make clean && make dev`

Remember: The MVP Foundation is designed for reliability and recoverability. Most issues can be resolved by restarting the affected service or performing a clean rebuild.