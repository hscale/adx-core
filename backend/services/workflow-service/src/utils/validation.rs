//! ADX CORE Workflow Service - Validation Module
//!
//! This module provides comprehensive validation functions for workflow service
//! inputs, configurations, and data structures.

use crate::utils::error::{ValidationError, WorkflowError};
use chrono::{DateTime, Utc};
use regex::Regex;
use serde_json::Value;
use std::collections::HashMap;
use uuid::Uuid;

/// Result type for validation operations
pub type ValidationResult<T> = Result<T, ValidationError>;

/// Validate tenant access for a given resource
pub fn validate_tenant_access(
    resource_tenant_id: Uuid,
    user_tenant_id: Uuid,
) -> ValidationResult<()> {
    if resource_tenant_id != user_tenant_id {
        return Err(ValidationError::FieldValidation {
            field: "tenant_id".to_string(),
            reason: "Access denied: resource belongs to different tenant".to_string(),
        });
    }
    Ok(())
}

/// Validate workflow definition structure and content
pub fn validate_workflow_definition(definition: &Value) -> ValidationResult<()> {
    // Check if it's a valid JSON object
    let obj = definition
        .as_object()
        .ok_or_else(|| ValidationError::InvalidFormat {
            field: "definition".to_string(),
            reason: "Workflow definition must be a JSON object".to_string(),
        })?;

    // Validate required fields
    validate_required_field(obj, "name", "Workflow name is required")?;
    validate_required_field(obj, "version", "Workflow version is required")?;
    validate_required_field(obj, "steps", "Workflow steps are required")?;

    // Validate workflow name
    if let Some(name) = obj.get("name").and_then(|v| v.as_str()) {
        validate_workflow_name(name)?;
    }

    // Validate version format
    if let Some(version) = obj.get("version").and_then(|v| v.as_str()) {
        validate_version_format(version)?;
    }

    // Validate steps array
    if let Some(steps) = obj.get("steps").and_then(|v| v.as_array()) {
        validate_workflow_steps(steps)?;
    } else {
        return Err(ValidationError::InvalidFormat {
            field: "steps".to_string(),
            reason: "Steps must be an array".to_string(),
        });
    }

    // Validate timeout if present
    if let Some(timeout) = obj.get("timeout") {
        validate_timeout_duration(timeout)?;
    }

    // Validate retry policy if present
    if let Some(retry_policy) = obj.get("retry_policy") {
        validate_retry_policy(retry_policy)?;
    }

    Ok(())
}

/// Validate workflow name
pub fn validate_workflow_name(name: &str) -> ValidationResult<()> {
    if name.is_empty() {
        return Err(ValidationError::MissingField {
            field: "name".to_string(),
        });
    }

    if name.len() > 255 {
        return Err(ValidationError::OutOfRange {
            field: "name".to_string(),
            reason: "Name must be 255 characters or less".to_string(),
        });
    }

    // Check for valid characters (alphanumeric, hyphens, underscores)
    let name_regex = Regex::new(r"^[a-zA-Z0-9_-]+$").unwrap();
    if !name_regex.is_match(name) {
        return Err(ValidationError::InvalidFormat {
            field: "name".to_string(),
            reason: "Name can only contain alphanumeric characters, hyphens, and underscores"
                .to_string(),
        });
    }

    Ok(())
}

/// Validate version format (semantic versioning)
pub fn validate_version_format(version: &str) -> ValidationResult<()> {
    let version_regex = Regex::new(r"^\d+\.\d+\.\d+(-[a-zA-Z0-9-]+)?$").unwrap();
    if !version_regex.is_match(version) {
        return Err(ValidationError::InvalidFormat {
            field: "version".to_string(),
            reason: "Version must follow semantic versioning format (e.g., 1.0.0)".to_string(),
        });
    }
    Ok(())
}

