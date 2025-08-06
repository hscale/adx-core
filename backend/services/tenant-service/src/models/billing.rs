//! ADX CORE - Billing Model
//!
//! Comprehensive billing and subscription management for multi-tenant platform

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use std::collections::HashMap;
use uuid::Uuid;
use validator::Validate;

use crate::models::{EntityMetadata, Model, TenantScoped};
use crate::{impl_model, impl_tenant_scoped};

/// Subscription status enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "subscription_status", rename_all = "lowercase")]
pub enum SubscriptionStatus {
    /// Trial period
    Trial,
    /// Active subscription
    Active,
    /// Past due payment
    PastDue,
    /// Subscription cancelled
    Cancelled,
    /// Subscription expired
    Expired,
    /// Subscription paused
    Paused,
    /// Subscription suspended by admin
    Suspended,
    /// Incomplete subscription (payment failed)
    Incomplete,
    /// Incomplete subscription expired
    IncompleteExpired,
    /// Unpaid subscription
    Unpaid,
}

impl Default for SubscriptionStatus {
    fn default() -> Self {
        Self::Trial
    }
}

/// Billing interval enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "billing_interval", rename_all = "lowercase")]
pub enum BillingInterval {
    /// Monthly billing
    Monthly,
    /// Quarterly billing
    Quarterly,
    /// Yearly billing
    Yearly,
    /// One-time payment
    OneTime,
    /// Usage-based billing
    UsageBased,
}

impl Default for BillingInterval {
    fn default() -> Self {
        Self::Monthly
    }
}

/// Currency enumeration
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "currency", rename_all = "uppercase")]
pub enum Currency {
    USD,
    EUR,
    GBP,
    CAD,
    AUD,
    JPY,
    Other(String),
}

impl Default for Currency {
    fn default() -> Self {
        Self::USD
    }
}

/// Payment status enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "payment_status", rename_all = "lowercase")]
pub enum PaymentStatus {
    /// Payment pending
    Pending,
    /// Payment processing
    Processing,
    /// Payment succeeded
    Succeeded,
    /// Payment failed
    Failed,
    /// Payment cancelled
    Cancelled,
    /// Payment refunded
    Refunded,
    /// Partial refund
    PartiallyRefunded,
    /// Payment disputed
    Disputed,
    /// Payment requires action
    RequiresAction,
    /// Payment requires confirmation
    RequiresConfirmation,
    /// Payment requires capture
    RequiresCapture,
}

impl Default for PaymentStatus {
    fn default() -> Self {
        Self::Pending
    }
}

/// Invoice status enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "invoice_status", rename_all = "lowercase")]
pub enum InvoiceStatus {
    /// Invoice draft
    Draft,
    /// Invoice open (sent to customer)
    Open,
    /// Invoice paid
    Paid,
    /// Invoice voided
    Void,
    /// Invoice uncollectible
    Uncollectible,
    /// Invoice marked as deleted
    Deleted,
}

impl Default for InvoiceStatus {
    fn default() -> Self {
        Self::Draft
    }
}

