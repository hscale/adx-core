#!/bin/bash

# ADX CORE - Frontend Migration Status Tracker
# Usage: ./scripts/migration-status.sh [--detailed]

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
PURPLE='\033[0;35m'
CYAN='\033[0;36m'
GRAY='\033[0;37m'
NC='\033[0m' # No Color

# Symbols
CHECK="✅"
CROSS="❌"
WARN="⚠️"
INFO="ℹ️"
PROGRESS="🔄"
CLOCK="⏰"

# Configuration
MICRO_FRONTENDS=(
    "shell:3000:shell-app"
    "auth:3001:auth-micro-app"
    "tenant:3002:tenant-micro-app"
    "file:3003:file-micro-app"
    "user:3004:user-micro-app"
    "workflow:3005:workflow-micro-app"
    "dashboard:3006:dashboard-micro-app"
    "settings:3007:settings-micro-app"
)

BFF_SERVICES=(
    "auth-bff:4001:nodejs"
    "tenant-bff:4002:nodejs"
    "file-bff:4003:rust"
    "user-bff:4004:rust"
    "workflow-bff:4005:rust"
    "dashboard-bff:4006:nodejs"
    "settings-bff:4007:nodejs"
)

SHARED_PACKAGES=(
    "design-system"
    "shared-types"
    "shared-utils"
    "event-bus"
    "global-state"
    "monitoring"
)

# Function to print colored output
print_status() {
    echo -e "${GREEN}[STATUS]${NC} $1"
}

print_header() {
    echo -e "${CYAN}$1${NC}"
    echo -e "${GRAY}$(printf '=%.0s' {1..80})${NC}"
}

print_subheader() {
    echo -e "${BLUE}$1${NC}"
    echo -e "${GRAY}$(printf '-%.0s' {1..50})${NC}"
}

print_item() {
    local status=$1
    local name=$2
    local details=$3

    case $status in
        "complete")
            echo -e "${CHECK} ${GREEN}$name${NC} $details"
            ;;
        "partial")
            echo -e "${WARN} ${YELLOW}$name${NC} $details"
            ;;
        "missing")
            echo -e "${CROSS} ${RED}$name${NC} $details"
            ;;
        "progress")
            echo -e "${PROGRESS} ${BLUE}$name${NC} $details"
            ;;
        *)
            echo -e "${INFO} ${GRAY}$name${NC} $details"
            ;;
    esac
}

# Function to check if directory exists and has content
check_directory() {
    local dir=$1
    if [ -d "$dir" ] && [ "$(ls -A $dir 2>/dev/null)" ]; then
        echo "complete"
    elif [ -d "$dir" ]; then
        echo "partial"
    else
        echo "missing"
    fi
}

# Function to check if service is running
check_service_health() {
    local port=$1
    local timeout=2

    if command -v curl >/dev/null 2>&1; then
        if curl -s --max-time $timeout "http://localhost:$port/health" >/dev/null 2>&1; then
            echo "running"
        else
            echo "stopped"
        fi
    else
        # Fallback to netstat if available
        if command -v netstat >/dev/null 2>&1; then
            if netstat -ln 2>/dev/null | grep -q ":$port "; then
                echo "listening"
            else
                echo "stopped"
            fi
        else
            echo "unknown"
        fi
    fi
}

# Function to count files in directory
count_files() {
    local dir=$1
    local pattern=${2:-"*"}

    if [ -d "$dir" ]; then
        find "$dir" -name "$pattern" -type f 2>/dev/null | wc -l
    else
        echo "0"
    fi
}

# Function to check package.json dependencies
check_dependencies() {
    local package_file=$1

    if [ -f "$package_file" ]; then
        local deps=$(cat "$package_file" | grep -c '"@adx-core/' 2>/dev/null || echo "0")
        echo "$deps"
    else
        echo "0"
    fi
}

# Function to get git status for a directory
get_git_status() {
    local dir=$1

    if [ -d "$dir" ]; then
        cd "$dir"
        local modified=$(git status --porcelain 2>/dev/null | wc -l || echo "0")
        cd - >/dev/null
        echo "$modified"
    else
        echo "0"
    fi
}