/// Validate workflow steps
pub fn validate_workflow_steps(steps: &[Value]) -> ValidationResult<()> {
    if steps.is_empty() {
        return Err(ValidationError::FieldValidation {
            field: "steps".to_string(),
            reason: "At least one step is required".to_string(),
        });
    }

    if steps.len() > 1000 {
        return Err(ValidationError::OutOfRange {
            field: "steps".to_string(),
            reason: "Maximum 1000 steps allowed".to_string(),
        });
    }

    for (index, step) in steps.iter().enumerate() {
        validate_workflow_step(step, index)?;
    }

    Ok(())
}

/// Validate individual workflow step
fn validate_workflow_step(step: &Value, index: usize) -> ValidationResult<()> {
    let step_obj = step
        .as_object()
        .ok_or_else(|| ValidationError::InvalidFormat {
            field: format!("steps[{}]", index),
            reason: "Step must be a JSON object".to_string(),
        })?;

    // Validate required step fields
    validate_required_field(
        step_obj,
        "name",
        &format!("Step {} name is required", index),
    )?;
    validate_required_field(
        step_obj,
        "type",
        &format!("Step {} type is required", index),
    )?;

    // Validate step name
    if let Some(name) = step_obj.get("name").and_then(|v| v.as_str()) {
        validate_step_name(name, index)?;
    }

    // Validate step type
    if let Some(step_type) = step_obj.get("type").and_then(|v| v.as_str()) {
        validate_step_type(step_type, index)?;
    }

    // Validate timeout if present
    if let Some(timeout) = step_obj.get("timeout") {
        validate_timeout_duration(timeout)?;
    }

    // Validate retry policy if present
    if let Some(retry_policy) = step_obj.get("retry_policy") {
        validate_retry_policy(retry_policy)?;
    }

    Ok(())
}

/// Validate step name
fn validate_step_name(name: &str, index: usize) -> ValidationResult<()> {
    if name.is_empty() {
        return Err(ValidationError::MissingField {
            field: format!("steps[{}].name", index),
        });
    }

    if name.len() > 100 {
        return Err(ValidationError::OutOfRange {
            field: format!("steps[{}].name", index),
            reason: "Step name must be 100 characters or less".to_string(),
        });
    }

    Ok(())
}

/// Validate step type
fn validate_step_type(step_type: &str, index: usize) -> ValidationResult<()> {
    const VALID_TYPES: &[&str] = &[
        "activity",
        "decision",
        "parallel",
        "wait",
        "signal",
        "timer",
        "child_workflow",
        "human_task",
    ];

    if !VALID_TYPES.contains(&step_type) {
        return Err(ValidationError::InvalidFormat {
            field: format!("steps[{}].type", index),
            reason: format!(
                "Invalid step type '{}'. Valid types: {}",
                step_type,
                VALID_TYPES.join(", ")
            ),
        });
    }

    Ok(())
}

/// Validate timeout duration
fn validate_timeout_duration(timeout: &Value) -> ValidationResult<()> {
    match timeout {
        Value::Number(n) => {
            if let Some(seconds) = n.as_u64() {
                if seconds == 0 {
                    return Err(ValidationError::OutOfRange {
                        field: "timeout".to_string(),
                        reason: "Timeout must be greater than 0".to_string(),
                    });
                }
                if seconds > 86400 {
                    // 24 hours max
                    return Err(ValidationError::OutOfRange {
                        field: "timeout".to_string(),
                        reason: "Timeout cannot exceed 24 hours (86400 seconds)".to_string(),
                    });
                }
            } else {
                return Err(ValidationError::InvalidFormat {
                    field: "timeout".to_string(),
                    reason: "Timeout must be a positive integer".to_string(),
                });
            }
        }
        Value::String(s) => {
            validate_duration_string(s)?;
        }
        _ => {
            return Err(ValidationError::InvalidFormat {
                field: "timeout".to_string(),
                reason: "Timeout must be a number (seconds) or duration string".to_string(),
            });
        }
    }
    Ok(())
}

/// Validate duration string format (e.g., "30s", "5m", "1h")
fn validate_duration_string(duration: &str) -> ValidationResult<()> {
    let duration_regex = Regex::new(r"^\d+[smhd]$").unwrap();
    if !duration_regex.is_match(duration) {
        return Err(ValidationError::InvalidFormat {
            field: "duration".to_string(),
            reason: "Duration must be in format like '30s', '5m', '1h', '2d'".to_string(),
        });
    }
    Ok(())
}