/// Core subscription entity
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Subscription {
    #[serde(flatten)]
    pub metadata: EntityMetadata,

    /// Tenant ID
    #[sqlx(rename = "tenant_id")]
    pub tenant_id: Uuid,

    /// External subscription ID (from payment processor)
    #[sqlx(rename = "external_id")]
    pub external_id: Option<String>,

    /// Subscription plan ID
    #[sqlx(rename = "plan_id")]
    pub plan_id: Uuid,

    /// Current status
    #[sqlx(rename = "status")]
    pub status: SubscriptionStatus,

    /// Billing interval
    #[sqlx(rename = "billing_interval")]
    pub billing_interval: BillingInterval,

    /// Currency
    #[sqlx(rename = "currency")]
    pub currency: Currency,

    /// Current period start
    #[sqlx(rename = "current_period_start")]
    pub current_period_start: DateTime<Utc>,

    /// Current period end
    #[sqlx(rename = "current_period_end")]
    pub current_period_end: DateTime<Utc>,

    /// Trial start date
    #[sqlx(rename = "trial_start")]
    pub trial_start: Option<DateTime<Utc>>,

    /// Trial end date
    #[sqlx(rename = "trial_end")]
    pub trial_end: Option<DateTime<Utc>>,

    /// When subscription was cancelled
    #[sqlx(rename = "cancelled_at")]
    pub cancelled_at: Option<DateTime<Utc>>,

    /// When cancellation takes effect
    #[sqlx(rename = "cancel_at")]
    pub cancel_at: Option<DateTime<Utc>>,

    /// Cancellation reason
    #[sqlx(rename = "cancellation_reason")]
    pub cancellation_reason: Option<String>,

    /// When subscription ended
    #[sqlx(rename = "ended_at")]
    pub ended_at: Option<DateTime<Utc>>,

    /// Quantity of the subscription
    #[sqlx(rename = "quantity")]
    pub quantity: i32,

    /// Unit amount in smallest currency unit
    #[sqlx(rename = "unit_amount")]
    pub unit_amount: Decimal,

    /// Total amount for current period
    #[sqlx(rename = "total_amount")]
    pub total_amount: Decimal,

    /// Discount amount
    #[sqlx(rename = "discount_amount")]
    pub discount_amount: Option<Decimal>,

    /// Tax amount
    #[sqlx(rename = "tax_amount")]
    pub tax_amount: Option<Decimal>,

    /// Applied coupon code
    #[sqlx(rename = "coupon_code")]
    pub coupon_code: Option<String>,

    /// Discount percentage
    #[sqlx(rename = "discount_percentage")]
    pub discount_percentage: Option<Decimal>,

    /// Subscription metadata (JSON)
    #[sqlx(
        rename = "metadata_json",
        try_from = "Option<sqlx::types::Json<HashMap<String, serde_json::Value>>>"
    )]
    pub metadata_json: Option<HashMap<String, serde_json::Value>>,

    /// Collection method
    #[sqlx(rename = "collection_method")]
    pub collection_method: Option<String>,

    /// Default payment method ID
    #[sqlx(rename = "default_payment_method_id")]
    pub default_payment_method_id: Option<Uuid>,

    /// Next billing date
    #[sqlx(rename = "next_billing_date")]
    pub next_billing_date: Option<DateTime<Utc>>,

    /// Billing cycle anchor
    #[sqlx(rename = "billing_cycle_anchor")]
    pub billing_cycle_anchor: Option<DateTime<Utc>>,

    /// Proration behavior
    #[sqlx(rename = "proration_behavior")]
    pub proration_behavior: Option<String>,

    /// Days until due
    #[sqlx(rename = "days_until_due")]
    pub days_until_due: Option<i32>,

    /// Auto advance setting
    #[sqlx(rename = "auto_advance")]
    pub auto_advance: bool,

    /// Grace period days
    #[sqlx(rename = "grace_period_days")]
    pub grace_period_days: Option<i32>,
}

impl_model!(Subscription, Uuid);
impl_tenant_scoped!(Subscription);

impl Subscription {
    pub fn is_active(&self) -> bool {
        matches!(
            self.status,
            SubscriptionStatus::Active | SubscriptionStatus::Trial
        )
    }

    pub fn is_trial(&self) -> bool {
        matches!(self.status, SubscriptionStatus::Trial)
    }

    pub fn is_cancelled(&self) -> bool {
        matches!(self.status, SubscriptionStatus::Cancelled)
    }

    pub fn is_past_due(&self) -> bool {
        matches!(self.status, SubscriptionStatus::PastDue)
    }

    pub fn in_grace_period(&self) -> bool {
        if let Some(grace_days) = self.grace_period_days {
            if self.is_past_due() {
                let grace_end = self.current_period_end + chrono::Duration::days(grace_days as i64);
                return Utc::now() <= grace_end;
            }
        }
        false
    }

