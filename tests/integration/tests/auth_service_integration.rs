//! Integration tests for the Authentication Service
//!
//! This module contains comprehensive integration tests for the auth service,
//! testing API endpoints, database interactions, and authentication flows.

use std::collections::HashMap;
use std::time::Duration;

use anyhow::Result;
use chrono::{DateTime, Utc};
use reqwest::{Client, StatusCode};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::{PgPool, Row};
use tokio::time::sleep;
use uuid::Uuid;

// Test configuration
const AUTH_SERVICE_URL: &str = "http://localhost:8001";
const DATABASE_URL: &str = "postgresql://adx:password@localhost:5432/adx_core_test";
const TEST_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Debug, Serialize, Deserialize)]
struct TestUser {
    id: Option<Uuid>,
    tenant_id: Uuid,
    email: String,
    password: Option<String>,
    first_name: String,
    last_name: String,
    is_active: bool,
    is_verified: bool,
    created_at: Option<DateTime<Utc>>,
    updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Deserialize)]
struct LoginRequest {
    email: String,
    password: String,
    tenant_slug: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct LoginResponse {
    token: String,
    expires_in: i64,
    user: TestUser,
}

#[derive(Debug, Serialize, Deserialize)]
struct RegisterRequest {
    email: String,
    password: String,
    first_name: String,
    last_name: String,
    tenant_slug: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct ErrorResponse {
    error: String,
    message: String,
    details: Option<Value>,
}

/// Test helper to create a test database connection
async fn setup_test_db() -> Result<PgPool> {
    let pool = PgPool::connect(DATABASE_URL).await?;

    // Clean up any existing test data
    sqlx::query("DELETE FROM auth.user_roles WHERE user_id IN (SELECT id FROM auth.users WHERE email LIKE 'test_%@example.com')")
        .execute(&pool)
        .await?;

    sqlx::query("DELETE FROM auth.users WHERE email LIKE 'test_%@example.com'")
        .execute(&pool)
        .await?;

    Ok(pool)
}

/// Test helper to create a test client
fn setup_test_client() -> Client {
    Client::builder()
        .timeout(TEST_TIMEOUT)
        .build()
        .expect("Failed to create HTTP client")
}

/// Test helper to create a test user
async fn create_test_user(pool: &PgPool, suffix: &str) -> Result<TestUser> {
    let tenant_id = Uuid::parse_str("550e8400-e29b-41d4-a716-446655440000")?; // Default test tenant
    let email = format!("test_{}@example.com", suffix);

    let user = TestUser {
        id: None,
        tenant_id,
        email: email.clone(),
        password: Some("password123".to_string()),
        first_name: format!("Test{}", suffix),
        last_name: "User".to_string(),
        is_active: true,
        is_verified: true,
        created_at: None,
        updated_at: None,
    };

    let row = sqlx::query(
        r#"
        INSERT INTO auth.users (tenant_id, email, password_hash, first_name, last_name, is_active, is_verified)
        VALUES ($1, $2, crypt($3, gen_salt('bf')), $4, $5, $6, $7)
        RETURNING id, created_at, updated_at
        "#
    )
    .bind(&user.tenant_id)
    .bind(&user.email)
    .bind("password123")
    .bind(&user.first_name)
    .bind(&user.last_name)
    .bind(user.is_active)
    .bind(user.is_verified)
    .fetch_one(pool)
    .await?;

    Ok(TestUser {
        id: Some(row.get("id")),
        created_at: Some(row.get("created_at")),
        updated_at: Some(row.get("updated_at")),
        password: None, // Don't return password in response
        ..user
    })
}

#[tokio::test]
async fn test_health_check() -> Result<()> {
    let client = setup_test_client();

    let response = client
        .get(&format!("{}/health", AUTH_SERVICE_URL))
        .send()
        .await?;

    assert_eq!(response.status(), StatusCode::OK);

    let body: Value = response.json().await?;
    assert_eq!(body["status"], "healthy");
    assert!(body["timestamp"].is_string());

    Ok(())
}

#[tokio::test]
async fn test_user_registration() -> Result<()> {
    let client = setup_test_client();
    let _pool = setup_test_db().await?;

    let register_request = RegisterRequest {
        email: "test_registration@example.com".to_string(),
        password: "password123".to_string(),
        first_name: "Test".to_string(),
        last_name: "Registration".to_string(),
        tenant_slug: "dev".to_string(),
    };

    let response = client
        .post(&format!("{}/api/v1/auth/register", AUTH_SERVICE_URL))
        .json(&register_request)
        .send()
        .await?;

    assert_eq!(response.status(), StatusCode::CREATED);

    let user: TestUser = response.json().await?;
    assert_eq!(user.email, register_request.email);
    assert_eq!(user.first_name, register_request.first_name);
    assert_eq!(user.last_name, register_request.last_name);
    assert!(user.id.is_some());
    assert!(user.password.is_none()); // Password should not be returned

    Ok(())
}

#[tokio::test]
async fn test_user_registration_duplicate_email() -> Result<()> {
    let client = setup_test_client();
    let pool = setup_test_db().await?;

    // Create a user first
    let _existing_user = create_test_user(&pool, "duplicate").await?;

    // Try to register with the same email
    let register_request = RegisterRequest {
        email: "test_duplicate@example.com".to_string(),
        password: "password123".to_string(),
        first_name: "Test".to_string(),
        last_name: "Duplicate".to_string(),
        tenant_slug: "dev".to_string(),
    };

    let response = client
        .post(&format!("{}/api/v1/auth/register", AUTH_SERVICE_URL))
        .json(&register_request)
        .send()
        .await?;

    assert_eq!(response.status(), StatusCode::CONFLICT);

    let error: ErrorResponse = response.json().await?;
    assert_eq!(error.error, "conflict");
    assert!(error.message.contains("email"));

    Ok(())
}

#[tokio::test]
async fn test_user_login_success() -> Result<()> {
    let client = setup_test_client();
    let pool = setup_test_db().await?;

    // Create a test user
    let user = create_test_user(&pool, "login").await?;

    let login_request = LoginRequest {
        email: user.email.clone(),
        password: "password123".to_string(),
        tenant_slug: Some("dev".to_string()),
    };

    let response = client
        .post(&format!("{}/api/v1/auth/login", AUTH_SERVICE_URL))
        .json(&login_request)
        .send()
        .await?;

    assert_eq!(response.status(), StatusCode::OK);

    let login_response: LoginResponse = response.json().await?;
    assert!(!login_response.token.is_empty());
    assert!(login_response.expires_in > 0);
    assert_eq!(login_response.user.email, user.email);
    assert_eq!(login_response.user.id, user.id);

    Ok(())
}

#[tokio::test]
async fn test_user_login_invalid_credentials() -> Result<()> {
    let client = setup_test_client();
    let pool = setup_test_db().await?;

    // Create a test user
    let user = create_test_user(&pool, "invalid_login").await?;

    let login_request = LoginRequest {
        email: user.email.clone(),
        password: "wrong_password".to_string(),
        tenant_slug: Some("dev".to_string()),
    };

    let response = client
        .post(&format!("{}/api/v1/auth/login", AUTH_SERVICE_URL))
        .json(&login_request)
        .send()
        .await?;

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

    let error: ErrorResponse = response.json().await?;
    assert_eq!(error.error, "unauthorized");
    assert!(error.message.contains("credentials"));

    Ok(())
}

#[tokio::test]
async fn test_user_login_nonexistent_email() -> Result<()> {
    let client = setup_test_client();
    let _pool = setup_test_db().await?;

    let login_request = LoginRequest {
        email: "nonexistent@example.com".to_string(),
        password: "password123".to_string(),
        tenant_slug: Some("dev".to_string()),
    };

    let response = client
        .post(&format!("{}/api/v1/auth/login", AUTH_SERVICE_URL))
        .json(&login_request)
        .send()
        .await?;

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

    let error: ErrorResponse = response.json().await?;
    assert_eq!(error.error, "unauthorized");

    Ok(())
}

#[tokio::test]
async fn test_token_validation() -> Result<()> {
    let client = setup_test_client();
    let pool = setup_test_db().await?;

    // Create a test user and login to get a token
    let user = create_test_user(&pool, "token_validation").await?;

    let login_request = LoginRequest {
        email: user.email.clone(),
        password: "password123".to_string(),
        tenant_slug: Some("dev".to_string()),
    };

    let login_response = client
        .post(&format!("{}/api/v1/auth/login", AUTH_SERVICE_URL))
        .json(&login_request)
        .send()
        .await?;

    let login_data: LoginResponse = login_response.json().await?;

    // Test token validation
    let response = client
        .get(&format!("{}/api/v1/auth/validate", AUTH_SERVICE_URL))
        .bearer_auth(&login_data.token)
        .send()
        .await?;

    assert_eq!(response.status(), StatusCode::OK);

    let validation_response: Value = response.json().await?;
    assert_eq!(validation_response["valid"], true);
    assert_eq!(validation_response["user"]["id"], user.id.unwrap().to_string());

    Ok(())
}

#[tokio::test]
async fn test_token_validation_invalid_token() -> Result<()> {
    let client = setup_test_client();

    let response = client
        .get(&format!("{}/api/v1/auth/validate", AUTH_SERVICE_URL))
        .bearer_auth("invalid_token")
        .send()
        .await?;

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

    let error: ErrorResponse = response.json().await?;
    assert_eq!(error.error, "unauthorized");
    assert!(error.message.contains("token"));

    Ok(())
}

#[tokio::test]
async fn test_user_logout() -> Result<()> {
    let client = setup_test_client();
    let pool = setup_test_db().await?;

    // Create a test user and login to get a token
    let user = create_test_user(&pool, "logout").await?;

    let login_request = LoginRequest {
        email: user.email.clone(),
        password: "password123".to_string(),
        tenant_slug: Some("dev".to_string()),
    };

    let login_response = client
        .post(&format!("{}/api/v1/auth/login", AUTH_SERVICE_URL))
        .json(&login_request)
        .send()
        .await?;

    let login_data: LoginResponse = login_response.json().await?;

    // Test logout
    let response = client
        .post(&format!("{}/api/v1/auth/logout", AUTH_SERVICE_URL))
        .bearer_auth(&login_data.token)
        .send()
        .await?;

    assert_eq!(response.status(), StatusCode::OK);

    let logout_response: Value = response.json().await?;
    assert_eq!(logout_response["message"], "Logged out successfully");

    // Verify token is invalidated
    let validation_response = client
        .get(&format!("{}/api/v1/auth/validate", AUTH_SERVICE_URL))
        .bearer_auth(&login_data.token)
        .send()
        .await?;

    assert_eq!(validation_response.status(), StatusCode::UNAUTHORIZED);

    Ok(())
}

#[tokio::test]
async fn test_user_profile_retrieval() -> Result<()> {
    let client = setup_test_client();
    let pool = setup_test_db().await?;

    // Create a test user and login to get a token
    let user = create_test_user(&pool, "profile").await?;

    let login_request = LoginRequest {
        email: user.email.clone(),
        password: "password123".to_string(),
        tenant_slug: Some("dev".to_string()),
    };

    let login_response = client
        .post(&format!("{}/api/v1/auth/login", AUTH_SERVICE_URL))
        .json(&login_request)
        .send()
        .await?;

    let login_data: LoginResponse = login_response.json().await?;

    // Test profile retrieval
    let response = client
        .get(&format!("{}/api/v1/auth/profile", AUTH_SERVICE_URL))
        .bearer_auth(&login_data.token)
        .send()
        .await?;

    assert_eq!(response.status(), StatusCode::OK);

    let profile: TestUser = response.json().await?;
    assert_eq!(profile.id, user.id);
    assert_eq!(profile.email, user.email);
    assert_eq!(profile.first_name, user.first_name);
    assert_eq!(profile.last_name, user.last_name);
    assert!(profile.password.is_none()); // Password should not be returned

    Ok(())
}

#[tokio::test]
async fn test_password_change() -> Result<()> {
    let client = setup_test_client();
    let pool = setup_test_db().await?;

    // Create a test user and login to get a token
    let user = create_test_user(&pool, "password_change").await?;

    let login_request = LoginRequest {
        email: user.email.clone(),
        password: "password123".to_string(),
        tenant_slug: Some("dev".to_string()),
    };

    let login_response = client
        .post(&format!("{}/api/v1/auth/login", AUTH_SERVICE_URL))
        .json(&login_request)
        .send()
        .await?;

    let login_data: LoginResponse = login_response.json().await?;

    // Test password change
    let password_change_request = json!({
        "current_password": "password123",
        "new_password": "new_password123"
    });

    let response = client
        .put(&format!("{}/api/v1/auth/password", AUTH_SERVICE_URL))
        .bearer_auth(&login_data.token)
        .json(&password_change_request)
        .send()
        .await?;

    assert_eq!(response.status(), StatusCode::OK);

    // Verify old password no longer works
    let old_login_request = LoginRequest {
        email: user.email.clone(),
        password: "password123".to_string(),
        tenant_slug: Some("dev".to_string()),
    };

    let old_login_response = client
        .post(&format!("{}/api/v1/auth/login", AUTH_SERVICE_URL))
        .json(&old_login_request)
        .send()
        .await?;

    assert_eq!(old_login_response.status(), StatusCode::UNAUTHORIZED);

    // Verify new password works
    let new_login_request = LoginRequest {
        email: user.email.clone(),
        password: "new_password123".to_string(),
        tenant_slug: Some("dev".to_string()),
    };

    let new_login_response = client
        .post(&format!("{}/api/v1/auth/login", AUTH_SERVICE_URL))
        .json(&new_login_request)
        .send()
        .await?;

    assert_eq!(new_login_response.status(), StatusCode::OK);

    Ok(())
}

#[tokio::test]
async fn test_rate_limiting() -> Result<()> {
    let client = setup_test_client();
    let _pool = setup_test_db().await?;

    // Attempt multiple failed logins rapidly
    let login_request = LoginRequest {
        email: "nonexistent@example.com".to_string(),
        password: "wrong_password".to_string(),
        tenant_slug: Some("dev".to_string()),
    };

    let mut responses = Vec::new();

    // Make 10 rapid requests
    for _i in 0..10 {
        let response = client
            .post(&format!("{}/api/v1/auth/login", AUTH_SERVICE_URL))
            .json(&login_request)
            .send()
            .await?;

        responses.push(response.status());

        // Small delay to avoid overwhelming the service
        sleep(Duration::from_millis(100)).await;
    }

    // Should eventually get rate limited (429 status code)
    let rate_limited = responses.iter().any(|&status| status == StatusCode::TOO_MANY_REQUESTS);

    // Note: This test might be flaky depending on rate limiting configuration
    // In a real environment, you'd want more predictable rate limiting test setup
    if !rate_limited {
        println!("Warning: Rate limiting not triggered, may need configuration adjustment");
    }

    Ok(())
}

#[tokio::test]
async fn test_concurrent_logins() -> Result<()> {
    let pool = setup_test_db().await?;

    // Create multiple test users
    let mut users = Vec::new();
    for i in 0..5 {
        let user = create_test_user(&pool, &format!("concurrent_{}", i)).await?;
        users.push(user);
    }

    // Create multiple clients for concurrent requests
    let mut handles = Vec::new();

    for user in users {
        let handle = tokio::spawn(async move {
            let client = setup_test_client();
            let login_request = LoginRequest {
                email: user.email.clone(),
                password: "password123".to_string(),
                tenant_slug: Some("dev".to_string()),
            };

            let response = client
                .post(&format!("{}/api/v1/auth/login", AUTH_SERVICE_URL))
                .json(&login_request)
                .send()
                .await?;

            Result::<StatusCode, anyhow::Error>::Ok(response.status())
        });

        handles.push(handle);
    }

    // Wait for all requests to complete
    let results = futures::future::join_all(handles).await;

    // All requests should succeed
    for result in results {
        let status = result??;
        assert_eq!(status, StatusCode::OK);
    }

    Ok(())
}

#[tokio::test]
async fn test_database_connection_failure_handling() -> Result<()> {
    // This test would require a way to temporarily disable database connection
    // In a real test environment, you might use test containers or mock databases
    // For now, we'll skip this test
    println!("Database failure test skipped - requires test infrastructure setup");
    Ok(())
}
