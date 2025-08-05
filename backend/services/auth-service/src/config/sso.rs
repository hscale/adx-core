//! SSO (Single Sign-On) configuration for ADX CORE Authentication Service
//!
//! This module handles SSO-specific configuration including:
//! - SAML 2.0 provider settings
//! - OAuth 2.0/OpenID Connect provider settings
//! - Provider metadata and endpoints
//! - Certificate management
//! - Attribute mapping configuration

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::Duration;

/// SSO configuration structure
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SsoConfig {
    /// Enable SSO functionality
    pub enabled: bool,

    /// Default SSO provider for auto-redirect
    pub default_provider: Option<String>,

    /// Allow local authentication when SSO is enabled
    pub allow_local_auth: bool,

    /// Auto-provision users from SSO
    pub auto_provision_users: bool,

    /// Update user attributes on each SSO login
    pub update_user_attributes: bool,

    /// SAML providers configuration
    pub saml_providers: Vec<SamlProviderConfig>,

    /// OAuth/OIDC providers configuration
    pub oauth_providers: Vec<OAuthProviderConfig>,

    /// Just-in-time (JIT) provisioning settings
    pub jit_provisioning: JitProvisioningConfig,

    /// SSO session settings
    pub session: SsoSessionConfig,

    /// Attribute mapping configuration
    pub attribute_mapping: AttributeMappingConfig,
}

/// SAML provider configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SamlProviderConfig {
    /// Provider identifier
    pub id: String,

    /// Provider display name
    pub name: String,

    /// Provider description
    pub description: Option<String>,

    /// Enable this provider
    pub enabled: bool,

    /// Identity Provider metadata URL
    pub idp_metadata_url: Option<String>,

    /// Identity Provider SSO URL
    pub idp_sso_url: String,

    /// Identity Provider SLO URL
    pub idp_slo_url: Option<String>,

    /// Identity Provider entity ID
    pub idp_entity_id: String,

    /// Identity Provider certificate (X.509 PEM)
    pub idp_certificate: String,

    /// Service Provider entity ID
    pub sp_entity_id: String,

    /// Service Provider certificate (X.509 PEM)
    pub sp_certificate: Option<String>,

    /// Service Provider private key (PEM)
    pub sp_private_key: Option<String>,

    /// Assertion Consumer Service URL
    pub acs_url: String,

    /// Single Logout Service URL
    pub sls_url: Option<String>,

    /// Require signed assertions
    pub require_signed_assertions: bool,

    /// Require signed responses
    pub require_signed_responses: bool,

    /// Sign authentication requests
    pub sign_auth_requests: bool,

    /// Sign logout requests
    pub sign_logout_requests: bool,

    /// Name ID format
    pub name_id_format: String,

    /// Binding for authentication requests
    pub auth_request_binding: SamlBinding,

    /// Binding for logout requests
    pub logout_request_binding: SamlBinding,

    /// Attribute mapping
    pub attribute_mapping: HashMap<String, String>,

    /// Role mapping
    pub role_mapping: HashMap<String, Vec<String>>,

    /// Default roles for provisioned users
    pub default_roles: Vec<String>,

    /// Clock skew tolerance
    pub clock_skew: Duration,

    /// Maximum authentication age
    pub max_auth_age: Duration,
}

/// SAML binding types
#[derive(Debug, Clone, Deserialize, Serialize)]
pub enum SamlBinding {
    HttpPost,
    HttpRedirect,
    HttpArtifact,
}