    pub fn days_until_trial_end(&self) -> Option<i64> {
        self.trial_end.map(|end| (end - Utc::now()).num_days())
    }

    pub fn days_until_period_end(&self) -> i64 {
        (self.current_period_end - Utc::now()).num_days()
    }
}

/// Subscription plan definition
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct SubscriptionPlan {
    #[serde(flatten)]
    pub metadata: EntityMetadata,

    /// Plan name
    #[sqlx(rename = "name")]
    pub name: String,

    /// Plan display name
    #[sqlx(rename = "display_name")]
    pub display_name: String,

    /// Plan description
    #[sqlx(rename = "description")]
    pub description: Option<String>,

    /// External plan ID (from payment processor)
    #[sqlx(rename = "external_id")]
    pub external_id: Option<String>,

    /// Plan tier level
    #[sqlx(rename = "tier_level")]
    pub tier_level: i32,

    /// Unit amount in smallest currency unit
    #[sqlx(rename = "unit_amount")]
    pub unit_amount: Decimal,

    /// Currency
    #[sqlx(rename = "currency")]
    pub currency: Currency,

    /// Billing interval
    #[sqlx(rename = "billing_interval")]
    pub billing_interval: BillingInterval,

    /// Trial period in days
    #[sqlx(rename = "trial_period_days")]
    pub trial_period_days: Option<i32>,

    /// Whether plan is active
    #[sqlx(rename = "is_active")]
    pub is_active: bool,

    /// Whether plan is public
    #[sqlx(rename = "is_public")]
    pub is_public: bool,

    /// Plan features (JSON)
    #[sqlx(rename = "features", try_from = "sqlx::types::Json<PlanFeatures>")]
    pub features: PlanFeatures,

    /// Plan limits (JSON)
    #[sqlx(rename = "limits", try_from = "sqlx::types::Json<PlanLimits>")]
    pub limits: PlanLimits,

    /// Plan metadata (JSON)
    #[sqlx(
        rename = "metadata_json",
        try_from = "Option<sqlx::types::Json<HashMap<String, serde_json::Value>>>"
    )]
    pub metadata_json: Option<HashMap<String, serde_json::Value>>,

    /// Plan sort order
    #[sqlx(rename = "sort_order")]
    pub sort_order: i32,

    /// Plan color for UI
    #[sqlx(rename = "color")]
    pub color: Option<String>,

    /// Plan icon
    #[sqlx(rename = "icon")]
    pub icon: Option<String>,

    /// Most popular plan flag
    #[sqlx(rename = "is_popular")]
    pub is_popular: bool,

    /// Enterprise plan flag
    #[sqlx(rename = "is_enterprise")]
    pub is_enterprise: bool,
}

impl_model!(SubscriptionPlan, Uuid);

/// Plan features definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanFeatures {
    /// Available features with enabled/disabled status
    pub features: HashMap<String, bool>,
    /// Feature descriptions
    pub feature_descriptions: HashMap<String, String>,
    /// Premium features list
    pub premium_features: Vec<String>,
}

impl Default for PlanFeatures {
    fn default() -> Self {
        let mut features = HashMap::new();
        features.insert("basic_workflows".to_string(), true);
        features.insert("file_management".to_string(), true);
        features.insert("user_management".to_string(), true);
        features.insert("api_access".to_string(), true);

        Self {
            features,
            feature_descriptions: HashMap::new(),
            premium_features: Vec::new(),
        }
    }
}

/// Plan limits definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanLimits {
    /// Maximum users
    pub max_users: Option<u64>,
    /// Maximum storage in GB
    pub max_storage_gb: Option<u64>,
    /// API requests per hour
    pub max_api_requests_per_hour: Option<u64>,
    /// Workflows per month
    pub max_workflows_per_month: Option<u64>,
    /// File size limit in MB
    pub max_file_size_mb: Option<u64>,
    /// Custom limits
    pub custom_limits: HashMap<String, u64>,
}

