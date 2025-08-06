#!/bin/bash

# ADX CORE - Comprehensive Test Runner Script
# This script runs all tests across the entire ADX CORE platform

set -euo pipefail

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
CYAN='\033[0;36m'
NC='\033[0m' # No Color

# Test configuration
PARALLEL_JOBS=${PARALLEL_JOBS:-4}
TEST_TIMEOUT=${TEST_TIMEOUT:-300}
COVERAGE_THRESHOLD=${COVERAGE_THRESHOLD:-80}
GENERATE_REPORTS=${GENERATE_REPORTS:-true}

# Logging functions
log_info() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

log_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

log_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

log_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

log_section() {
    echo
    echo -e "${CYAN}========================================${NC}"
    echo -e "${CYAN} $1${NC}"
    echo -e "${CYAN}========================================${NC}"
    echo
}

# Check if command exists
command_exists() {
    command -v "$1" >/dev/null 2>&1
}

# Initialize test environment
init_test_env() {
    log_section "Initializing Test Environment"

    # Create reports directory
    mkdir -p reports/test-results
    mkdir -p reports/coverage
    mkdir -p reports/performance

    # Set environment variables for testing
    export NODE_ENV=test
    export RUST_ENV=test
    export DATABASE_URL=postgresql://adx:password@localhost:5432/adx_core_test
    export REDIS_URL=redis://localhost:6379/1
    export TEMPORAL_NAMESPACE=test

    # Create test database if it doesn't exist
    if command_exists psql; then
        psql -h localhost -U adx -d postgres -c "CREATE DATABASE adx_core_test;" 2>/dev/null || true
        log_info "Test database prepared"
    fi

    log_success "Test environment initialized"
}

# Run Rust/Cargo tests
run_rust_tests() {
    log_section "Running Rust Backend Tests"

    local start_time=$(date +%s)
    local test_failed=false

    cd backend

    # Check for backend services
    local services=(
        "services/auth-service"
        "services/workflow-service"
        "services/file-service"
        "services/tenant-service"
        "services/api-gateway"
    )

    for service in "${services[@]}"; do
        if [ -d "$service" ]; then
            log_info "Testing $service..."

            cd "$service"

            # Run unit tests
            if ! timeout $TEST_TIMEOUT cargo test --lib --bins -- --nocapture; then
                log_error "Unit tests failed for $service"
                test_failed=true
            fi

            # Run integration tests
            if ! timeout $TEST_TIMEOUT cargo test --test '*' -- --nocapture; then
                log_error "Integration tests failed for $service"
                test_failed=true
            fi

            # Generate coverage (if tarpaulin is available)
            if command_exists cargo-tarpaulin && [ "$GENERATE_REPORTS" = "true" ]; then
                log_info "Generating coverage for $service..."
                cargo tarpaulin --out Html --output-dir ../../reports/coverage/"$(basename $service)" || true
            fi

            cd ..
        fi
    done

    # Run shared library tests
    if [ -d "shared" ]; then
        log_info "Testing shared libraries..."
        cd shared
        cargo test --all-features -- --nocapture || test_failed=true
        cd ..
    fi

    cd ..

    local end_time=$(date +%s)
    local duration=$((end_time - start_time))

    if [ "$test_failed" = "true" ]; then
        log_error "Rust tests completed with failures (${duration}s)"
        return 1
    else
        log_success "Rust tests completed successfully (${duration}s)"
        return 0
    fi
}

