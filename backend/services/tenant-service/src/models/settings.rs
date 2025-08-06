//! ADX CORE - Settings Model
//!
//! Tenant and system configuration management with hierarchical settings

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use std::collections::HashMap;
use uuid::Uuid;
use validator::Validate;

use crate::models::{EntityMetadata, Model, TenantScoped};
use crate::{impl_model, impl_tenant_scoped};

/// Setting scope enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "setting_scope", rename_all = "lowercase")]
pub enum SettingScope {
    /// System-wide settings
    System,
    /// Tenant-specific settings
    Tenant,
    /// User-specific settings
    User,
    /// Application-specific settings
    Application,
    /// Feature-specific settings
    Feature,
    /// Environment-specific settings
    Environment,
}

impl Default for SettingScope {
    fn default() -> Self {
        Self::System
    }
}

/// Setting data type enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "setting_type", rename_all = "lowercase")]
pub enum SettingType {
    String,
    Integer,
    Float,
    Boolean,
    Json,
    Array,
    Url,
    Email,
    Color,
    File,
    Enum,
    Secret,
}

impl Default for SettingType {
    fn default() -> Self {
        Self::String
    }
}

/// Setting visibility level
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "setting_visibility", rename_all = "lowercase")]
pub enum SettingVisibility {
    /// Public settings visible to all users
    Public,
    /// Protected settings visible to administrators
    Protected,
    /// Private settings visible only to system
    Private,
    /// Secret settings (never returned in API)
    Secret,
}

impl Default for SettingVisibility {
    fn default() -> Self {
        Self::Public
    }
}

/// Core setting entity
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Setting {
    #[serde(flatten)]
    pub metadata: EntityMetadata,

    /// Setting scope
    #[sqlx(rename = "scope")]
    pub scope: SettingScope,

    /// Tenant ID (for tenant-scoped settings)
    #[sqlx(rename = "tenant_id")]
    pub tenant_id: Option<Uuid>,

    /// User ID (for user-scoped settings)
    #[sqlx(rename = "user_id")]
    pub user_id: Option<Uuid>,

    /// Setting key (hierarchical dot notation)
    #[sqlx(rename = "key")]
    pub key: String,

    /// Setting value (JSON)
    #[sqlx(rename = "value", try_from = "sqlx::types::Json<serde_json::Value>")]
    pub value: serde_json::Value,

    /// Default value (JSON)
    #[sqlx(
        rename = "default_value",
        try_from = "Option<sqlx::types::Json<serde_json::Value>>"
    )]
    pub default_value: Option<serde_json::Value>,

    /// Setting data type
    #[sqlx(rename = "setting_type")]
    pub setting_type: SettingType,

    /// Setting visibility level
    #[sqlx(rename = "visibility")]
    pub visibility: SettingVisibility,

    /// Setting description
    #[sqlx(rename = "description")]
    pub description: Option<String>,

    /// Setting category/group
    #[sqlx(rename = "category")]
    pub category: Option<String>,

    /// Whether setting is required
    #[sqlx(rename = "required")]
    pub required: bool,

    /// Whether setting is read-only
    #[sqlx(rename = "readonly")]
    pub readonly: bool,

    /// Whether setting is deprecated
    #[sqlx(rename = "deprecated")]
    pub deprecated: bool,

    /// Validation rules (JSON)
    #[sqlx(
        rename = "validation_rules",
        try_from = "Option<sqlx::types::Json<ValidationRules>>"
    )]
    pub validation_rules: Option<ValidationRules>,

    /// Possible values for enum types
    #[sqlx(
        rename = "enum_values",
        try_from = "Option<sqlx::types::Json<Vec<EnumValue>>>"
    )]
    pub enum_values: Option<Vec<EnumValue>>,

    /// Setting tags for categorization
    #[sqlx(rename = "tags", try_from = "Option<sqlx::types::Json<Vec<String>>>")]
    pub tags: Option<Vec<String>>,

    /// Setting order for UI display
    #[sqlx(rename = "display_order")]
    pub display_order: i32,

    /// Whether setting is sensitive (should be encrypted)
    #[sqlx(rename = "sensitive")]
    pub sensitive: bool,

    /// Whether setting is encrypted
    #[sqlx(rename = "encrypted")]
    pub encrypted: bool,

    /// Who can modify this setting
    #[sqlx(rename = "modifiable_by")]
    pub modifiable_by: Option<String>,

    /// Minimum required role to modify
    #[sqlx(rename = "min_role_level")]
    pub min_role_level: Option<i32>,

    /// Setting inheritance behavior
    #[sqlx(rename = "inheritable")]
    pub inheritable: bool,

    /// Parent setting key (for inheritance)
    #[sqlx(rename = "parent_key")]
    pub parent_key: Option<String>,

    /// When setting was last validated
    #[sqlx(rename = "last_validated_at")]
    pub last_validated_at: Option<DateTime<Utc>>,

    /// Whether setting is valid
    #[sqlx(rename = "is_valid")]
    pub is_valid: bool,

    /// Validation error message
    #[sqlx(rename = "validation_error")]
    pub validation_error: Option<String>,

    /// Setting expiration date
    #[sqlx(rename = "expires_at")]
    pub expires_at: Option<DateTime<Utc>>,

    /// Whether setting is active
    #[sqlx(rename = "is_active")]
    pub is_active: bool,

    /// Who last modified this setting
    #[sqlx(rename = "modified_by")]
    pub modified_by: Option<Uuid>,

    /// Modification reason/notes
    #[sqlx(rename = "modification_notes")]
    pub modification_notes: Option<String>,

    /// Setting metadata (JSON)
    #[sqlx(
        rename = "metadata_json",
        try_from = "Option<sqlx::types::Json<HashMap<String, serde_json::Value>>>"
    )]
    pub metadata_json: Option<HashMap<String, serde_json::Value>>,
}