# Function to check infrastructure status
check_infrastructure() {
    print_subheader "Infrastructure Status"

    # Check Docker
    if command -v docker >/dev/null 2>&1; then
        if docker info >/dev/null 2>&1; then
            print_item "complete" "Docker" "(running)"
        else
            print_item "partial" "Docker" "(installed but not running)"
        fi
    else
        print_item "missing" "Docker" "(not installed)"
    fi

    # Check Node.js
    if command -v node >/dev/null 2>&1; then
        local node_version=$(node --version)
        print_item "complete" "Node.js" "($node_version)"
    else
        print_item "missing" "Node.js" "(not installed)"
    fi

    # Check npm
    if command -v npm >/dev/null 2>&1; then
        local npm_version=$(npm --version)
        print_item "complete" "npm" "($npm_version)"
    else
        print_item "missing" "npm" "(not installed)"
    fi

    # Check Rust
    if command -v cargo >/dev/null 2>&1; then
        local rust_version=$(rustc --version | cut -d' ' -f2)
        print_item "complete" "Rust" "($rust_version)"
    else
        print_item "missing" "Rust" "(not installed - required for Rust BFF services)"
    fi

    echo
}

# Function to check shared packages
check_shared_packages() {
    print_subheader "Shared Packages"

    local total_packages=${#SHARED_PACKAGES[@]}
    local complete_packages=0

    for package in "${SHARED_PACKAGES[@]}"; do
        local dir="micro-frontends/shared/$package"
        local status=$(check_directory "$dir")
        local file_count=$(count_files "$dir" "*.ts")

        case $status in
            "complete")
                print_item "complete" "@adx-core/$package" "($file_count files)"
                complete_packages=$((complete_packages + 1))
                ;;
            "partial")
                print_item "partial" "@adx-core/$package" "(directory exists, $file_count files)"
                ;;
            "missing")
                print_item "missing" "@adx-core/$package" "(not created)"
                ;;
        esac
    done

    echo -e "${INFO} Progress: $complete_packages/$total_packages packages complete"
    echo
}

# Function to check micro-frontends
check_micro_frontends() {
    print_subheader "Micro-Frontends"

    local total_microfrontends=${#MICRO_FRONTENDS[@]}
    local complete_microfrontends=0
    local running_microfrontends=0

    for mf_config in "${MICRO_FRONTENDS[@]}"; do
        IFS=':' read -r name port dir <<< "$mf_config"
        local mf_dir="micro-frontends/$dir"
        local status=$(check_directory "$mf_dir")
        local service_status=$(check_service_health "$port")
        local component_count=$(count_files "$mf_dir/src" "*.tsx")
        local deps=$(check_dependencies "$mf_dir/package.json")

        case $status in
            "complete")
                print_item "complete" "$name micro-frontend" "(port $port, $component_count components, $deps deps)"
                complete_microfrontends=$((complete_microfrontends + 1))
                ;;
            "partial")
                print_item "partial" "$name micro-frontend" "(port $port, $component_count components)"
                ;;
            "missing")
                print_item "missing" "$name micro-frontend" "(not created)"
                ;;
        esac

        # Service status
        case $service_status in
            "running")
                print_item "complete" "  └─ Service" "(healthy on port $port)"
                running_microfrontends=$((running_microfrontends + 1))
                ;;
            "listening")
                print_item "partial" "  └─ Service" "(listening on port $port, health unknown)"
                ;;
            "stopped")
                print_item "missing" "  └─ Service" "(not running on port $port)"
                ;;
            "unknown")
                print_item "progress" "  └─ Service" "(status unknown)"
                ;;
        esac
    done

    echo -e "${INFO} Progress: $complete_microfrontends/$total_microfrontends micro-frontends complete"
    echo -e "${INFO} Running: $running_microfrontends/$total_microfrontends services active"
    echo
}