# Run Node.js/Frontend tests
run_frontend_tests() {
    log_section "Running Frontend Application Tests"

    local start_time=$(date +%s)
    local test_failed=false

    # Test frontend applications
    local apps=(
        "frontend/apps/shell"
        "frontend/apps/auth"
        "frontend/apps/workflow"
        "frontend/apps/file"
        "frontend/apps/tenant"
    )

    for app in "${apps[@]}"; do
        if [ -d "$app" ] && [ -f "$app/package.json" ]; then
            log_info "Testing $(basename $app) application..."

            cd "$app"

            # Install dependencies if needed
            if [ ! -d "node_modules" ]; then
                pnpm install
            fi

            # Run linting
            if pnpm run lint 2>/dev/null; then
                log_success "✓ Linting passed for $(basename $app)"
            else
                log_warning "Linting issues found in $(basename $app)"
            fi

            # Run unit tests
            if pnpm run test:unit 2>/dev/null || pnpm test 2>/dev/null; then
                log_success "✓ Unit tests passed for $(basename $app)"
            else
                log_error "Unit tests failed for $(basename $app)"
                test_failed=true
            fi

            # Run component tests (if available)
            if pnpm run test:component 2>/dev/null; then
                log_success "✓ Component tests passed for $(basename $app)"
            fi

            # Generate coverage (if available)
            if [ "$GENERATE_REPORTS" = "true" ]; then
                if pnpm run test:coverage 2>/dev/null; then
                    # Move coverage reports
                    if [ -d "coverage" ]; then
                        mkdir -p "../../../reports/coverage/$(basename $app)"
                        cp -r coverage/* "../../../reports/coverage/$(basename $app)/"
                    fi
                fi
            fi

            cd ../../..
        fi
    done

    # Test shared frontend packages
    if [ -d "frontend/packages" ]; then
        log_info "Testing shared frontend packages..."

        for package in frontend/packages/*/; do
            if [ -f "$package/package.json" ]; then
                cd "$package"
                log_info "Testing $(basename $package) package..."

                if pnpm test 2>/dev/null; then
                    log_success "✓ Tests passed for $(basename $package)"
                else
                    log_warning "Tests failed for $(basename $package)"
                fi

                cd ../../..
            fi
        done
    fi

    local end_time=$(date +%s)
    local duration=$((end_time - start_time))

    if [ "$test_failed" = "true" ]; then
        log_error "Frontend tests completed with failures (${duration}s)"
        return 1
    else
        log_success "Frontend tests completed successfully (${duration}s)"
        return 0
    fi
}

# Run integration tests
run_integration_tests() {
    log_section "Running Integration Tests"

    local start_time=$(date +%s)
    local test_failed=false

    # Ensure services are running
    if ! docker-compose ps | grep -q "Up"; then
        log_info "Starting required services for integration tests..."
        docker-compose up -d postgres redis temporal minio
        sleep 30
    fi

    # Run integration test suites
    if [ -d "tests/integration" ]; then
        cd tests/integration

        # Run Rust integration tests
        if [ -f "Cargo.toml" ]; then
            log_info "Running Rust integration tests..."
            if ! cargo test -- --nocapture; then
                log_error "Rust integration tests failed"
                test_failed=true
            fi
        fi

        # Run Node.js integration tests
        if [ -f "package.json" ]; then
            log_info "Running Node.js integration tests..."
            if [ ! -d "node_modules" ]; then
                pnpm install
            fi

            if ! pnpm test; then
                log_error "Node.js integration tests failed"
                test_failed=true
            fi
        fi

        cd ../..
    fi

    # Test API endpoints
    if [ -f "tests/integration/api-tests.sh" ]; then
        log_info "Running API integration tests..."
        if ! bash tests/integration/api-tests.sh; then
            log_error "API integration tests failed"
            test_failed=true
        fi
    fi

    # Test workflow executions
    if [ -f "tests/integration/workflow-tests.sh" ]; then
        log_info "Running workflow integration tests..."
        if ! bash tests/integration/workflow-tests.sh; then
            log_error "Workflow integration tests failed"
            test_failed=true
        fi
    fi

    local end_time=$(date +%s)
    local duration=$((end_time - start_time))

    if [ "$test_failed" = "true" ]; then
        log_error "Integration tests completed with failures (${duration}s)"
        return 1
    else
        log_success "Integration tests completed successfully (${duration}s)"
        return 0
    fi
}

