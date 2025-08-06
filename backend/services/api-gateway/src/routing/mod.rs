//! ADX CORE - API Gateway Routing Module
//!
//! Core routing functionality including route registry, service discovery,
//! and request matching for the API Gateway.

use anyhow::Result;
use dashmap::DashMap;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::SystemTime;
use uuid::Uuid;

pub mod discovery;
pub mod matcher;
pub mod registry;

pub use discovery::ServiceDiscovery;
pub use matcher::RouteMatcher;
pub use registry::ServiceRegistry;

use crate::config::Config;

/// Route definition for mapping requests to backend services
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Route {
    /// Unique route identifier
    pub id: String,
    /// Route name for identification
    pub name: String,
    /// Path pattern to match (supports regex and glob patterns)
    pub path_pattern: String,
    /// HTTP methods this route handles (GET, POST, etc.)
    pub methods: Vec<String>,
    /// Target service name
    pub service_name: String,
    /// Target service endpoints
    pub endpoints: Vec<ServiceEndpoint>,
    /// Route priority (higher numbers have higher priority)
    pub priority: i32,
    /// Whether the route is enabled
    pub enabled: bool,
    /// Route-specific configuration
    pub config: RouteConfig,
    /// Route metadata
    pub metadata: HashMap<String, String>,
    /// When the route was created
    pub created_at: SystemTime,
    /// When the route was last updated
    pub updated_at: SystemTime,
}

/// Service endpoint definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceEndpoint {
    /// Endpoint identifier
    pub id: String,
    /// Host address
    pub host: String,
    /// Port number
    pub port: u16,
    /// Protocol (http, https, ws, wss)
    pub protocol: String,
    /// Endpoint weight for load balancing
    pub weight: u32,
    /// Whether the endpoint is healthy
    pub healthy: bool,
    /// Health check configuration
    pub health_check: Option<HealthCheckConfig>,
    /// Endpoint-specific metadata
    pub metadata: HashMap<String, String>,
}

/// Health check configuration for endpoints
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthCheckConfig {
    /// Health check path
    pub path: String,
    /// Check interval in seconds
    pub interval_seconds: u64,
    /// Request timeout in seconds
    pub timeout_seconds: u64,
    /// Number of consecutive failures before marking unhealthy
    pub unhealthy_threshold: u32,
    /// Number of consecutive successes before marking healthy
    pub healthy_threshold: u32,
    /// Expected HTTP status codes for healthy responses
    pub expected_status_codes: Vec<u16>,
    /// Expected response body content (optional)
    pub expected_body: Option<String>,
}

/// Route-specific configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouteConfig {
    /// Request timeout in seconds
    pub timeout_seconds: Option<u64>,
    /// Maximum retries for failed requests
    pub max_retries: Option<u32>,
    /// Load balancing algorithm for this route
    pub load_balancing_algorithm: Option<String>,
    /// Rate limiting configuration
    pub rate_limiting: Option<RouteRateLimiting>,
    /// Authentication requirements
    pub auth_required: bool,
    /// Required permissions
    pub required_permissions: Vec<String>,
    /// CORS configuration
    pub cors: Option<CorsConfig>,
    /// Caching configuration
    pub caching: Option<CacheConfig>,
    /// Request/response transformation rules
    pub transformations: Option<TransformationConfig>,
    /// Circuit breaker configuration
    pub circuit_breaker: Option<CircuitBreakerConfig>,
}

/// Rate limiting configuration for routes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouteRateLimiting {
    /// Requests per second limit
    pub requests_per_second: u32,
    /// Burst allowance
    pub burst_size: u32,
    /// Rate limiting key (ip, user, custom)
    pub key_type: String,
    /// Custom key expression for rate limiting
    pub custom_key: Option<String>,
}

/// CORS configuration for routes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorsConfig {
    /// Allowed origins
    pub allowed_origins: Vec<String>,
    /// Allowed methods
    pub allowed_methods: Vec<String>,
    /// Allowed headers
    pub allowed_headers: Vec<String>,
    /// Exposed headers
    pub exposed_headers: Vec<String>,
    /// Whether credentials are allowed
    pub allow_credentials: bool,
    /// Max age for preflight requests
    pub max_age_seconds: Option<u64>,
}