impl_model!(Setting, Uuid);

impl TenantScoped for Setting {
    fn tenant_id(&self) -> &Uuid {
        self.tenant_id.as_ref().unwrap_or(&Uuid::nil())
    }
}

impl Setting {
    pub fn is_tenant_scoped(&self) -> bool {
        matches!(self.scope, SettingScope::Tenant) && self.tenant_id.is_some()
    }

    pub fn is_user_scoped(&self) -> bool {
        matches!(self.scope, SettingScope::User) && self.user_id.is_some()
    }

    pub fn is_system_scoped(&self) -> bool {
        matches!(self.scope, SettingScope::System)
    }

    pub fn is_secret(&self) -> bool {
        matches!(self.visibility, SettingVisibility::Secret) || self.sensitive
    }

    pub fn is_expired(&self) -> bool {
        self.expires_at.map_or(false, |exp| exp <= Utc::now())
    }

    pub fn can_be_modified(&self) -> bool {
        !self.readonly && !self.deprecated && self.is_active && !self.is_expired()
    }

    pub fn get_typed_value<T>(&self) -> Result<T, serde_json::Error>
    where
        T: serde::de::DeserializeOwned,
    {
        serde_json::from_value(self.value.clone())
    }

    pub fn get_string_value(&self) -> Option<String> {
        match &self.value {
            serde_json::Value::String(s) => Some(s.clone()),
            _ => None,
        }
    }

    pub fn get_bool_value(&self) -> Option<bool> {
        match &self.value {
            serde_json::Value::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn get_number_value(&self) -> Option<f64> {
        match &self.value {
            serde_json::Value::Number(n) => n.as_f64(),
            _ => None,
        }
    }

    pub fn get_array_value(&self) -> Option<&Vec<serde_json::Value>> {
        match &self.value {
            serde_json::Value::Array(arr) => Some(arr),
            _ => None,
        }
    }

    pub fn get_object_value(&self) -> Option<&serde_json::Map<String, serde_json::Value>> {
        match &self.value {
            serde_json::Value::Object(obj) => Some(obj),
            _ => None,
        }
    }
}

/// Validation rules for settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationRules {
    /// Minimum value (for numbers)
    pub min_value: Option<f64>,
    /// Maximum value (for numbers)
    pub max_value: Option<f64>,
    /// Minimum length (for strings/arrays)
    pub min_length: Option<usize>,
    /// Maximum length (for strings/arrays)
    pub max_length: Option<usize>,
    /// Regular expression pattern (for strings)
    pub pattern: Option<String>,
    /// Required format (email, url, etc.)
    pub format: Option<String>,
    /// Custom validation function name
    pub custom_validator: Option<String>,
    /// Additional validation parameters
    pub parameters: Option<HashMap<String, serde_json::Value>>,
}

/// Enum value definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnumValue {
    /// Value identifier
    pub value: serde_json::Value,
    /// Display label
    pub label: String,
    /// Value description
    pub description: Option<String>,
    /// Whether value is deprecated
    pub deprecated: bool,
    /// Display order
    pub order: i32,
    /// Additional metadata
    pub metadata: Option<HashMap<String, serde_json::Value>>,
}