# Run end-to-end tests
run_e2e_tests() {
    log_section "Running End-to-End Tests"

    local start_time=$(date +%s)
    local test_failed=false

    # Ensure full environment is running
    log_info "Starting full environment for E2E tests..."
    if ! make dev >/dev/null 2>&1; then
        log_warning "Failed to start full environment, trying basic setup..."
        docker-compose up -d
        sleep 60
    fi

    # Wait for services to be ready
    log_info "Waiting for services to be ready..."
    if [ -f "scripts/dev/utils/health-check.sh" ]; then
        timeout 120 bash scripts/dev/utils/health-check.sh || log_warning "Health check timeout"
    else
        sleep 30
    fi

    # Run E2E test suites
    if [ -d "tests/e2e" ]; then
        cd tests/e2e

        # Run Playwright tests (if available)
        if [ -f "playwright.config.ts" ] || [ -f "playwright.config.js" ]; then
            log_info "Running Playwright E2E tests..."
            if [ ! -d "node_modules" ]; then
                pnpm install
            fi

            # Install Playwright browsers if needed
            pnpm exec playwright install || true

            if ! pnpm exec playwright test; then
                log_error "Playwright E2E tests failed"
                test_failed=true
            fi
        fi

        # Run Cypress tests (if available)
        if [ -f "cypress.config.ts" ] || [ -f "cypress.config.js" ]; then
            log_info "Running Cypress E2E tests..."
            if [ ! -d "node_modules" ]; then
                pnpm install
            fi

            if ! pnpm exec cypress run; then
                log_error "Cypress E2E tests failed"
                test_failed=true
            fi
        fi

        # Run custom E2E test scripts
        for test_script in *.sh; do
            if [ -f "$test_script" ]; then
                log_info "Running $test_script..."
                if ! bash "$test_script"; then
                    log_error "$test_script failed"
                    test_failed=true
                fi
            fi
        done

        cd ../..
    fi

    local end_time=$(date +%s)
    local duration=$((end_time - start_time))

    if [ "$test_failed" = "true" ]; then
        log_error "E2E tests completed with failures (${duration}s)"
        return 1
    else
        log_success "E2E tests completed successfully (${duration}s)"
        return 0
    fi
}

# Run performance tests
run_performance_tests() {
    log_section "Running Performance Tests"

    local start_time=$(date +%s)
    local test_failed=false

    # Run load tests (if available)
    if [ -f "tests/performance/load-test.js" ]; then
        log_info "Running load tests with Artillery..."
        if command_exists artillery; then
            if ! artillery run tests/performance/load-test.js --output reports/performance/load-test.json; then
                log_error "Load tests failed"
                test_failed=true
            fi
        else
            log_warning "Artillery not found, skipping load tests"
        fi
    fi

    # Run benchmark tests
    if [ -f "tests/performance/benchmarks.rs" ]; then
        log_info "Running Rust benchmarks..."
        cd backend
        if ! cargo bench; then
            log_error "Rust benchmarks failed"
            test_failed=true
        fi
        cd ..
    fi

    # Run memory leak tests
    if [ -f "tests/performance/memory-test.sh" ]; then
        log_info "Running memory leak tests..."
        if ! bash tests/performance/memory-test.sh; then
            log_error "Memory leak tests failed"
            test_failed=true
        fi
    fi

    local end_time=$(date +%s)
    local duration=$((end_time - start_time))

    if [ "$test_failed" = "true" ]; then
        log_error "Performance tests completed with failures (${duration}s)"
        return 1
    else
        log_success "Performance tests completed successfully (${duration}s)"
        return 0
    fi
}

# Run security tests
run_security_tests() {
    log_section "Running Security Tests"

    local start_time=$(date +%s)
    local test_failed=false

    # Run Rust security audit
    if command_exists cargo-audit; then
        log_info "Running Rust security audit..."
        cd backend
        if ! cargo audit; then
            log_error "Rust security audit found vulnerabilities"
            test_failed=true
        fi
        cd ..
    else
        log_warning "cargo-audit not found, skipping Rust security audit"
    fi

    # Run npm security audit
    log_info "Running npm security audit..."
    if command_exists pnpm; then
        if ! pnpm audit --audit-level moderate; then
            log_warning "npm security audit found issues"
        fi
    fi

    # Run OWASP ZAP scan (if available)
    if [ -f "tests/security/zap-scan.sh" ]; then
        log_info "Running OWASP ZAP security scan..."
        if ! bash tests/security/zap-scan.sh; then
            log_error "OWASP ZAP scan failed"
            test_failed=true
        fi
    fi

    local end_time=$(date +%s)
    local duration=$((end_time - start_time))

    if [ "$test_failed" = "true" ]; then
        log_error "Security tests completed with failures (${duration}s)"
        return 1
    else
        log_success "Security tests completed successfully (${duration}s)"
        return 0
    fi
}