/// Cache configuration for routes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheConfig {
    /// Whether caching is enabled
    pub enabled: bool,
    /// Cache TTL in seconds
    pub ttl_seconds: u64,
    /// Cache key template
    pub key_template: String,
    /// Whether to vary cache by headers
    pub vary_by_headers: Vec<String>,
    /// Whether to vary cache by query parameters
    pub vary_by_query_params: Vec<String>,
}

/// Request/response transformation configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransformationConfig {
    /// Request transformations
    pub request: Option<RequestTransformation>,
    /// Response transformations
    pub response: Option<ResponseTransformation>,
}

/// Request transformation rules
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequestTransformation {
    /// Headers to add
    pub add_headers: HashMap<String, String>,
    /// Headers to remove
    pub remove_headers: Vec<String>,
    /// Path rewrite rules
    pub path_rewrites: Vec<PathRewrite>,
    /// Query parameter modifications
    pub query_params: Option<QueryParamTransformation>,
}

/// Response transformation rules
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResponseTransformation {
    /// Headers to add
    pub add_headers: HashMap<String, String>,
    /// Headers to remove
    pub remove_headers: Vec<String>,
    /// Status code mappings
    pub status_code_mappings: HashMap<u16, u16>,
    /// Body transformation rules
    pub body_transformations: Vec<BodyTransformation>,
}

/// Path rewrite rule
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PathRewrite {
    /// Pattern to match
    pub pattern: String,
    /// Replacement string
    pub replacement: String,
    /// Whether the pattern is a regex
    pub is_regex: bool,
}

/// Query parameter transformation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryParamTransformation {
    /// Parameters to add
    pub add: HashMap<String, String>,
    /// Parameters to remove
    pub remove: Vec<String>,
    /// Parameter name mappings
    pub rename: HashMap<String, String>,
}

/// Body transformation rule
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BodyTransformation {
    /// Content type this transformation applies to
    pub content_type: String,
    /// Transformation type (replace, prepend, append, template)
    pub transformation_type: String,
    /// Transformation template or pattern
    pub template: String,
    /// Whether to use regex for replacements
    pub use_regex: bool,
}

/// Circuit breaker configuration for routes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CircuitBreakerConfig {
    /// Whether circuit breaker is enabled for this route
    pub enabled: bool,
    /// Failure threshold percentage
    pub failure_threshold: f64,
    /// Minimum requests before circuit can trip
    pub minimum_requests: u32,
    /// Recovery timeout in seconds
    pub recovery_timeout_seconds: u64,
}

/// Route registry for managing and matching routes
pub struct RouteRegistry {
    /// Configuration reference
    config: Arc<Config>,
    /// Routes indexed by service name
    routes_by_service: DashMap<String, Vec<Route>>,
    /// All routes for pattern matching
    all_routes: DashMap<String, Route>,
    /// Compiled regex patterns for efficient matching
    compiled_patterns: DashMap<String, Regex>,
    /// Route matcher instance
    matcher: RouteMatcher,
}

impl RouteRegistry {
    /// Create a new route registry
    pub async fn new(config: Arc<Config>) -> Result<Self> {
        let matcher = RouteMatcher::new();

        Ok(RouteRegistry {
            config,
            routes_by_service: DashMap::new(),
            all_routes: DashMap::new(),
            compiled_patterns: DashMap::new(),
            matcher,
        })
    }

    /// Add a new route to the registry
    pub async fn add_route(&self, route: Route) -> Result<()> {
        // Compile and cache the regex pattern if needed
        if route.path_pattern.contains('*') || route.path_pattern.contains('^') {
            let regex = Regex::new(&route.path_pattern)?;
            self.compiled_patterns.insert(route.id.clone(), regex);
        }

        // Add to service-specific routes
        self.routes_by_service
            .entry(route.service_name.clone())
            .or_insert_with(Vec::new)
            .push(route.clone());

        // Add to all routes
        self.all_routes.insert(route.id.clone(), route);

        Ok(())
    }