/// OAuth/OIDC provider configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct OAuthProviderConfig {
    /// Provider identifier
    pub id: String,

    /// Provider display name
    pub name: String,

    /// Provider description
    pub description: Option<String>,

    /// Enable this provider
    pub enabled: bool,

    /// OAuth provider type
    pub provider_type: OAuthProviderType,

    /// Client ID
    pub client_id: String,

    /// Client secret
    pub client_secret: String,

    /// Authorization endpoint
    pub authorization_endpoint: String,

    /// Token endpoint
    pub token_endpoint: String,

    /// User info endpoint
    pub userinfo_endpoint: Option<String>,

    /// JWKS endpoint for token validation
    pub jwks_endpoint: Option<String>,

    /// Issuer (for OIDC)
    pub issuer: Option<String>,

    /// Discovery endpoint (for OIDC)
    pub discovery_endpoint: Option<String>,

    /// Redirect URI
    pub redirect_uri: String,

    /// OAuth scopes to request
    pub scopes: Vec<String>,

    /// Additional authorization parameters
    pub auth_params: HashMap<String, String>,

    /// Token validation settings
    pub token_validation: TokenValidationConfig,

    /// Attribute mapping
    pub attribute_mapping: HashMap<String, String>,

    /// Role mapping
    pub role_mapping: HashMap<String, Vec<String>>,

    /// Default roles for provisioned users
    pub default_roles: Vec<String>,

    /// Enable PKCE (Proof Key for Code Exchange)
    pub enable_pkce: bool,

    /// Code challenge method for PKCE
    pub pkce_method: PkceMethod,
}

/// OAuth provider types
#[derive(Debug, Clone, Deserialize, Serialize)]
pub enum OAuthProviderType {
    Generic,
    Google,
    Microsoft,
    GitHub,
    Okta,
    Auth0,
    Keycloak,
}

/// PKCE challenge methods
#[derive(Debug, Clone, Deserialize, Serialize)]
pub enum PkceMethod {
    Plain,
    S256,
}

/// Token validation configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TokenValidationConfig {
    /// Validate token signature
    pub validate_signature: bool,

    /// Validate token expiration
    pub validate_expiration: bool,

    /// Validate token audience
    pub validate_audience: bool,

    /// Validate token issuer
    pub validate_issuer: bool,

    /// Clock skew tolerance
    pub clock_skew: Duration,

    /// Token cache TTL
    pub cache_ttl: Duration,
}

/// JIT (Just-in-Time) provisioning configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct JitProvisioningConfig {
    /// Enable JIT provisioning
    pub enabled: bool,

    /// Create users if they don't exist
    pub create_users: bool,

    /// Update existing users
    pub update_users: bool,

    /// Deactivate users not seen in configured time
    pub deactivate_users: bool,

    /// Deactivation threshold
    pub deactivation_threshold: Duration,

    /// Default tenant for provisioned users
    pub default_tenant: Option<String>,

    /// Require email verification for provisioned users
    pub require_email_verification: bool,

    /// Send welcome email to provisioned users
    pub send_welcome_email: bool,

    /// User provisioning rules
    pub provisioning_rules: Vec<ProvisioningRule>,
}

/// User provisioning rule
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ProvisioningRule {
    /// Rule name
    pub name: String,

    /// Rule condition (attribute = value)
    pub condition: ProvisioningCondition,

    /// Actions to take when condition matches
    pub actions: ProvisioningActions,
}

/// Provisioning condition
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ProvisioningCondition {
    /// Attribute to check
    pub attribute: String,

    /// Condition operator
    pub operator: ConditionOperator,

    /// Value to compare against
    pub value: String,
}

/// Condition operators
#[derive(Debug, Clone, Deserialize, Serialize)]
pub enum ConditionOperator {
    Equals,
    NotEquals,
    Contains,
    StartsWith,
    EndsWith,
    Regex,
}

/// Provisioning actions
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ProvisioningActions {
    /// Assign roles
    pub assign_roles: Vec<String>,

    /// Assign to tenant
    pub assign_tenant: Option<String>,

    /// Set user attributes
    pub set_attributes: HashMap<String, String>,

    /// Block provisioning
    pub block_provisioning: bool,
}

/// SSO session configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SsoSessionConfig {
    /// SSO session timeout
    pub session_timeout: Duration,

    /// Enable single logout
    pub enable_single_logout: bool,

    /// Logout redirect URL
    pub logout_redirect_url: Option<String>,

    /// Session index tracking
    pub track_session_index: bool,

    /// Maximum concurrent SSO sessions
    pub max_concurrent_sessions: u32,
}