impl Default for PlanLimits {
    fn default() -> Self {
        Self {
            max_users: Some(5),
            max_storage_gb: Some(1),
            max_api_requests_per_hour: Some(100),
            max_workflows_per_month: Some(50),
            max_file_size_mb: Some(10),
            custom_limits: HashMap::new(),
        }
    }
}

/// Invoice entity
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Invoice {
    #[serde(flatten)]
    pub metadata: EntityMetadata,

    /// Tenant ID
    #[sqlx(rename = "tenant_id")]
    pub tenant_id: Uuid,

    /// Subscription ID
    #[sqlx(rename = "subscription_id")]
    pub subscription_id: Option<Uuid>,

    /// External invoice ID
    #[sqlx(rename = "external_id")]
    pub external_id: Option<String>,

    /// Invoice number
    #[sqlx(rename = "invoice_number")]
    pub invoice_number: String,

    /// Invoice status
    #[sqlx(rename = "status")]
    pub status: InvoiceStatus,

    /// Currency
    #[sqlx(rename = "currency")]
    pub currency: Currency,

    /// Subtotal amount
    #[sqlx(rename = "subtotal")]
    pub subtotal: Decimal,

    /// Tax amount
    #[sqlx(rename = "tax_amount")]
    pub tax_amount: Decimal,

    /// Discount amount
    #[sqlx(rename = "discount_amount")]
    pub discount_amount: Decimal,

    /// Total amount
    #[sqlx(rename = "total_amount")]
    pub total_amount: Decimal,

    /// Amount paid
    #[sqlx(rename = "amount_paid")]
    pub amount_paid: Decimal,

    /// Amount due
    #[sqlx(rename = "amount_due")]
    pub amount_due: Decimal,

    /// Invoice date
    #[sqlx(rename = "invoice_date")]
    pub invoice_date: DateTime<Utc>,

    /// Due date
    #[sqlx(rename = "due_date")]
    pub due_date: DateTime<Utc>,

    /// Period start
    #[sqlx(rename = "period_start")]
    pub period_start: DateTime<Utc>,

    /// Period end
    #[sqlx(rename = "period_end")]
    pub period_end: DateTime<Utc>,

    /// Payment attempted
    #[sqlx(rename = "payment_attempted")]
    pub payment_attempted: bool,

    /// Next payment attempt
    #[sqlx(rename = "next_payment_attempt")]
    pub next_payment_attempt: Option<DateTime<Utc>>,

    /// Attempt count
    #[sqlx(rename = "attempt_count")]
    pub attempt_count: i32,

    /// Auto advance
    #[sqlx(rename = "auto_advance")]
    pub auto_advance: bool,

    /// Collection method
    #[sqlx(rename = "collection_method")]
    pub collection_method: Option<String>,

    /// Customer notes
    #[sqlx(rename = "customer_notes")]
    pub customer_notes: Option<String>,

    /// Internal notes
    #[sqlx(rename = "internal_notes")]
    pub internal_notes: Option<String>,

    /// Invoice PDF URL
    #[sqlx(rename = "pdf_url")]
    pub pdf_url: Option<String>,

    /// Hosted invoice URL
    #[sqlx(rename = "hosted_url")]
    pub hosted_url: Option<String>,

    /// Invoice metadata
    #[sqlx(
        rename = "metadata_json",
        try_from = "Option<sqlx::types::Json<HashMap<String, serde_json::Value>>>"
    )]
    pub metadata_json: Option<HashMap<String, serde_json::Value>>,
}

impl_model!(Invoice, Uuid);
impl_tenant_scoped!(Invoice);

impl Invoice {
    pub fn is_paid(&self) -> bool {
        matches!(self.status, InvoiceStatus::Paid)
    }

    pub fn is_overdue(&self) -> bool {
        self.due_date < Utc::now() && !self.is_paid()
    }