/// Validate retry policy
fn validate_retry_policy(retry_policy: &Value) -> ValidationResult<()> {
    let policy_obj = retry_policy
        .as_object()
        .ok_or_else(|| ValidationError::InvalidFormat {
            field: "retry_policy".to_string(),
            reason: "Retry policy must be a JSON object".to_string(),
        })?;

    // Validate max_attempts
    if let Some(max_attempts) = policy_obj.get("max_attempts") {
        if let Some(attempts) = max_attempts.as_u64() {
            if attempts == 0 || attempts > 100 {
                return Err(ValidationError::OutOfRange {
                    field: "retry_policy.max_attempts".to_string(),
                    reason: "Max attempts must be between 1 and 100".to_string(),
                });
            }
        } else {
            return Err(ValidationError::InvalidFormat {
                field: "retry_policy.max_attempts".to_string(),
                reason: "Max attempts must be a positive integer".to_string(),
            });
        }
    }

    // Validate initial_interval
    if let Some(initial_interval) = policy_obj.get("initial_interval") {
        validate_timeout_duration(initial_interval)?;
    }

    // Validate backoff_coefficient
    if let Some(backoff) = policy_obj.get("backoff_coefficient") {
        if let Some(coeff) = backoff.as_f64() {
            if coeff < 1.0 || coeff > 10.0 {
                return Err(ValidationError::OutOfRange {
                    field: "retry_policy.backoff_coefficient".to_string(),
                    reason: "Backoff coefficient must be between 1.0 and 10.0".to_string(),
                });
            }
        } else {
            return Err(ValidationError::InvalidFormat {
                field: "retry_policy.backoff_coefficient".to_string(),
                reason: "Backoff coefficient must be a number".to_string(),
            });
        }
    }

    Ok(())
}

/// Validate cron expression
pub fn validate_cron_expression(cron: &str) -> ValidationResult<()> {
    if cron.is_empty() {
        return Err(ValidationError::MissingField {
            field: "cron".to_string(),
        });
    }

    // Split cron expression into parts
    let parts: Vec<&str> = cron.split_whitespace().collect();
    if parts.len() != 5 && parts.len() != 6 {
        return Err(ValidationError::InvalidFormat {
            field: "cron".to_string(),
            reason: "Cron expression must have 5 or 6 fields".to_string(),
        });
    }

    // Validate each field using basic regex patterns
    let field_patterns = vec![
        (r"^(\*|[0-5]?[0-9]|(\*\/[1-6]?[0-9]))$", "minute"), // 0-59
        (r"^(\*|[01]?[0-9]|2[0-3]|(\*\/[1-2]?[0-9]))$", "hour"), // 0-23
        (r"^(\*|[1-9]|[12][0-9]|3[01]|(\*\/[1-3]?[0-9]))$", "day"), // 1-31
        (r"^(\*|[1-9]|1[0-2]|(\*\/[1-9]|1[0-2]))$", "month"), // 1-12
        (r"^(\*|[0-6]|(\*\/[1-7]))$", "day_of_week"),        // 0-6
    ];

    for (i, (pattern, field_name)) in field_patterns.iter().enumerate() {
        if i < parts.len() {
            let regex = Regex::new(pattern).unwrap();
            if !regex.is_match(parts[i]) && !parts[i].contains(',') && !parts[i].contains('-') {
                return Err(ValidationError::InvalidFormat {
                    field: "cron".to_string(),
                    reason: format!("Invalid {} field: {}", field_name, parts[i]),
                });
            }
        }
    }

    Ok(())
}