# Function to check BFF services
check_bff_services() {
    print_subheader "BFF Services"

    local total_bffs=${#BFF_SERVICES[@]}
    local complete_bffs=0
    local running_bffs=0

    for bff_config in "${BFF_SERVICES[@]}"; do
        IFS=':' read -r name port language <<< "$bff_config"
        local bff_dir="bff-services/$name"
        local status=$(check_directory "$bff_dir")
        local service_status=$(check_service_health "$port")

        case $status in
            "complete")
                if [ "$language" = "rust" ]; then
                    local file_count=$(count_files "$bff_dir/src" "*.rs")
                    print_item "complete" "$name" "($language, port $port, $file_count files)"
                else
                    local file_count=$(count_files "$bff_dir/src" "*.ts")
                    print_item "complete" "$name" "($language, port $port, $file_count files)"
                fi
                complete_bffs=$((complete_bffs + 1))
                ;;
            "partial")
                print_item "partial" "$name" "($language, port $port, directory exists)"
                ;;
            "missing")
                print_item "missing" "$name" "($language, not created)"
                ;;
        esac

        # Service status
        case $service_status in
            "running")
                print_item "complete" "  └─ Service" "(healthy on port $port)"
                running_bffs=$((running_bffs + 1))
                ;;
            "listening")
                print_item "partial" "  └─ Service" "(listening on port $port, health unknown)"
                ;;
            "stopped")
                print_item "missing" "  └─ Service" "(not running on port $port)"
                ;;
            "unknown")
                print_item "progress" "  └─ Service" "(status unknown)"
                ;;
        esac
    done

    echo -e "${INFO} Progress: $complete_bffs/$total_bffs BFF services complete"
    echo -e "${INFO} Running: $running_bffs/$total_bffs services active"
    echo
}

# Function to check legacy frontend status
check_legacy_frontend() {
    print_subheader "Legacy Frontend"

    local frontend_dir="frontend"
    local status=$(check_directory "$frontend_dir")
    local page_count=$(count_files "$frontend_dir/src/pages" "*.tsx")
    local component_count=$(count_files "$frontend_dir/src/components" "*.tsx")
    local service_status=$(check_service_health "1420")

    case $status in
        "complete")
            print_item "complete" "Legacy Frontend" "($page_count pages, $component_count components)"
            ;;
        "partial")
            print_item "partial" "Legacy Frontend" "(directory exists)"
            ;;
        "missing")
            print_item "missing" "Legacy Frontend" "(not found)"
            ;;
    esac

    case $service_status in
        "running")
            print_item "complete" "  └─ Service" "(running on port 1420)"
            ;;
        "listening")
            print_item "partial" "  └─ Service" "(listening on port 1420)"
            ;;
        "stopped")
            print_item "missing" "  └─ Service" "(not running)"
            ;;
        "unknown")
            print_item "progress" "  └─ Service" "(status unknown)"
            ;;
    esac

    echo
}

# Function to check migration scripts
check_migration_scripts() {
    print_subheader "Migration Scripts"

    local scripts=(
        "create-micro-frontend.sh"
        "create-bff-service.sh"
        "migrate-frontend-automated.sh"
        "dev-start-frontend.sh"
        "frontend-status.sh"
    )

    for script in "${scripts[@]}"; do
        local script_path="scripts/$script"
        if [ -f "$script_path" ] && [ -x "$script_path" ]; then
            print_item "complete" "$script" "(executable)"
        elif [ -f "$script_path" ]; then
            print_item "partial" "$script" "(exists but not executable)"
        else
            print_item "missing" "$script" "(not found)"
        fi
    done

    echo
}

# Function to check monitoring and observability
check_monitoring() {
    print_subheader "Monitoring & Observability"

    # Check monitoring directory
    local monitoring_dir="monitoring"
    local monitoring_status=$(check_directory "$monitoring_dir")

    case $monitoring_status in
        "complete")
            print_item "complete" "Monitoring Directory" "(configured)"
            ;;
        "partial")
            print_item "partial" "Monitoring Directory" "(exists)"
            ;;
        "missing")
            print_item "missing" "Monitoring Directory" "(not created)"
            ;;
    esac

    # Check for monitoring package in shared
    local monitoring_package="micro-frontends/shared/monitoring"
    local package_status=$(check_directory "$monitoring_package")

    case $package_status in
        "complete")
            print_item "complete" "Monitoring Package" "(available)"
            ;;
        "partial")
            print_item "partial" "Monitoring Package" "(exists)"
            ;;
        "missing")
            print_item "missing" "Monitoring Package" "(not created)"
            ;;
    esac

    echo
}