    pub fn days_overdue(&self) -> i64 {
        if self.is_overdue() {
            (Utc::now() - self.due_date).num_days()
        } else {
            0
        }
    }
}

/// Invoice line item
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct InvoiceLineItem {
    #[serde(flatten)]
    pub metadata: EntityMetadata,

    /// Invoice ID
    #[sqlx(rename = "invoice_id")]
    pub invoice_id: Uuid,

    /// Line item type
    #[sqlx(rename = "item_type")]
    pub item_type: String,

    /// Description
    #[sqlx(rename = "description")]
    pub description: String,

    /// Quantity
    #[sqlx(rename = "quantity")]
    pub quantity: Decimal,

    /// Unit amount
    #[sqlx(rename = "unit_amount")]
    pub unit_amount: Decimal,

    /// Total amount
    #[sqlx(rename = "amount")]
    pub amount: Decimal,

    /// Currency
    #[sqlx(rename = "currency")]
    pub currency: Currency,

    /// Proration flag
    #[sqlx(rename = "proration")]
    pub proration: bool,

    /// Period start
    #[sqlx(rename = "period_start")]
    pub period_start: Option<DateTime<Utc>>,

    /// Period end
    #[sqlx(rename = "period_end")]
    pub period_end: Option<DateTime<Utc>>,

    /// Plan reference
    #[sqlx(rename = "plan_id")]
    pub plan_id: Option<Uuid>,

    /// Subscription reference
    #[sqlx(rename = "subscription_id")]
    pub subscription_id: Option<Uuid>,

    /// Line item metadata
    #[sqlx(
        rename = "metadata_json",
        try_from = "Option<sqlx::types::Json<HashMap<String, serde_json::Value>>>"
    )]
    pub metadata_json: Option<HashMap<String, serde_json::Value>>,
}

impl_model!(InvoiceLineItem, Uuid);

/// Payment method entity
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct PaymentMethod {
    #[serde(flatten)]
    pub metadata: EntityMetadata,

    /// Tenant ID
    #[sqlx(rename = "tenant_id")]
    pub tenant_id: Uuid,

    /// External payment method ID
    #[sqlx(rename = "external_id")]
    pub external_id: Option<String>,

    /// Payment method type
    #[sqlx(rename = "method_type")]
    pub method_type: String,

    /// Last 4 digits of card
    #[sqlx(rename = "last_four")]
    pub last_four: Option<String>,

    /// Card brand
    #[sqlx(rename = "brand")]
    pub brand: Option<String>,

    /// Expiry month
    #[sqlx(rename = "exp_month")]
    pub exp_month: Option<i32>,

    /// Expiry year
    #[sqlx(rename = "exp_year")]
    pub exp_year: Option<i32>,

    /// Cardholder name
    #[sqlx(rename = "cardholder_name")]
    pub cardholder_name: Option<String>,

    /// Whether this is the default payment method
    #[sqlx(rename = "is_default")]
    pub is_default: bool,

    /// Whether payment method is verified
    #[sqlx(rename = "is_verified")]
    pub is_verified: bool,

    /// Billing address (JSON)
    #[sqlx(
        rename = "billing_address",
        try_from = "Option<sqlx::types::Json<BillingAddress>>"
    )]
    pub billing_address: Option<BillingAddress>,

    /// Payment method metadata
    #[sqlx(
        rename = "metadata_json",
        try_from = "Option<sqlx::types::Json<HashMap<String, serde_json::Value>>>"
    )]
    pub metadata_json: Option<HashMap<String, serde_json::Value>>,
}

impl_model!(PaymentMethod, Uuid);
impl_tenant_scoped!(PaymentMethod);

/// Billing address
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BillingAddress {
    pub line1: String,
    pub line2: Option<String>,
    pub city: String,
    pub state: Option<String>,
    pub postal_code: String,
    pub country: String,
}