/// Validate execution input
pub fn validate_execution_input(input: &Value) -> ValidationResult<()> {
    // Check size limits
    let input_str = serde_json::to_string(input).map_err(|e| ValidationError::InvalidFormat {
        field: "input".to_string(),
        reason: format!("Invalid JSON: {}", e),
    })?;

    if input_str.len() > 1024 * 1024 {
        // 1MB limit
        return Err(ValidationError::OutOfRange {
            field: "input".to_string(),
            reason: "Input size cannot exceed 1MB".to_string(),
        });
    }

    // Validate input structure based on type
    if let Some(obj) = input.as_object() {
        // Check for sensitive data patterns
        validate_no_sensitive_data(obj)?;
    }

    Ok(())
}

/// Validate template schema
pub fn validate_template_schema(schema: &Value) -> ValidationResult<()> {
    let schema_obj = schema
        .as_object()
        .ok_or_else(|| ValidationError::InvalidFormat {
            field: "schema".to_string(),
            reason: "Template schema must be a JSON object".to_string(),
        })?;

    // Validate required fields
    validate_required_field(schema_obj, "name", "Template name is required")?;
    validate_required_field(schema_obj, "version", "Template version is required")?;
    validate_required_field(schema_obj, "parameters", "Template parameters are required")?;
    validate_required_field(schema_obj, "workflow", "Template workflow is required")?;

    // Validate template name
    if let Some(name) = schema_obj.get("name").and_then(|v| v.as_str()) {
        validate_workflow_name(name)?;
    }

    // Validate version
    if let Some(version) = schema_obj.get("version").and_then(|v| v.as_str()) {
        validate_version_format(version)?;
    }

    // Validate parameters
    if let Some(parameters) = schema_obj.get("parameters") {
        validate_template_parameters(parameters)?;
    }

    // Validate workflow definition
    if let Some(workflow) = schema_obj.get("workflow") {
        validate_workflow_definition(workflow)?;
    }

    Ok(())
}

/// Validate template parameters
fn validate_template_parameters(parameters: &Value) -> ValidationResult<()> {
    let params_obj = parameters
        .as_object()
        .ok_or_else(|| ValidationError::InvalidFormat {
            field: "parameters".to_string(),
            reason: "Parameters must be a JSON object".to_string(),
        })?;

    if params_obj.len() > 100 {
        return Err(ValidationError::OutOfRange {
            field: "parameters".to_string(),
            reason: "Maximum 100 parameters allowed".to_string(),
        });
    }

    for (name, param) in params_obj {
        validate_template_parameter(name, param)?;
    }

    Ok(())
}

/// Validate individual template parameter
fn validate_template_parameter(name: &str, param: &Value) -> ValidationResult<()> {
    // Validate parameter name
    if name.is_empty() {
        return Err(ValidationError::MissingField {
            field: "parameter_name".to_string(),
        });
    }

    let param_obj = param
        .as_object()
        .ok_or_else(|| ValidationError::InvalidFormat {
            field: format!("parameters.{}", name),
            reason: "Parameter must be a JSON object".to_string(),
        })?;

    // Validate required parameter fields
    validate_required_field(param_obj, "type", "Parameter type is required")?;

    // Validate parameter type
    if let Some(param_type) = param_obj.get("type").and_then(|v| v.as_str()) {
        validate_parameter_type(param_type, name)?;
    }

    // Validate default value if present
    if let Some(default_value) = param_obj.get("default") {
        if let Some(param_type) = param_obj.get("type").and_then(|v| v.as_str()) {
            validate_parameter_value(default_value, param_type, name)?;
        }
    }

    Ok(())
}

/// Validate parameter type
fn validate_parameter_type(param_type: &str, param_name: &str) -> ValidationResult<()> {
    const VALID_TYPES: &[&str] = &[
        "string", "number", "integer", "boolean", "array", "object", "datetime", "uuid",
    ];

    if !VALID_TYPES.contains(&param_type) {
        return Err(ValidationError::InvalidFormat {
            field: format!("parameters.{}.type", param_name),
            reason: format!(
                "Invalid parameter type '{}'. Valid types: {}",
                param_type,
                VALID_TYPES.join(", ")
            ),
        });
    }

    Ok(())
}