# Function to show detailed analysis
show_detailed_analysis() {
    print_header "DETAILED MIGRATION ANALYSIS"

    # Show file migration status
    print_subheader "Component Migration Status"

    local legacy_pages=(
        "auth/LoginPage.tsx"
        "auth/RegisterPage.tsx"
        "auth/ForgotPasswordPage.tsx"
        "tenants/TenantsPage.tsx"
        "files/FilesPage.tsx"
        "users/UsersPage.tsx"
        "profile/ProfilePage.tsx"
        "workflows/WorkflowsPage.tsx"
        "dashboard/DashboardPage.tsx"
        "settings/SettingsPage.tsx"
    )

    for page in "${legacy_pages[@]}"; do
        local legacy_file="frontend/src/pages/$page"
        local domain=$(echo "$page" | cut -d'/' -f1)
        local filename=$(echo "$page" | cut -d'/' -f2)

        # Map domain to micro-frontend
        case $domain in
            "auth") mf_dir="micro-frontends/auth-micro-app" ;;
            "tenants") mf_dir="micro-frontends/tenant-micro-app" ;;
            "files") mf_dir="micro-frontends/file-micro-app" ;;
            "users"|"profile") mf_dir="micro-frontends/user-micro-app" ;;
            "workflows") mf_dir="micro-frontends/workflow-micro-app" ;;
            "dashboard") mf_dir="micro-frontends/dashboard-micro-app" ;;
            "settings") mf_dir="micro-frontends/settings-micro-app" ;;
            *) mf_dir="" ;;
        esac

        if [ -f "$legacy_file" ]; then
            if [ -n "$mf_dir" ] && [ -f "$mf_dir/src/pages/$filename" ]; then
                print_item "complete" "$page" "(migrated to $mf_dir)"
            elif [ -n "$mf_dir" ] && [ -d "$mf_dir" ]; then
                print_item "partial" "$page" "(micro-frontend exists, file not migrated)"
            else
                print_item "missing" "$page" "(not migrated, target micro-frontend missing)"
            fi
        else
            print_item "missing" "$page" "(legacy file not found)"
        fi
    done

    echo

    # Show dependency analysis
    print_subheader "Dependency Analysis"

    for mf_config in "${MICRO_FRONTENDS[@]}"; do
        IFS=':' read -r name port dir <<< "$mf_config"
        local mf_dir="micro-frontends/$dir"
        local package_file="$mf_dir/package.json"

        if [ -f "$package_file" ]; then
            local shared_deps=$(grep -c '"@adx-core/' "$package_file" 2>/dev/null || echo "0")
            local total_deps=$(grep -c '"' "$package_file" | head -1)
            print_item "complete" "$name dependencies" "($shared_deps shared, $total_deps total)"
        else
            print_item "missing" "$name dependencies" "(package.json not found)"
        fi
    done

    echo

    # Show git status
    print_subheader "Git Status"

    local modified_files=$(git status --porcelain 2>/dev/null | wc -l || echo "0")
    local untracked_files=$(git status --porcelain 2>/dev/null | grep -c "^??" || echo "0")

    if [ "$modified_files" -gt 0 ]; then
        print_item "partial" "Working Directory" "($modified_files modified files, $untracked_files untracked)"
    else
        print_item "complete" "Working Directory" "(clean)"
    fi

    echo
}