/// Setting schema definition
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct SettingSchema {
    #[serde(flatten)]
    pub metadata: EntityMetadata,

    /// Schema key (setting key pattern)
    #[sqlx(rename = "key")]
    pub key: String,

    /// Schema title
    #[sqlx(rename = "title")]
    pub title: String,

    /// Schema description
    #[sqlx(rename = "description")]
    pub description: Option<String>,

    /// Setting scope this schema applies to
    #[sqlx(rename = "scope")]
    pub scope: SettingScope,

    /// Setting data type
    #[sqlx(rename = "setting_type")]
    pub setting_type: SettingType,

    /// Default visibility
    #[sqlx(rename = "default_visibility")]
    pub default_visibility: SettingVisibility,

    /// Default value
    #[sqlx(
        rename = "default_value",
        try_from = "Option<sqlx::types::Json<serde_json::Value>>"
    )]
    pub default_value: Option<serde_json::Value>,

    /// Whether setting is required
    #[sqlx(rename = "required")]
    pub required: bool,

    /// Whether setting is read-only
    #[sqlx(rename = "readonly")]
    pub readonly: bool,

    /// Whether setting is sensitive
    #[sqlx(rename = "sensitive")]
    pub sensitive: bool,

    /// Validation rules
    #[sqlx(
        rename = "validation_rules",
        try_from = "Option<sqlx::types::Json<ValidationRules>>"
    )]
    pub validation_rules: Option<ValidationRules>,

    /// Enum values (for enum types)
    #[sqlx(
        rename = "enum_values",
        try_from = "Option<sqlx::types::Json<Vec<EnumValue>>>"
    )]
    pub enum_values: Option<Vec<EnumValue>>,

    /// Setting category
    #[sqlx(rename = "category")]
    pub category: Option<String>,

    /// Display order
    #[sqlx(rename = "display_order")]
    pub display_order: i32,

    /// UI hints for rendering
    #[sqlx(rename = "ui_hints", try_from = "Option<sqlx::types::Json<UiHints>>")]
    pub ui_hints: Option<UiHints>,

    /// Whether schema is active
    #[sqlx(rename = "is_active")]
    pub is_active: bool,

    /// Schema version
    #[sqlx(rename = "version")]
    pub version: String,

    /// Dependencies on other settings
    #[sqlx(
        rename = "dependencies",
        try_from = "Option<sqlx::types::Json<Vec<String>>>"
    )]
    pub dependencies: Option<Vec<String>>,

    /// Whether setting supports inheritance
    #[sqlx(rename = "inheritable")]
    pub inheritable: bool,

    /// Minimum role level to modify
    #[sqlx(rename = "min_role_level")]
    pub min_role_level: Option<i32>,
}

impl_model!(SettingSchema, Uuid);

/// UI hints for setting rendering
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiHints {
    /// Input type (text, password, select, etc.)
    pub input_type: Option<String>,
    /// Placeholder text
    pub placeholder: Option<String>,
    /// Help text
    pub help_text: Option<String>,
    /// Field width (in grid units)
    pub width: Option<i32>,
    /// Whether field is hidden
    pub hidden: bool,
    /// Whether field is collapsible
    pub collapsible: bool,
    /// Icon to display
    pub icon: Option<String>,
    /// CSS classes to apply
    pub css_classes: Option<Vec<String>>,
    /// Custom rendering component
    pub component: Option<String>,
    /// Component properties
    pub component_props: Option<HashMap<String, serde_json::Value>>,
}

impl Default for UiHints {
    fn default() -> Self {
        Self {
            input_type: None,
            placeholder: None,
            help_text: None,
            width: None,
            hidden: false,
            collapsible: false,
            icon: None,
            css_classes: None,
            component: None,
            component_props: None,
        }
    }
}

/// Setting group for organizing related settings
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct SettingGroup {
    #[serde(flatten)]
    pub metadata: EntityMetadata,

    /// Group name
    #[sqlx(rename = "name")]
    pub name: String,

    /// Group title
    #[sqlx(rename = "title")]
    pub title: String,

    /// Group description
    #[sqlx(rename = "description")]
    pub description: Option<String>,

    /// Group scope
    #[sqlx(rename = "scope")]
    pub scope: SettingScope,

    /// Tenant ID (for tenant-scoped groups)
    #[sqlx(rename = "tenant_id")]
    pub tenant_id: Option<Uuid>,

    /// Parent group ID
    #[sqlx(rename = "parent_group_id")]
    pub parent_group_id: Option<Uuid>,

    /// Display order
    #[sqlx(rename = "display_order")]
    pub display_order: i32,

    /// Whether group is collapsible
    #[sqlx(rename = "collapsible")]
    pub collapsible: bool,

    /// Whether group is collapsed by default
    #[sqlx(rename = "collapsed")]
    pub collapsed: bool,

    /// Group icon
    #[sqlx(rename = "icon")]
    pub icon: Option<String>,

    /// Group color
    #[sqlx(rename = "color")]
    pub color: Option<String>,

    /// Whether group is active
    #[sqlx(rename = "is_active")]
    pub is_active: bool,

    /// Minimum role level to view
    #[sqlx(rename = "min_role_level")]
    pub min_role_level: Option<i32>,

    /// Group metadata
    #[sqlx(
        rename = "metadata_json",
        try_from = "Option<sqlx::types::Json<HashMap<String, serde_json::Value>>>"
    )]
    pub metadata_json: Option<HashMap<String, serde_json::Value>>,
}