/// Attribute mapping configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AttributeMappingConfig {
    /// User ID attribute mapping
    pub user_id: String,

    /// Email attribute mapping
    pub email: String,

    /// First name attribute mapping
    pub first_name: Option<String>,

    /// Last name attribute mapping
    pub last_name: Option<String>,

    /// Full name attribute mapping
    pub full_name: Option<String>,

    /// Phone attribute mapping
    pub phone: Option<String>,

    /// Department attribute mapping
    pub department: Option<String>,

    /// Job title attribute mapping
    pub job_title: Option<String>,

    /// Manager attribute mapping
    pub manager: Option<String>,

    /// Groups attribute mapping
    pub groups: Option<String>,

    /// Custom attribute mappings
    pub custom_attributes: HashMap<String, String>,
}

impl SsoConfig {
    /// Create a new SSO configuration
    pub fn new() -> Self {
        Self::default()
    }

    /// Validate SSO configuration
    pub fn validate(&self) -> Result<()> {
        if !self.enabled {
            return Ok(());
        }

        // Validate at least one provider is configured
        if self.saml_providers.is_empty() && self.oauth_providers.is_empty() {
            anyhow::bail!("At least one SSO provider must be configured when SSO is enabled");
        }

        // Validate SAML providers
        for provider in &self.saml_providers {
            provider.validate()?;
        }

        // Validate OAuth providers
        for provider in &self.oauth_providers {
            provider.validate()?;
        }

        // Validate default provider exists
        if let Some(ref default_provider) = self.default_provider {
            let provider_exists = self
                .saml_providers
                .iter()
                .any(|p| p.id == *default_provider)
                || self
                    .oauth_providers
                    .iter()
                    .any(|p| p.id == *default_provider);

            if !provider_exists {
                anyhow::bail!(
                    "Default provider '{}' not found in configured providers",
                    default_provider
                );
            }
        }

        Ok(())
    }

    /// Get SAML provider by ID
    pub fn get_saml_provider(&self, id: &str) -> Option<&SamlProviderConfig> {
        self.saml_providers.iter().find(|p| p.id == id && p.enabled)
    }

    /// Get OAuth provider by ID
    pub fn get_oauth_provider(&self, id: &str) -> Option<&OAuthProviderConfig> {
        self.oauth_providers
            .iter()
            .find(|p| p.id == id && p.enabled)
    }

    /// Get all enabled providers
    pub fn get_enabled_providers(&self) -> Vec<ProviderInfo> {
        let mut providers = Vec::new();

        for saml in &self.saml_providers {
            if saml.enabled {
                providers.push(ProviderInfo {
                    id: saml.id.clone(),
                    name: saml.name.clone(),
                    description: saml.description.clone(),
                    provider_type: "saml".to_string(),
                });
            }
        }

        for oauth in &self.oauth_providers {
            if oauth.enabled {
                providers.push(ProviderInfo {
                    id: oauth.id.clone(),
                    name: oauth.name.clone(),
                    description: oauth.description.clone(),
                    provider_type: "oauth".to_string(),
                });
            }
        }

        providers
    }
}

/// Provider information for UI display
#[derive(Debug, Clone, Serialize)]
pub struct ProviderInfo {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub provider_type: String,
}