/// Validate parameter value against its type
fn validate_parameter_value(
    value: &Value,
    param_type: &str,
    param_name: &str,
) -> ValidationResult<()> {
    match param_type {
        "string" => {
            if !value.is_string() {
                return Err(ValidationError::InvalidFormat {
                    field: format!("parameters.{}", param_name),
                    reason: "Value must be a string".to_string(),
                });
            }
        }
        "number" => {
            if !value.is_number() {
                return Err(ValidationError::InvalidFormat {
                    field: format!("parameters.{}", param_name),
                    reason: "Value must be a number".to_string(),
                });
            }
        }
        "integer" => {
            if !value.is_number() || value.as_f64().unwrap().fract() != 0.0 {
                return Err(ValidationError::InvalidFormat {
                    field: format!("parameters.{}", param_name),
                    reason: "Value must be an integer".to_string(),
                });
            }
        }
        "boolean" => {
            if !value.is_boolean() {
                return Err(ValidationError::InvalidFormat {
                    field: format!("parameters.{}", param_name),
                    reason: "Value must be a boolean".to_string(),
                });
            }
        }
        "array" => {
            if !value.is_array() {
                return Err(ValidationError::InvalidFormat {
                    field: format!("parameters.{}", param_name),
                    reason: "Value must be an array".to_string(),
                });
            }
        }
        "object" => {
            if !value.is_object() {
                return Err(ValidationError::InvalidFormat {
                    field: format!("parameters.{}", param_name),
                    reason: "Value must be an object".to_string(),
                });
            }
        }
        "datetime" => {
            if let Some(date_str) = value.as_str() {
                if DateTime::parse_from_rfc3339(date_str).is_err() {
                    return Err(ValidationError::InvalidFormat {
                        field: format!("parameters.{}", param_name),
                        reason: "Value must be a valid RFC3339 datetime".to_string(),
                    });
                }
            } else {
                return Err(ValidationError::InvalidFormat {
                    field: format!("parameters.{}", param_name),
                    reason: "Datetime value must be a string".to_string(),
                });
            }
        }
        "uuid" => {
            if let Some(uuid_str) = value.as_str() {
                if Uuid::parse_str(uuid_str).is_err() {
                    return Err(ValidationError::InvalidFormat {
                        field: format!("parameters.{}", param_name),
                        reason: "Value must be a valid UUID".to_string(),
                    });
                }
            } else {
                return Err(ValidationError::InvalidFormat {
                    field: format!("parameters.{}", param_name),
                    reason: "UUID value must be a string".to_string(),
                });
            }
        }
        _ => {
            return Err(ValidationError::InvalidFormat {
                field: format!("parameters.{}.type", param_name),
                reason: format!("Unknown parameter type: {}", param_type),
            });
        }
    }

    Ok(())
}

/// Validate that an object doesn't contain sensitive data
fn validate_no_sensitive_data(obj: &serde_json::Map<String, Value>) -> ValidationResult<()> {
    const SENSITIVE_PATTERNS: &[&str] = &[
        "password",
        "secret",
        "token",
        "key",
        "credential",
        "auth",
        "api_key",
        "private",
    ];

    for key in obj.keys() {
        let key_lower = key.to_lowercase();
        for pattern in SENSITIVE_PATTERNS {
            if key_lower.contains(pattern) {
                return Err(ValidationError::FieldValidation {
                    field: key.clone(),
                    reason: "Sensitive data not allowed in workflow input".to_string(),
                });
            }
        }
    }

    Ok(())
}

/// Helper function to validate required fields in JSON objects
fn validate_required_field(
    obj: &serde_json::Map<String, Value>,
    field_name: &str,
    error_message: &str,
) -> ValidationResult<()> {
    if !obj.contains_key(field_name) || obj[field_name].is_null() {
        return Err(ValidationError::MissingField {
            field: field_name.to_string(),
        });
    }
    Ok(())
}

/// Validate email format
pub fn validate_email(email: &str) -> ValidationResult<()> {
    let email_regex = Regex::new(r"^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$").unwrap();
    if !email_regex.is_match(email) {
        return Err(ValidationError::InvalidFormat {
            field: "email".to_string(),
            reason: "Invalid email format".to_string(),
        });
    }
    Ok(())
}