impl_model!(SettingGroup, Uuid);

impl TenantScoped for SettingGroup {
    fn tenant_id(&self) -> &Uuid {
        self.tenant_id.as_ref().unwrap_or(&Uuid::nil())
    }
}

/// Setting change history
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct SettingHistory {
    #[serde(flatten)]
    pub metadata: EntityMetadata,

    /// Setting ID
    #[sqlx(rename = "setting_id")]
    pub setting_id: Uuid,

    /// Setting key at time of change
    #[sqlx(rename = "setting_key")]
    pub setting_key: String,

    /// Previous value
    #[sqlx(
        rename = "previous_value",
        try_from = "Option<sqlx::types::Json<serde_json::Value>>"
    )]
    pub previous_value: Option<serde_json::Value>,

    /// New value
    #[sqlx(
        rename = "new_value",
        try_from = "sqlx::types::Json<serde_json::Value>"
    )]
    pub new_value: serde_json::Value,

    /// Who made the change
    #[sqlx(rename = "changed_by")]
    pub changed_by: Option<Uuid>,

    /// Change reason
    #[sqlx(rename = "change_reason")]
    pub change_reason: Option<String>,

    /// Change source (api, ui, system, etc.)
    #[sqlx(rename = "change_source")]
    pub change_source: Option<String>,

    /// IP address of change initiator
    #[sqlx(rename = "ip_address")]
    pub ip_address: Option<String>,

    /// User agent of change initiator
    #[sqlx(rename = "user_agent")]
    pub user_agent: Option<String>,

    /// Whether change was reverted
    #[sqlx(rename = "reverted")]
    pub reverted: bool,

    /// When change was reverted
    #[sqlx(rename = "reverted_at")]
    pub reverted_at: Option<DateTime<Utc>>,

    /// Who reverted the change
    #[sqlx(rename = "reverted_by")]
    pub reverted_by: Option<Uuid>,
}

impl_model!(SettingHistory, Uuid);

/// Create setting request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateSettingRequest {
    pub scope: SettingScope,
    pub tenant_id: Option<Uuid>,
    pub user_id: Option<Uuid>,

    #[validate(length(min = 1, max = 200))]
    pub key: String,

    pub value: serde_json::Value,
    pub default_value: Option<serde_json::Value>,
    pub setting_type: SettingType,
    pub visibility: Option<SettingVisibility>,

    #[validate(length(max = 500))]
    pub description: Option<String>,

    pub category: Option<String>,
    pub required: Option<bool>,
    pub readonly: Option<bool>,
    pub sensitive: Option<bool>,
    pub validation_rules: Option<ValidationRules>,
    pub enum_values: Option<Vec<EnumValue>>,
    pub tags: Option<Vec<String>>,
    pub display_order: Option<i32>,
    pub inheritable: Option<bool>,
    pub parent_key: Option<String>,
    pub expires_at: Option<DateTime<Utc>>,
    pub modifiable_by: Option<String>,
    pub min_role_level: Option<i32>,
    pub metadata: Option<HashMap<String, serde_json::Value>>,
}

/// Update setting request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct UpdateSettingRequest {
    pub value: Option<serde_json::Value>,
    pub default_value: Option<serde_json::Value>,
    pub visibility: Option<SettingVisibility>,

    #[validate(length(max = 500))]
    pub description: Option<String>,

    pub category: Option<String>,
    pub required: Option<bool>,
    pub readonly: Option<bool>,
    pub sensitive: Option<bool>,
    pub validation_rules: Option<ValidationRules>,
    pub enum_values: Option<Vec<EnumValue>>,
    pub tags: Option<Vec<String>>,
    pub display_order: Option<i32>,
    pub inheritable: Option<bool>,
    pub parent_key: Option<String>,
    pub expires_at: Option<DateTime<Utc>>,
    pub is_active: Option<bool>,
    pub modification_notes: Option<String>,
    pub metadata: Option<HashMap<String, serde_json::Value>>,
}