# Function to show migration recommendations
show_recommendations() {
    print_header "MIGRATION RECOMMENDATIONS"

    # Check what's missing and provide recommendations
    local recommendations=()

    # Check infrastructure
    if ! command -v docker >/dev/null 2>&1; then
        recommendations+=("Install Docker for containerized development")
    fi

    if ! command -v cargo >/dev/null 2>&1; then
        recommendations+=("Install Rust for BFF services (file, user, workflow BFFs)")
    fi

    # Check shared packages
    for package in "${SHARED_PACKAGES[@]}"; do
        if [ ! -d "micro-frontends/shared/$package" ]; then
            recommendations+=("Create shared package: @adx-core/$package")
        fi
    done

    # Check micro-frontends
    for mf_config in "${MICRO_FRONTENDS[@]}"; do
        IFS=':' read -r name port dir <<< "$mf_config"
        if [ ! -d "micro-frontends/$dir" ]; then
            recommendations+=("Create micro-frontend: $name (port $port)")
        fi
    done

    # Check BFF services
    for bff_config in "${BFF_SERVICES[@]}"; do
        IFS=':' read -r name port language <<< "$bff_config"
        if [ ! -d "bff-services/$name" ]; then
            recommendations+=("Create BFF service: $name ($language, port $port)")
        fi
    done

    # Display recommendations
    if [ ${#recommendations[@]} -eq 0 ]; then
        print_item "complete" "All Components" "Migration infrastructure is complete!"
    else
        echo -e "${INFO} Next steps to complete migration:"
        echo
        local count=1
        for rec in "${recommendations[@]}"; do
            echo -e "${YELLOW}$count.${NC} $rec"
            count=$((count + 1))
        done
    fi

    echo

    # Show helpful commands
    print_subheader "Helpful Commands"
    echo -e "${CYAN}# Create all shared packages:${NC}"
    echo -e "  ./scripts/migrate-frontend-automated.sh shared"
    echo
    echo -e "${CYAN}# Create specific micro-frontend:${NC}"
    echo -e "  ./scripts/create-micro-frontend.sh auth 3001 react"
    echo
    echo -e "${CYAN}# Create BFF service:${NC}"
    echo -e "  ./scripts/create-bff-service.sh auth nodejs 4001"
    echo
    echo -e "${CYAN}# Start development environment:${NC}"
    echo -e "  ./scripts/dev-start-frontend.sh"
    echo
    echo -e "${CYAN}# Run this status check:${NC}"
    echo -e "  ./scripts/migration-status.sh"
    echo
}

# Function to calculate overall progress
calculate_progress() {
    local total_items=0
    local complete_items=0

    # Count shared packages
    total_items=$((total_items + ${#SHARED_PACKAGES[@]}))
    for package in "${SHARED_PACKAGES[@]}"; do
        if [ -d "micro-frontends/shared/$package" ] && [ "$(ls -A micro-frontends/shared/$package 2>/dev/null)" ]; then
            complete_items=$((complete_items + 1))
        fi
    done

    # Count micro-frontends
    total_items=$((total_items + ${#MICRO_FRONTENDS[@]}))
    for mf_config in "${MICRO_FRONTENDS[@]}"; do
        IFS=':' read -r name port dir <<< "$mf_config"
        if [ -d "micro-frontends/$dir" ] && [ "$(ls -A micro-frontends/$dir 2>/dev/null)" ]; then
            complete_items=$((complete_items + 1))
        fi
    done

    # Count BFF services
    total_items=$((total_items + ${#BFF_SERVICES[@]}))
    for bff_config in "${BFF_SERVICES[@]}"; do
        IFS=':' read -r name port language <<< "$bff_config"
        if [ -d "bff-services/$name" ] && [ "$(ls -A bff-services/$name 2>/dev/null)" ]; then
            complete_items=$((complete_items + 1))
        fi
    done

    local percentage=$((complete_items * 100 / total_items))

    echo -e "${PURPLE}Migration Progress: $complete_items/$total_items components ($percentage%)${NC}"

    # Progress bar
    local bar_length=50
    local filled_length=$((percentage * bar_length / 100))
    local bar=""

    for ((i=0; i<filled_length; i++)); do
        bar+="█"
    done

    for ((i=filled_length; i<bar_length; i++)); do
        bar+="░"
    done

    echo -e "${GREEN}[$bar]${NC}"
    echo
}

# Main function
main() {
    local detailed=false

    # Parse arguments
    for arg in "$@"; do
        case $arg in
            --detailed|-d)
                detailed=true
                ;;
            --help|-h)
                echo "Usage: $0 [--detailed]"
                echo "  --detailed, -d    Show detailed migration analysis"
                echo "  --help, -h        Show this help message"
                exit 0
                ;;
        esac
    done

    # Check if we're in the right directory
    if [ ! -f "package.json" ] || [ ! -d "micro-frontends" ]; then
        echo -e "${RED}Error: This script must be run from the ADX CORE project root directory${NC}"
        exit 1
    fi

    clear
    print_header "ADX CORE FRONTEND MIGRATION STATUS"

    # Show overall progress
    calculate_progress

    # Check infrastructure
    check_infrastructure

    # Check shared packages
    check_shared_packages

    # Check micro-frontends
    check_micro_frontends

    # Check BFF services
    check_bff_services

    # Check legacy frontend
    check_legacy_frontend

    # Check migration scripts
    check_migration_scripts

    # Check monitoring
    check_monitoring

    # Show detailed analysis if requested
    if [ "$detailed" = true ]; then
        show_detailed_analysis
    fi

    # Show recommendations
    show_recommendations

    print_header "STATUS CHECK COMPLETE"
    echo -e "${INFO} Run with ${CYAN}--detailed${NC} flag for more information"
    echo -e "${INFO} Last updated: $(date)"
    echo
}

# Run main function
main "$@"