/// Payment transaction entity
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Payment {
    #[serde(flatten)]
    pub metadata: EntityMetadata,

    /// Tenant ID
    #[sqlx(rename = "tenant_id")]
    pub tenant_id: Uuid,

    /// Invoice ID
    #[sqlx(rename = "invoice_id")]
    pub invoice_id: Option<Uuid>,

    /// Subscription ID
    #[sqlx(rename = "subscription_id")]
    pub subscription_id: Option<Uuid>,

    /// Payment method ID
    #[sqlx(rename = "payment_method_id")]
    pub payment_method_id: Option<Uuid>,

    /// External payment ID
    #[sqlx(rename = "external_id")]
    pub external_id: Option<String>,

    /// Payment status
    #[sqlx(rename = "status")]
    pub status: PaymentStatus,

    /// Amount
    #[sqlx(rename = "amount")]
    pub amount: Decimal,

    /// Currency
    #[sqlx(rename = "currency")]
    pub currency: Currency,

    /// Fee amount
    #[sqlx(rename = "fee_amount")]
    pub fee_amount: Option<Decimal>,

    /// Net amount (amount - fees)
    #[sqlx(rename = "net_amount")]
    pub net_amount: Decimal,

    /// Payment date
    #[sqlx(rename = "payment_date")]
    pub payment_date: Option<DateTime<Utc>>,

    /// Failure code
    #[sqlx(rename = "failure_code")]
    pub failure_code: Option<String>,

    /// Failure message
    #[sqlx(rename = "failure_message")]
    pub failure_message: Option<String>,

    /// Refunded amount
    #[sqlx(rename = "refunded_amount")]
    pub refunded_amount: Decimal,

    /// Whether payment was captured
    #[sqlx(rename = "captured")]
    pub captured: bool,

    /// Payment description
    #[sqlx(rename = "description")]
    pub description: Option<String>,

    /// Receipt URL
    #[sqlx(rename = "receipt_url")]
    pub receipt_url: Option<String>,

    /// Payment metadata
    #[sqlx(
        rename = "metadata_json",
        try_from = "Option<sqlx::types::Json<HashMap<String, serde_json::Value>>>"
    )]
    pub metadata_json: Option<HashMap<String, serde_json::Value>>,
}

impl_model!(Payment, Uuid);
impl_tenant_scoped!(Payment);

impl Payment {
    pub fn is_successful(&self) -> bool {
        matches!(self.status, PaymentStatus::Succeeded)
    }

    pub fn is_refunded(&self) -> bool {
        matches!(
            self.status,
            PaymentStatus::Refunded | PaymentStatus::PartiallyRefunded
        )
    }

    pub fn refundable_amount(&self) -> Decimal {
        self.amount - self.refunded_amount
    }
}

/// Usage-based billing record
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct UsageRecord {
    #[serde(flatten)]
    pub metadata: EntityMetadata,

    /// Tenant ID
    #[sqlx(rename = "tenant_id")]
    pub tenant_id: Uuid,

    /// Subscription ID
    #[sqlx(rename = "subscription_id")]
    pub subscription_id: Uuid,

    /// Usage metric name
    #[sqlx(rename = "metric_name")]
    pub metric_name: String,

    /// Usage quantity
    #[sqlx(rename = "quantity")]
    pub quantity: Decimal,

    /// Usage timestamp
    #[sqlx(rename = "usage_timestamp")]
    pub usage_timestamp: DateTime<Utc>,

    /// Billing period
    #[sqlx(rename = "billing_period")]
    pub billing_period: String,

    /// Unit cost
    #[sqlx(rename = "unit_cost")]
    pub unit_cost: Option<Decimal>,

    /// Total cost
    #[sqlx(rename = "total_cost")]
    pub total_cost: Option<Decimal>,

    /// Whether record has been billed
    #[sqlx(rename = "billed")]
    pub billed: bool,

    /// Invoice ID when billed
    #[sqlx(rename = "invoice_id")]
    pub invoice_id: Option<Uuid>,

    /// Usage metadata
    #[sqlx(
        rename = "metadata_json",
        try_from = "Option<sqlx::types::Json<HashMap<String, serde_json::Value>>>"
    )]
    pub metadata_json: Option<HashMap<String, serde_json::Value>>,
}