impl SamlProviderConfig {
    /// Validate SAML provider configuration
    pub fn validate(&self) -> Result<()> {
        if self.id.is_empty() {
            anyhow::bail!("SAML provider ID cannot be empty");
        }

        if self.name.is_empty() {
            anyhow::bail!("SAML provider name cannot be empty");
        }

        if self.idp_sso_url.is_empty() {
            anyhow::bail!("SAML IdP SSO URL cannot be empty");
        }

        if self.idp_entity_id.is_empty() {
            anyhow::bail!("SAML IdP entity ID cannot be empty");
        }

        if self.idp_certificate.is_empty() {
            anyhow::bail!("SAML IdP certificate cannot be empty");
        }

        if self.sp_entity_id.is_empty() {
            anyhow::bail!("SAML SP entity ID cannot be empty");
        }

        if self.acs_url.is_empty() {
            anyhow::bail!("SAML ACS URL cannot be empty");
        }

        // Validate URLs
        url::Url::parse(&self.idp_sso_url)
            .map_err(|_| anyhow::anyhow!("Invalid SAML IdP SSO URL"))?;

        url::Url::parse(&self.acs_url).map_err(|_| anyhow::anyhow!("Invalid SAML ACS URL"))?;

        if let Some(ref slo_url) = self.idp_slo_url {
            url::Url::parse(slo_url).map_err(|_| anyhow::anyhow!("Invalid SAML IdP SLO URL"))?;
        }

        Ok(())
    }
}

impl OAuthProviderConfig {
    /// Validate OAuth provider configuration
    pub fn validate(&self) -> Result<()> {
        if self.id.is_empty() {
            anyhow::bail!("OAuth provider ID cannot be empty");
        }

        if self.name.is_empty() {
            anyhow::bail!("OAuth provider name cannot be empty");
        }

        if self.client_id.is_empty() {
            anyhow::bail!("OAuth client ID cannot be empty");
        }

        if self.client_secret.is_empty() {
            anyhow::bail!("OAuth client secret cannot be empty");
        }

        if self.authorization_endpoint.is_empty() {
            anyhow::bail!("OAuth authorization endpoint cannot be empty");
        }

        if self.token_endpoint.is_empty() {
            anyhow::bail!("OAuth token endpoint cannot be empty");
        }

        if self.redirect_uri.is_empty() {
            anyhow::bail!("OAuth redirect URI cannot be empty");
        }

        // Validate URLs
        url::Url::parse(&self.authorization_endpoint)
            .map_err(|_| anyhow::anyhow!("Invalid OAuth authorization endpoint URL"))?;

        url::Url::parse(&self.token_endpoint)
            .map_err(|_| anyhow::anyhow!("Invalid OAuth token endpoint URL"))?;

        url::Url::parse(&self.redirect_uri)
            .map_err(|_| anyhow::anyhow!("Invalid OAuth redirect URI"))?;

        if let Some(ref userinfo_endpoint) = self.userinfo_endpoint {
            url::Url::parse(userinfo_endpoint)
                .map_err(|_| anyhow::anyhow!("Invalid OAuth userinfo endpoint URL"))?;
        }

        if let Some(ref jwks_endpoint) = self.jwks_endpoint {
            url::Url::parse(jwks_endpoint)
                .map_err(|_| anyhow::anyhow!("Invalid OAuth JWKS endpoint URL"))?;
        }

        Ok(())
    }
}

impl Default for SsoConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            default_provider: None,
            allow_local_auth: true,
            auto_provision_users: false,
            update_user_attributes: true,
            saml_providers: vec![],
            oauth_providers: vec![],
            jit_provisioning: JitProvisioningConfig::default(),
            session: SsoSessionConfig::default(),
            attribute_mapping: AttributeMappingConfig::default(),
        }
    }
}

impl Default for JitProvisioningConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            create_users: true,
            update_users: true,
            deactivate_users: false,
            deactivation_threshold: Duration::from_secs(86400 * 90), // 90 days
            default_tenant: None,
            require_email_verification: false,
            send_welcome_email: true,
            provisioning_rules: vec![],
        }
    }
}

impl Default for SsoSessionConfig {
    fn default() -> Self {
        Self {
            session_timeout: Duration::from_secs(3600), // 1 hour
            enable_single_logout: true,
            logout_redirect_url: None,
            track_session_index: true,
            max_concurrent_sessions: 5,
        }
    }
}