/// Bulk setting update request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct BulkSettingUpdateRequest {
    pub scope: Option<SettingScope>,
    pub tenant_id: Option<Uuid>,
    pub user_id: Option<Uuid>,
    pub category: Option<String>,

    #[validate(length(min = 1))]
    pub settings: Vec<BulkSettingItem>,

    pub change_reason: Option<String>,
}

/// Individual setting item in bulk update
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct BulkSettingItem {
    #[validate(length(min = 1, max = 200))]
    pub key: String,

    pub value: serde_json::Value,
    pub metadata: Option<HashMap<String, serde_json::Value>>,
}

/// Setting query parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SettingQueryParams {
    pub scope: Option<SettingScope>,
    pub tenant_id: Option<Uuid>,
    pub user_id: Option<Uuid>,
    pub category: Option<String>,
    pub key_pattern: Option<String>,
    pub visibility: Option<SettingVisibility>,
    pub setting_type: Option<SettingType>,
    pub tags: Option<Vec<String>>,
    pub required: Option<bool>,
    pub readonly: Option<bool>,
    pub deprecated: Option<bool>,
    pub sensitive: Option<bool>,
    pub is_active: Option<bool>,
    pub search: Option<String>,
}

/// Setting with resolved value (including inheritance)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResolvedSetting {
    pub setting: Setting,
    pub effective_value: serde_json::Value,
    pub value_source: ValueSource,
    pub inherited_from: Option<String>,
    pub overridden: bool,
}

/// Source of setting value
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ValueSource {
    /// Direct value set for this setting
    Direct,
    /// Inherited from parent setting
    Inherited,
    /// Default value from schema
    Default,
    /// System fallback value
    Fallback,
}

/// Setting validation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SettingValidationResult {
    pub key: String,
    pub valid: bool,
    pub errors: Vec<ValidationError>,
    pub warnings: Vec<ValidationWarning>,
}

/// Setting validation error
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationError {
    pub code: String,
    pub message: String,
    pub field: Option<String>,
    pub value: Option<serde_json::Value>,
}

/// Setting validation warning
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationWarning {
    pub code: String,
    pub message: String,
    pub suggestion: Option<String>,
}

/// Settings export/import format
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SettingsExport {
    pub export_date: DateTime<Utc>,
    pub scope: SettingScope,
    pub tenant_id: Option<Uuid>,
    pub user_id: Option<Uuid>,
    pub settings: Vec<ExportedSetting>,
    pub schemas: Vec<SettingSchema>,
    pub groups: Vec<SettingGroup>,
    pub metadata: HashMap<String, serde_json::Value>,
}

/// Exported setting format
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportedSetting {
    pub key: String,
    pub value: serde_json::Value,
    pub setting_type: SettingType,
    pub description: Option<String>,
    pub category: Option<String>,
    pub tags: Option<Vec<String>>,
    pub metadata: Option<HashMap<String, serde_json::Value>>,
}

/// Settings import request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct SettingsImportRequest {
    pub scope: SettingScope,
    pub tenant_id: Option<Uuid>,
    pub user_id: Option<Uuid>,
    pub merge_strategy: ImportMergeStrategy,
    pub validate_before_import: bool,
    pub backup_existing: bool,
    pub settings: Vec<ImportedSetting>,
}

/// Imported setting format
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct ImportedSetting {
    #[validate(length(min = 1, max = 200))]
    pub key: String,

    pub value: serde_json::Value,
    pub setting_type: Option<SettingType>,
    pub description: Option<String>,
    pub category: Option<String>,
    pub tags: Option<Vec<String>>,
    pub metadata: Option<HashMap<String, serde_json::Value>>,
}

/// Import merge strategy
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ImportMergeStrategy {
    /// Replace existing settings
    Replace,
    /// Merge with existing (update existing, add new)
    Merge,
    /// Only add new settings (skip existing)
    AddOnly,
    /// Only update existing settings (skip new)
    UpdateOnly,
}

/// Settings summary for dashboard
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SettingsSummary {
    pub scope: SettingScope,
    pub tenant_id: Option<Uuid>,
    pub total_settings: u64,
    pub active_settings: u64,
    pub deprecated_settings: u64,
    pub sensitive_settings: u64,
    pub settings_by_category: HashMap<String, u64>,
    pub settings_by_type: HashMap<SettingType, u64>,
    pub recent_changes: u64,
    pub validation_errors: u64,
    pub last_updated: Option<DateTime<Utc>>,
}