    /// Remove a route from the registry
    pub async fn remove_route(&self, route_id: &str) -> Result<()> {
        if let Some((_, route)) = self.all_routes.remove(route_id) {
            // Remove from service-specific routes
            if let Some(mut routes) = self.routes_by_service.get_mut(&route.service_name) {
                routes.retain(|r| r.id != route_id);
            }

            // Remove compiled pattern
            self.compiled_patterns.remove(route_id);
        }

        Ok(())
    }

    /// Find matching route for a request
    pub async fn find_route(&self, path: &str, method: &str) -> Option<Route> {
        let mut best_match: Option<(Route, i32)> = None;

        // Iterate through all routes to find the best match
        for route_ref in self.all_routes.iter() {
            let route = route_ref.value();

            // Skip disabled routes
            if !route.enabled {
                continue;
            }

            // Check if method matches
            if !route.methods.is_empty() && !route.methods.contains(&method.to_uppercase()) {
                continue;
            }

            // Check if path matches
            let matches = if let Some(regex) = self.compiled_patterns.get(&route.id) {
                regex.is_match(path)
            } else {
                self.matcher.matches_pattern(&route.path_pattern, path)
            };

            if matches {
                // Use priority to determine best match
                if let Some((_, current_priority)) = &best_match {
                    if route.priority > *current_priority {
                        best_match = Some((route.clone(), route.priority));
                    }
                } else {
                    best_match = Some((route.clone(), route.priority));
                }
            }
        }

        best_match.map(|(route, _)| route)
    }

    /// Get all routes for a service
    pub async fn get_routes_for_service(&self, service_name: &str) -> Vec<Route> {
        self.routes_by_service
            .get(service_name)
            .map(|routes| routes.clone())
            .unwrap_or_default()
    }

    /// Get all routes
    pub async fn get_all_routes(&self) -> Vec<Route> {
        self.all_routes
            .iter()
            .map(|entry| entry.value().clone())
            .collect()
    }

    /// Update route configuration
    pub async fn update_route(&self, route_id: &str, updated_route: Route) -> Result<()> {
        if let Some(mut route_ref) = self.all_routes.get_mut(route_id) {
            let old_service_name = route_ref.service_name.clone();
            *route_ref = updated_route.clone();

            // Update service-specific routes if service name changed
            if old_service_name != updated_route.service_name {
                // Remove from old service
                if let Some(mut old_routes) = self.routes_by_service.get_mut(&old_service_name) {
                    old_routes.retain(|r| r.id != route_id);
                }

                // Add to new service
                self.routes_by_service
                    .entry(updated_route.service_name.clone())
                    .or_insert_with(Vec::new)
                    .push(updated_route.clone());
            } else {
                // Update in place
                if let Some(mut routes) = self.routes_by_service.get_mut(&updated_route.service_name) {
                    if let Some(route) = routes.iter_mut().find(|r| r.id == route_id) {
                        *route = updated_route.clone();
                    }
                }
            }

            // Update compiled pattern if needed
            if updated_route.path_pattern.contains('*') || updated_route.path_pattern.contains('^') {
                let regex = Regex::new(&updated_route.path_pattern)?;
                self.compiled_patterns.insert(route_id.to_string(), regex);
            }
        }

        Ok(())
    }

    /// Check if registry is ready (has routes loaded)
    pub async fn is_ready(&self) -> bool {
        !self.all_routes.is_empty()
    }

    /// Get registry statistics
    pub async fn get_stats(&self) -> RouteRegistryStats {
        let total_routes = self.all_routes.len();
        let enabled_routes = self.all_routes
            .iter()
            .filter(|entry| entry.value().enabled)
            .count();
        let services_count = self.routes_by_service.len();

        RouteRegistryStats {
            total_routes,
            enabled_routes,
            disabled_routes: total_routes - enabled_routes,
            services_count,
            compiled_patterns_count: self.compiled_patterns.len(),
        }
    }