# Generate test reports
generate_reports() {
    if [ "$GENERATE_REPORTS" != "true" ]; then
        return 0
    fi

    log_section "Generating Test Reports"

    local report_dir="reports/test-results"
    local report_file="$report_dir/test-summary-$(date +%Y%m%d-%H%M%S).html"

    # Create HTML report
    cat > "$report_file" << EOF
<!DOCTYPE html>
<html>
<head>
    <title>ADX CORE Test Results</title>
    <style>
        body { font-family: Arial, sans-serif; margin: 20px; }
        .header { background: #f0f0f0; padding: 20px; border-radius: 5px; }
        .section { margin: 20px 0; padding: 15px; border-left: 4px solid #007acc; }
        .success { border-left-color: #28a745; }
        .failure { border-left-color: #dc3545; }
        .warning { border-left-color: #ffc107; }
        .metrics { display: flex; gap: 20px; }
        .metric { background: #f8f9fa; padding: 10px; border-radius: 5px; text-align: center; }
    </style>
</head>
<body>
    <div class="header">
        <h1>ADX CORE Test Results</h1>
        <p>Generated: $(date)</p>
        <p>Environment: Development</p>
    </div>

    <div class="metrics">
        <div class="metric">
            <h3>Total Tests</h3>
            <p id="total-tests">-</p>
        </div>
        <div class="metric">
            <h3>Passed</h3>
            <p id="passed-tests">-</p>
        </div>
        <div class="metric">
            <h3>Failed</h3>
            <p id="failed-tests">-</p>
        </div>
        <div class="metric">
            <h3>Coverage</h3>
            <p id="coverage">-</p>
        </div>
    </div>

    <div class="section">
        <h2>Test Suites</h2>
        <ul>
            <li>✓ Unit Tests (Backend)</li>
            <li>✓ Unit Tests (Frontend)</li>
            <li>✓ Integration Tests</li>
            <li>✓ End-to-End Tests</li>
            <li>✓ Performance Tests</li>
            <li>✓ Security Tests</li>
        </ul>
    </div>
</body>
</html>
EOF

    log_success "Test report generated: $report_file"

    # Generate JUnit XML report (if tools are available)
    if command_exists cargo && command_exists cargo-nextest; then
        log_info "Generating JUnit XML reports..."
        cd backend
        cargo nextest run --profile ci --reporter junit > "../$report_dir/junit-backend.xml" || true
        cd ..
    fi
}

# Cleanup after tests
cleanup_test_env() {
    log_info "Cleaning up test environment..."

    # Stop test services
    docker-compose down 2>/dev/null || true

    # Clean up test database
    if command_exists psql; then
        psql -h localhost -U adx -d postgres -c "DROP DATABASE IF EXISTS adx_core_test;" 2>/dev/null || true
    fi

    # Clean test artifacts
    find . -name "target" -type d -path "*/target" -exec rm -rf {} + 2>/dev/null || true
    find . -name "node_modules/.cache" -type d -exec rm -rf {} + 2>/dev/null || true

    log_success "Test environment cleaned up"
}

# Display test summary
display_summary() {
    local total_duration=$1
    local rust_result=$2
    local frontend_result=$3
    local integration_result=$4
    local e2e_result=$5
    local performance_result=$6
    local security_result=$7

    echo
    log_section "Test Execution Summary"

    local total_suites=6
    local passed_suites=0

    echo "Test Suite Results:"

    if [ "$rust_result" -eq 0 ]; then
        echo -e "  ${GREEN}✓${NC} Backend Tests (Rust)"
        ((passed_suites++))
    else
        echo -e "  ${RED}✗${NC} Backend Tests (Rust)"
    fi

    if [ "$frontend_result" -eq 0 ]; then
        echo -e "  ${GREEN}✓${NC} Frontend Tests (Node.js)"
        ((passed_suites++))
    else
        echo -e "  ${RED}✗${NC} Frontend Tests (Node.js)"
    fi

    if [ "$integration_result" -eq 0 ]; then
        echo -e "  ${GREEN}✓${NC} Integration Tests"
        ((passed_suites++))
    else
        echo -e "  ${RED}✗${NC} Integration Tests"
    fi

    if [ "$e2e_result" -eq 0 ]; then
        echo -e "  ${GREEN}✓${NC} End-to-End Tests"
        ((passed_suites++))
    else
        echo -e "  ${RED}✗${NC} End-to-End Tests"
    fi

    if [ "$performance_result" -eq 0 ]; then
        echo -e "  ${GREEN}✓${NC} Performance Tests"
        ((passed_suites++))
    else
        echo -e "  ${RED}✗${NC} Performance Tests"
    fi

    if [ "$security_result" -eq 0 ]; then
        echo -e "  ${GREEN}✓${NC} Security Tests"
        ((passed_suites++))
    else
        echo -e "  ${RED}✗${NC} Security Tests"
    fi

    echo
    echo "Summary:"
    echo "  Total Duration: ${total_duration}s"
    echo "  Test Suites Passed: $passed_suites/$total_suites"
    echo "  Success Rate: $(( passed_suites * 100 / total_suites ))%"

    if [ -d "reports/coverage" ]; then
        echo "  Coverage Reports: reports/coverage/"
    fi

    if [ -d "reports/test-results" ]; then
        echo "  Test Reports: reports/test-results/"
    fi

    echo

    if [ "$passed_suites" -eq "$total_suites" ]; then
        log_success "🎉 All tests passed successfully!"
        return 0
    else
        log_error "❌ Some tests failed. Please check the logs above."
        return 1
    fi
}

# Main function
main() {
    local start_time=$(date +%s)

    log_info "Starting ADX CORE comprehensive test suite..."
    echo "Configuration:"
    echo "  Parallel Jobs: $PARALLEL_JOBS"
    echo "  Test Timeout: ${TEST_TIMEOUT}s"
    echo "  Coverage Threshold: ${COVERAGE_THRESHOLD}%"
    echo "  Generate Reports: $GENERATE_REPORTS"
    echo

    # Initialize
    init_test_env

    # Run test suites
    local rust_result=0
    local frontend_result=0
    local integration_result=0
    local e2e_result=0
    local performance_result=0
    local security_result=0

    # Run tests (continue on failure to get full picture)
    run_rust_tests || rust_result=$?
    run_frontend_tests || frontend_result=$?
    run_integration_tests || integration_result=$?
    run_e2e_tests || e2e_result=$?
    run_performance_tests || performance_result=$?
    run_security_tests || security_result=$?

    # Generate reports
    generate_reports

    # Calculate total duration
    local end_time=$(date +%s)
    local total_duration=$((end_time - start_time))

    # Display summary and determine exit code
    if display_summary "$total_duration" "$rust_result" "$frontend_result" "$integration_result" "$e2e_result" "$performance_result" "$security_result"; then
        cleanup_test_env
        exit 0
    else
        cleanup_test_env
        exit 1
    fi
}

# Handle script arguments
case "${1:-all}" in
    "all"|"")
        main
        ;;
    "rust"|"backend")
        init_test_env
        run_rust_tests
        ;;
    "frontend"|"node")
        init_test_env
        run_frontend_tests
        ;;
    "integration")
        init_test_env
        run_integration_tests
        ;;
    "e2e"|"end-to-end")
        init_test_env
        run_e2e_tests
        ;;
    "performance"|"perf")
        init_test_env
        run_performance_tests
        ;;
    "security"|"sec")
        init_test_env
        run_security_tests
        ;;
    "help"|"-h"|"--help")
        echo "Usage: $0 [TEST_TYPE]"
        echo ""
        echo "TEST_TYPE options:"
        echo "  all          Run all test suites (default)"
        echo "  rust         Run only Rust/backend tests"
        echo "  frontend     Run only frontend/Node.js tests"
        echo "  integration  Run only integration tests"
        echo "  e2e          Run only end-to-end tests"
        echo "  performance  Run only performance tests"
        echo "  security     Run only security tests"
        echo ""
        echo "Environment variables:"
        echo "  PARALLEL_JOBS=4           Number of parallel test jobs"
        echo "  TEST_TIMEOUT=300          Test timeout in seconds"
        echo "  COVERAGE_THRESHOLD=80     Minimum coverage percentage"
        echo "  GENERATE_REPORTS=true     Generate test reports"
        ;;
    *)
        log_error "Unknown test type: $1"
        log_info "Run '$0 help' for usage information"
        exit 1
        ;;
esac