impl_model!(UsageRecord, Uuid);
impl_tenant_scoped!(UsageRecord);

/// Create subscription request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateSubscriptionRequest {
    pub tenant_id: Uuid,
    pub plan_id: Uuid,
    pub payment_method_id: Option<Uuid>,
    pub trial_end: Option<DateTime<Utc>>,
    pub coupon_code: Option<String>,
    pub quantity: Option<i32>,
    pub proration_behavior: Option<String>,
    pub billing_cycle_anchor: Option<DateTime<Utc>>,
    pub metadata: Option<HashMap<String, serde_json::Value>>,
}

/// Update subscription request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct UpdateSubscriptionRequest {
    pub plan_id: Option<Uuid>,
    pub quantity: Option<i32>,
    pub payment_method_id: Option<Uuid>,
    pub coupon_code: Option<String>,
    pub proration_behavior: Option<String>,
    pub billing_cycle_anchor: Option<DateTime<Utc>>,
    pub trial_end: Option<DateTime<Utc>>,
    pub metadata: Option<HashMap<String, serde_json::Value>>,
}

/// Cancel subscription request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CancelSubscriptionRequest {
    pub cancel_immediately: bool,
    pub cancel_at: Option<DateTime<Utc>>,
    pub reason: Option<String>,
    pub prorate: Option<bool>,
    pub invoice_now: Option<bool>,
}

/// Create payment method request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreatePaymentMethodRequest {
    pub tenant_id: Uuid,
    pub external_id: Option<String>,
    pub method_type: String,
    pub is_default: Option<bool>,
    pub billing_address: Option<BillingAddress>,
    pub metadata: Option<HashMap<String, serde_json::Value>>,
}

/// Billing summary for tenant
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BillingSummary {
    pub tenant_id: Uuid,
    pub subscription: Option<Subscription>,
    pub current_plan: Option<SubscriptionPlan>,
    pub payment_methods: Vec<PaymentMethod>,
    pub recent_invoices: Vec<Invoice>,
    pub usage_summary: Option<UsageSummary>,
    pub billing_alerts: Vec<BillingAlert>,
}

/// Usage summary for current period
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageSummary {
    pub period_start: DateTime<Utc>,
    pub period_end: DateTime<Utc>,
    pub usage_metrics: HashMap<String, UsageMetric>,
    pub estimated_cost: Decimal,
    pub currency: Currency,
}

/// Individual usage metric
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageMetric {
    pub name: String,
    pub quantity: Decimal,
    pub unit: String,
    pub unit_cost: Option<Decimal>,
    pub total_cost: Option<Decimal>,
    pub limit: Option<Decimal>,
    pub percentage_used: Option<f64>,
}

/// Billing alert types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BillingAlert {
    pub alert_type: BillingAlertType,
    pub message: String,
    pub severity: AlertSeverity,
    pub created_at: DateTime<Utc>,
}

/// Billing alert types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum BillingAlertType {
    PaymentFailed,
    TrialExpiring,
    UsageLimit,
    InvoiceOverdue,
    PaymentMethodExpiring,
    SubscriptionCancelled,
}

/// Alert severity levels
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AlertSeverity {
    Info,
    Warning,
    Error,
    Critical,
}

/// Billing statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BillingStats {
    pub total_revenue: Decimal,
    pub monthly_recurring_revenue: Decimal,
    pub annual_recurring_revenue: Decimal,
    pub active_subscriptions: u64,
    pub churned_subscriptions: u64,
    pub trial_subscriptions: u64,
    pub average_revenue_per_user: Decimal,
    pub customer_lifetime_value: Decimal,
    pub churn_rate: f64,
    pub currency: Currency,
    pub period_start: DateTime<Utc>,
    pub period_end: DateTime<Utc>,
}