    /// Load routes from configuration
    pub async fn load_routes_from_config(&self) -> Result<()> {
        // This would typically load routes from a configuration file,
        // database, or service discovery system

        // For now, we'll add some default routes based on the ADX services
        let default_routes = vec![
            Route {
                id: "auth-service".to_string(),
                name: "Authentication Service".to_string(),
                path_pattern: "/api/v1/auth/*".to_string(),
                methods: vec!["GET".to_string(), "POST".to_string(), "PUT".to_string(), "DELETE".to_string()],
                service_name: "auth-service".to_string(),
                endpoints: vec![
                    ServiceEndpoint {
                        id: "auth-1".to_string(),
                        host: "auth-service".to_string(),
                        port: 8080,
                        protocol: "http".to_string(),
                        weight: 100,
                        healthy: true,
                        health_check: Some(HealthCheckConfig {
                            path: "/health".to_string(),
                            interval_seconds: 30,
                            timeout_seconds: 5,
                            unhealthy_threshold: 3,
                            healthy_threshold: 2,
                            expected_status_codes: vec![200],
                            expected_body: None,
                        }),
                        metadata: HashMap::new(),
                    }
                ],
                priority: 100,
                enabled: true,
                config: RouteConfig {
                    timeout_seconds: Some(30),
                    max_retries: Some(3),
                    load_balancing_algorithm: Some("round_robin".to_string()),
                    rate_limiting: Some(RouteRateLimiting {
                        requests_per_second: 100,
                        burst_size: 20,
                        key_type: "ip".to_string(),
                        custom_key: None,
                    }),
                    auth_required: false, // Auth service itself doesn't require auth
                    required_permissions: vec![],
                    cors: None,
                    caching: None,
                    transformations: None,
                    circuit_breaker: Some(CircuitBreakerConfig {
                        enabled: true,
                        failure_threshold: 50.0,
                        minimum_requests: 10,
                        recovery_timeout_seconds: 60,
                    }),
                },
                metadata: HashMap::new(),
                created_at: SystemTime::now(),
                updated_at: SystemTime::now(),
            },
            Route {
                id: "tenant-service".to_string(),
                name: "Tenant Management Service".to_string(),
                path_pattern: "/api/v1/tenants/*".to_string(),
                methods: vec!["GET".to_string(), "POST".to_string(), "PUT".to_string(), "DELETE".to_string()],
                service_name: "tenant-service".to_string(),
                endpoints: vec![
                    ServiceEndpoint {
                        id: "tenant-1".to_string(),
                        host: "tenant-service".to_string(),
                        port: 8080,
                        protocol: "http".to_string(),
                        weight: 100,
                        healthy: true,
                        health_check: Some(HealthCheckConfig {
                            path: "/health".to_string(),
                            interval_seconds: 30,
                            timeout_seconds: 5,
                            unhealthy_threshold: 3,
                            healthy_threshold: 2,
                            expected_status_codes: vec![200],
                            expected_body: None,
                        }),
                        metadata: HashMap::new(),
                    }
                ],
                priority: 100,
                enabled: true,
                config: RouteConfig {
                    timeout_seconds: Some(60),
                    max_retries: Some(3),
                    load_balancing_algorithm: Some("round_robin".to_string()),
                    rate_limiting: Some(RouteRateLimiting {
                        requests_per_second: 50,
                        burst_size: 10,
                        key_type: "user".to_string(),
                        custom_key: None,
                    }),
                    auth_required: true,
                    required_permissions: vec!["tenant:read".to_string(), "tenant:write".to_string()],
                    cors: None,
                    caching: None,
                    transformations: None,
                    circuit_breaker: Some(CircuitBreakerConfig {
                        enabled: true,
                        failure_threshold: 50.0,
                        minimum_requests: 10,
                        recovery_timeout_seconds: 60,
                    }),
                },
                metadata: HashMap::new(),
                created_at: SystemTime::now(),
                updated_at: SystemTime::now(),
            },
            Route {
                id: "workflow-service".to_string(),
                name: "Workflow Service".to_string(),
                path_pattern: "/api/v1/workflows/*".to_string(),
                methods: vec!["GET".to_string(), "POST".to_string(), "PUT".to_string(), "DELETE".to_string()],
                service_name: "workflow-service".to_string(),
                endpoints: vec![
                    ServiceEndpoint {
                        id: "workflow-1".to_string(),
                        host: "workflow-service".to_string(),
                        port: 8080,
                        protocol: "http".to_string(),
                        weight: 100,
                        healthy: true,
                        health_check: Some(HealthCheckConfig {
                            path: "/health".to_string(),
                            interval_seconds: 30,
                            timeout_seconds: 5,
                            unhealthy_threshold: 3,
                            healthy_threshold: 2,
                            expected_status_codes: vec![200],
                            expected_body: None,
                        }),
                        metadata: HashMap::new(),
                    }
                ],
                priority: 100,
                enabled: true,
                config: RouteConfig {
                    timeout_seconds: Some(120),
                    max_retries: Some(2),
                    load_balancing_algorithm: Some("round_robin".to_string()),
                    rate_limiting: Some(RouteRateLimiting {
                        requests_per_second: 30,
                        burst_size: 5,
                        key_type: "user".to_string(),
                        custom_key: None,
                    }),
                    auth_required: true,
                    required_permissions: vec!["workflow:read".to_string(), "workflow:write".to_string()],
                    cors: None,
                    caching: None,
                    transformations: None,
                    circuit_breaker: Some(CircuitBreakerConfig {
                        enabled: true,
                        failure_threshold: 60.0,
                        minimum_requests: 5,
                        recovery_timeout_seconds: 120,
                    }),
                },
                metadata: HashMap::new(),
                created_at: SystemTime::now(),
                updated_at: SystemTime::now(),
            },
            Route {
                id: "file-service".to_string(),
                name: "File Management Service".to_string(),
                path_pattern: "/api/v1/files/*".to_string(),
                methods: vec!["GET".to_string(), "POST".to_string(), "PUT".to_string(), "DELETE".to_string()],
                service_name: "file-service".to_string(),
                endpoints: vec![
                    ServiceEndpoint {
                        id: "file-1".to_string(),
                        host: "file-service".to_string(),
                        port: 8080,
                        protocol: "http".to_string(),
                        weight: 100,
                        healthy: true,
                        health_check: Some(HealthCheckConfig {
                            path: "/health".to_string(),
                            interval_seconds: 30,
                            timeout_seconds: 5,
                            unhealthy_threshold: 3,
                            healthy_threshold: 2,
                            expected_status_codes: vec![200],
                            expected_body: None,
                        }),
                        metadata: HashMap::new(),
                    }
                ],
                priority: 100,
                enabled: true,
                config: RouteConfig {
                    timeout_seconds: Some(300), // Longer timeout for file operations
                    max_retries: Some(1), // Fewer retries for file operations
                    load_balancing_algorithm: Some("round_robin".to_string()),
                    rate_limiting: Some(RouteRateLimiting {
                        requests_per_second: 20,
                        burst_size: 5,
                        key_type: "user".to_string(),
                        custom_key: None,
                    }),
                    auth_required: true,
                    required_permissions: vec!["file:read".to_string(), "file:write".to_string()],
                    cors: None,
                    caching: None,
                    transformations: None,
                    circuit_breaker: Some(CircuitBreakerConfig {
                        enabled: true,
                        failure_threshold: 40.0,
                        minimum_requests: 5,
                        recovery_timeout_seconds: 180,
                    }),
                },
                metadata: HashMap::new(),
                created_at: SystemTime::now(),
                updated_at: SystemTime::now(),
            },
        ];

        // Add all default routes
        for route in default_routes {
            self.add_route(route).await?;
        }

        Ok(())
    }
}

/// Route registry statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouteRegistryStats {
    pub total_routes: usize,
    pub enabled_routes: usize,
    pub disabled_routes: usize,
    pub services_count: usize,
    pub compiled_patterns_count: usize,
}

/// Route matching result
#[derive(Debug, Clone)]
pub struct RouteMatch {
    pub route: Route,
    pub path_params: HashMap<String, String>,
    pub endpoint: ServiceEndpoint,
}
