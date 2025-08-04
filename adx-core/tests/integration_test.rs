use serde_json::json;
use uuid::Uuid;

#[tokio::test]
async fn test_health_endpoints() {
    let client = reqwest::Client::new();
    
    // Test API Gateway health
    let response = client.get("http://localhost:8080/health").send().await.unwrap();
    assert_eq!(response.status(), 200);
    assert_eq!(response.text().await.unwrap(), "OK");
    
    // Test Auth Service health
    let response = client.get("http://localhost:8081/health").send().await.unwrap();
    assert_eq!(response.status(), 200);
    assert_eq!(response.text().await.unwrap(), "Auth Service OK");
    
    // Test User Service health
    let response = client.get("http://localhost:8082/health").send().await.unwrap();
    assert_eq!(response.status(), 200);
    assert_eq!(response.text().await.unwrap(), "User Service OK");
}

#[tokio::test]
async fn test_authentication_flow() {
    let client = reqwest::Client::new();
    
    // Test login
    let login_response = client
        .post("http://localhost:8081/api/v1/auth/login")
        .json(&json!({
            "email": "admin@example.com",
            "password": "password",
            "tenant_id": "550e8400-e29b-41d4-a716-446655440000"
        }))
        .send()
        .await
        .unwrap();
    
    assert_eq!(login_response.status(), 200);
    
    let login_data: serde_json::Value = login_response.json().await.unwrap();
    let access_token = login_data["data"]["access_token"].as_str().unwrap();
    
    // Test token validation
    let validation_response = client
        .post("http://localhost:8081/api/v1/auth/validate")
        .json(&json!({
            "token": access_token
        }))
        .send()
        .await
        .unwrap();
    
    assert_eq!(validation_response.status(), 200);
    
    let validation_data: serde_json::Value = validation_response.json().await.unwrap();
    assert_eq!(validation_data["data"]["valid"].as_bool().unwrap(), true);
}

#[tokio::test]
async fn test_user_management_flow() {
    let client = reqwest::Client::new();
    
    // Test listing users through API Gateway
    let response = client
        .get("http://localhost:8080/api/v1/users")
        .send()
        .await
        .unwrap();
    
    assert_eq!(response.status(), 200);
    
    let users_data: serde_json::Value = response.json().await.unwrap();
    assert!(users_data["data"].is_array());
    
    // Test creating a user through API Gateway
    let create_response = client
        .post("http://localhost:8080/api/v1/users")
        .json(&json!({
            "email": "test@example.com",
            "password": "testpassword",
            "profile": {
                "name": "Test User"
            }
        }))
        .send()
        .await
        .unwrap();
    
    assert_eq!(create_response.status(), 200);
    
    let created_user: serde_json::Value = create_response.json().await.unwrap();
    assert_eq!(created_user["data"]["email"].as_str().unwrap(), "test@example.com");
    
    let user_id = created_user["data"]["id"].as_str().unwrap();
    
    // Test getting the created user
    let get_response = client
        .get(&format!("http://localhost:8080/api/v1/users/{}", user_id))
        .send()
        .await
        .unwrap();
    
    assert_eq!(get_response.status(), 200);
    
    let user_data: serde_json::Value = get_response.json().await.unwrap();
    assert_eq!(user_data["data"]["email"].as_str().unwrap(), "test@example.com");
}

#[tokio::test]
async fn test_api_gateway_routing() {
    let client = reqwest::Client::new();
    
    // Test that API Gateway correctly routes to user service
    let response = client
        .get("http://localhost:8080/api/v1/users")
        .send()
        .await
        .unwrap();
    
    // Should get a successful response from user service
    assert!(response.status().is_success());
    
    // Test routing to auth service
    let auth_response = client
        .post("http://localhost:8080/api/v1/auth/validate")
        .json(&json!({
            "token": "invalid_token"
        }))
        .send()
        .await
        .unwrap();
    
    // Should get a response from auth service (even if token is invalid)
    assert!(auth_response.status().is_success());
}