/// Validate URL format
pub fn validate_url(url: &str) -> ValidationResult<()> {
    if url::Url::parse(url).is_err() {
        return Err(ValidationError::InvalidFormat {
            field: "url".to_string(),
            reason: "Invalid URL format".to_string(),
        });
    }
    Ok(())
}

/// Validate UUID format
pub fn validate_uuid(uuid_str: &str) -> ValidationResult<Uuid> {
    Uuid::parse_str(uuid_str).map_err(|_| ValidationError::InvalidFormat {
        field: "uuid".to_string(),
        reason: "Invalid UUID format".to_string(),
    })
}

/// Validate JSON string
pub fn validate_json(json_str: &str) -> ValidationResult<Value> {
    serde_json::from_str(json_str).map_err(|e| ValidationError::InvalidFormat {
        field: "json".to_string(),
        reason: format!("Invalid JSON: {}", e),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_validate_workflow_name() {
        assert!(validate_workflow_name("valid-name_123").is_ok());
        assert!(validate_workflow_name("").is_err());
        assert!(validate_workflow_name("invalid name with spaces").is_err());
        assert!(validate_workflow_name("a".repeat(256).as_str()).is_err());
    }

    #[test]
    fn test_validate_version_format() {
        assert!(validate_version_format("1.0.0").is_ok());
        assert!(validate_version_format("1.2.3-beta").is_ok());
        assert!(validate_version_format("invalid").is_err());
        assert!(validate_version_format("1.0").is_err());
    }

    #[test]
    fn test_validate_cron_expression() {
        assert!(validate_cron_expression("0 0 * * *").is_ok());
        assert!(validate_cron_expression("*/5 * * * *").is_ok());
        assert!(validate_cron_expression("invalid cron").is_err());
        assert!(validate_cron_expression("").is_err());
    }

    #[test]
    fn test_validate_workflow_definition() {
        let valid_definition = json!({
            "name": "test-workflow",
            "version": "1.0.0",
            "steps": [
                {
                    "name": "step1",
                    "type": "activity"
                }
            ]
        });
        assert!(validate_workflow_definition(&valid_definition).is_ok());

        let invalid_definition = json!({
            "name": "test-workflow"
            // Missing required fields
        });
        assert!(validate_workflow_definition(&invalid_definition).is_err());
    }

    #[test]
    fn test_validate_template_schema() {
        let valid_schema = json!({
            "name": "test-template",
            "version": "1.0.0",
            "parameters": {
                "param1": {
                    "type": "string",
                    "default": "test"
                }
            },
            "workflow": {
                "name": "test-workflow",
                "version": "1.0.0",
                "steps": [
                    {
                        "name": "step1",
                        "type": "activity"
                    }
                ]
            }
        });
        assert!(validate_template_schema(&valid_schema).is_ok());
    }

    #[test]
    fn test_validate_execution_input() {
        let valid_input = json!({
            "user_id": "123",
            "action": "process"
        });
        assert!(validate_execution_input(&valid_input).is_ok());

        let invalid_input = json!({
            "password": "secret123"
        });
        assert!(validate_execution_input(&invalid_input).is_err());
    }

    #[test]
    fn test_validate_tenant_access() {
        let tenant1 = Uuid::new_v4();
        let tenant2 = Uuid::new_v4();

        assert!(validate_tenant_access(tenant1, tenant1).is_ok());
        assert!(validate_tenant_access(tenant1, tenant2).is_err());
    }

    #[test]
    fn test_validate_email() {
        assert!(validate_email("test@example.com").is_ok());
        assert!(validate_email("invalid-email").is_err());
        assert!(validate_email("").is_err());
    }

    #[test]
    fn test_validate_uuid() {
        let valid_uuid = Uuid::new_v4();
        assert!(validate_uuid(&valid_uuid.to_string()).is_ok());
        assert!(validate_uuid("invalid-uuid").is_err());
    }
}