impl Default for AttributeMappingConfig {
    fn default() -> Self {
        Self {
            user_id: "sub".to_string(),
            email: "email".to_string(),
            first_name: Some("given_name".to_string()),
            last_name: Some("family_name".to_string()),
            full_name: Some("name".to_string()),
            phone: Some("phone_number".to_string()),
            department: Some("department".to_string()),
            job_title: Some("job_title".to_string()),
            manager: Some("manager".to_string()),
            groups: Some("groups".to_string()),
            custom_attributes: HashMap::new(),
        }
    }
}

impl Default for TokenValidationConfig {
    fn default() -> Self {
        Self {
            validate_signature: true,
            validate_expiration: true,
            validate_audience: true,
            validate_issuer: true,
            clock_skew: Duration::from_secs(60), // 1 minute
            cache_ttl: Duration::from_secs(300), // 5 minutes
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sso_config_default() {
        let config = SsoConfig::default();
        assert!(!config.enabled);
        assert!(config.allow_local_auth);
        assert!(config.saml_providers.is_empty());
        assert!(config.oauth_providers.is_empty());
    }

    #[test]
    fn test_sso_config_validation_disabled() {
        let config = SsoConfig::default();
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_sso_config_validation_no_providers() {
        let mut config = SsoConfig::default();
        config.enabled = true;
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_saml_provider_validation() {
        let mut provider = SamlProviderConfig {
            id: "test".to_string(),
            name: "Test Provider".to_string(),
            description: None,
            enabled: true,
            idp_metadata_url: None,
            idp_sso_url: "https://idp.example.com/sso".to_string(),
            idp_slo_url: None,
            idp_entity_id: "https://idp.example.com".to_string(),
            idp_certificate: "-----BEGIN CERTIFICATE-----\ntest\n-----END CERTIFICATE-----"
                .to_string(),
            sp_entity_id: "https://sp.example.com".to_string(),
            sp_certificate: None,
            sp_private_key: None,
            acs_url: "https://sp.example.com/acs".to_string(),
            sls_url: None,
            require_signed_assertions: true,
            require_signed_responses: true,
            sign_auth_requests: false,
            sign_logout_requests: false,
            name_id_format: "urn:oasis:names:tc:SAML:2.0:nameid-format:persistent".to_string(),
            auth_request_binding: SamlBinding::HttpRedirect,
            logout_request_binding: SamlBinding::HttpRedirect,
            attribute_mapping: HashMap::new(),
            role_mapping: HashMap::new(),
            default_roles: vec![],
            clock_skew: Duration::from_secs(60),
            max_auth_age: Duration::from_secs(3600),
        };

        assert!(provider.validate().is_ok());

        // Test empty ID
        provider.id = "".to_string();
        assert!(provider.validate().is_err());
    }

    #[test]
    fn test_oauth_provider_validation() {
        let mut provider = OAuthProviderConfig {
            id: "google".to_string(),
            name: "Google".to_string(),
            description: None,
            enabled: true,
            provider_type: OAuthProviderType::Google,
            client_id: "client123".to_string(),
            client_secret: "secret123".to_string(),
            authorization_endpoint: "https://accounts.google.com/oauth/authorize".to_string(),
            token_endpoint: "https://oauth2.googleapis.com/token".to_string(),
            userinfo_endpoint: Some("https://openidconnect.googleapis.com/v1/userinfo".to_string()),
            jwks_endpoint: None,
            issuer: None,
            discovery_endpoint: None,
            redirect_uri: "https://app.example.com/auth/callback".to_string(),
            scopes: vec![
                "openid".to_string(),
                "email".to_string(),
                "profile".to_string(),
            ],
            auth_params: HashMap::new(),
            token_validation: TokenValidationConfig::default(),
            attribute_mapping: HashMap::new(),
            role_mapping: HashMap::new(),
            default_roles: vec![],
            enable_pkce: true,
            pkce_method: PkceMethod::S256,
        };

        assert!(provider.validate().is_ok());

        // Test empty client ID
        provider.client_id = "".to_string();
        assert!(provider.validate().is_err());
    }
}
