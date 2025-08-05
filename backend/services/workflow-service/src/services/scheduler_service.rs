//! ADX CORE Workflow Service - Scheduler Service
//!
//! This service provides comprehensive workflow scheduling capabilities including
//! cron-based scheduling, one-time scheduling, recurring schedules, and schedule management.

use crate::config::Config;
use crate::services::{DependencyHealth, HealthStatus, Service, ServiceHealth, ServiceMetrics, WorkflowService};
use crate::temporal::TemporalClient;
use crate::utils::error::SchedulerError;
use crate::utils::helpers::{create_audit_entry, AuditAction, AuditContext};
use crate::utils::metrics::Timer;
use crate::utils::validation::{validate_cron_expression, ValidationResult};
use async_trait::async_trait;
use chrono::{DateTime, Duration, TimeZone, Utc};
use cron::Schedule;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::str::FromStr;
use std::sync::{Arc, RwLock};
use std::time::Instant;
use tokio::time::{interval, sleep};
use tracing::{debug, error, info, warn};
use uuid::Uuid;

/// Scheduler service for managing workflow schedules
pub struct SchedulerService {
    workflow_service: Arc<WorkflowService>,
    temporal_client: Arc<TemporalClient>,
    config: Arc<Config>,
    schedules: Arc<RwLock<HashMap<Uuid, WorkflowSchedule>>>,
    active_schedules: Arc<RwLock<HashMap<Uuid, ScheduleExecution>>>,
    start_time: Instant,
    scheduler_running: Arc<RwLock<bool>>,
}

impl SchedulerService {
    /// Create a new scheduler service
    pub fn new(
        workflow_service: Arc<WorkflowService>,
        temporal_client: Arc<TemporalClient>,
        config: Arc<Config>,
    ) -> Self {
        Self {
            workflow_service,
            temporal_client,
            config,
            schedules: Arc::new(RwLock::new(HashMap::new())),
            active_schedules: Arc::new(RwLock::new(HashMap::new())),
            start_time: Instant::now(),
            scheduler_running: Arc::new(RwLock::new(false)),
        }
    }

    /// Start the scheduler
    pub async fn start_scheduler(&self) -> Result<(), SchedulerError> {
        {
            let mut running = self.scheduler_running.write().unwrap();
            if *running {
                return Err(SchedulerError::Internal("Scheduler is already running".to_string()));
            }
            *running = true;
        }

        info!("Starting workflow scheduler");

        // Start the main scheduler loop
        self.start_scheduler_loop().await?;

        // Start cleanup task for completed executions
        self.start_cleanup_task().await?;

        info!("Workflow scheduler started successfully");
        Ok(())
    }

    /// Stop the scheduler
    pub async fn stop_scheduler(&self) -> Result<(), SchedulerError> {
        {
            let mut running = self.scheduler_running.write().unwrap();
            *running = false;
        }

        info!("Stopping workflow scheduler");

        // Cancel all active schedule executions
        let active_schedules = {
            let active = self.active_schedules.read().unwrap();
            active.clone()
        };

        for (schedule_id, execution) in active_schedules {
            if let Err(e) = self.cancel_schedule_execution(schedule_id, &execution).await {
                error!("Failed to cancel schedule execution {}: {}", schedule_id, e);
            }
        }

        info!("Workflow scheduler stopped");
        Ok(())
    }

    /// Start the main scheduler loop
    async fn start_scheduler_loop(&self) -> Result<(), SchedulerError> {
        let schedules = self.schedules.clone();
        let active_schedules = self.active_schedules.clone();
        let workflow_service = self.workflow_service.clone();
        let scheduler_running = self.scheduler_running.clone();

        tokio::spawn(async move {
            let mut interval = interval(std::time::Duration::from_secs(60)); // Check every minute

            loop {
                interval.tick().await;

                // Check if scheduler should continue running
                {
                    let running = scheduler_running.read().unwrap();
                    if !*running {
                        break;
                    }
                }

                let now = Utc::now();
                let schedules_copy = {
                    let schedules_read = schedules.read().unwrap();
                    schedules_read.clone()
                };

                for (schedule_id, schedule) in schedules_copy {
                    if !schedule.enabled {
                        continue;
                    }

                    // Check if schedule should be triggered
                    if let Ok(should_trigger) = Self::should_trigger_schedule(&schedule, now) {
                        if should_trigger {
                            // Check if already running (for non-concurrent schedules)
                            if !schedule.allow_concurrent {
                                let active = active_schedules.read().unwrap();
                                if active.contains_key(&schedule_id) {
                                    debug!("Skipping schedule {} - already running and concurrent execution disabled", schedule_id);
                                    continue;
                                }
                            }

                            // Trigger the schedule
                            if let Err(e) = Self::trigger_schedule_internal(
                                &schedule,
                                &workflow_service,
                                &active_schedules,
                            ).await {
                                error!("Failed to trigger schedule {}: {}", schedule_id, e);
                            }
                        }
                    }
                }
            }

            info!("Scheduler loop stopped");
        });

        Ok(())
    }

    /// Start cleanup task for completed executions
    async fn start_cleanup_task(&self) -> Result<(), SchedulerError> {
        let active_schedules = self.active_schedules.clone();
        let scheduler_running = self.scheduler_running.clone();

        tokio::spawn(async move {
            let mut interval = interval(std::time::Duration::from_secs(300)); // Cleanup every 5 minutes

            loop {
                interval.tick().await;

                // Check if scheduler should continue running
                {
                    let running = scheduler_running.read().unwrap();
                    if !*running {
                        break;
                    }
                }

                // Clean up completed executions
                let mut active = active_schedules.write().unwrap();
                let before_count = active.len();

                active.retain(|_id, execution| {
                    // Remove executions that completed more than 1 hour ago
                    if let Some(completed_at) = execution.completed_at {
                        let one_hour_ago = Utc::now() - Duration::hours(1);
                        completed_at > one_hour_ago
                    } else {
                        true // Keep running executions
                    }
                });

                let after_count = active.len();
                if before_count != after_count {
                    debug!("Cleaned up {} completed schedule executions", before_count - after_count);
                }
            }

            info!("Cleanup task stopped");
        });

        Ok(())
    }

    /// Check if a schedule should be triggered
    fn should_trigger_schedule(
        schedule: &WorkflowSchedule,
        now: DateTime<Utc>,
    ) -> Result<bool, SchedulerError> {
        match &schedule.schedule_type {
            ScheduleType::Cron { expression, timezone } => {
                let schedule_cron = Schedule::from_str(expression)
                    .map_err(|e| SchedulerError::InvalidCron {
                        expression: expression.clone(),
                    })?;

                // Convert to the specified timezone
                let tz = timezone.parse::<chrono_tz::Tz>()
                    .map_err(|_| SchedulerError::Internal(format!("Invalid timezone: {}", timezone)))?;

                let now_in_tz = now.with_timezone(&tz);

                // Check if we're within the trigger window (last minute)
                let last_minute = now_in_tz - Duration::minutes(1);

                // Get upcoming execution times in the last minute
                let upcoming = schedule_cron.after(&last_minute);
                if let Some(next_time) = upcoming.take(1).next() {
                    let next_utc = next_time.with_timezone(&Utc);
                    // Trigger if the next execution time is in the past minute
                    Ok(next_utc <= now && next_utc > now - Duration::minutes(1))
                } else {
                    Ok(false)
                }
            }
            ScheduleType::OneTime { execute_at } => {
                // Trigger if execution time has passed and it hasn't been triggered yet
                Ok(*execute_at <= now && schedule.last_triggered_at.is_none())
            }
            ScheduleType::Recurring { interval_seconds, .. } => {
                // Check if enough time has passed since last trigger
                if let Some(last_triggered) = schedule.last_triggered_at {
                    let next_trigger = last_triggered + Duration::seconds(*interval_seconds as i64);
                    Ok(now >= next_trigger)
                } else {
                    // First execution
                    Ok(true)
                }
            }
        }
    }

    /// Trigger a schedule internally
    async fn trigger_schedule_internal(
        schedule: &WorkflowSchedule,
        workflow_service: &Arc<WorkflowService>,
        active_schedules: &Arc<RwLock<HashMap<Uuid, ScheduleExecution>>>,
    ) -> Result<(), SchedulerError> {
        let execution_id = Uuid::new_v4();
        let started_at = Utc::now();

        info!("Triggering schedule: {} ({})", schedule.name, schedule.id);

        // Create execution record
        let execution = ScheduleExecution {
            id: execution_id,
            schedule_id: schedule.id,
            started_at,
            completed_at: None,
            status: ExecutionStatus::Running,
            workflow_execution_id: None,
            error_message: None,
        };

        // Add to active executions
        {
            let mut active = active_schedules.write().unwrap();
            active.insert(schedule.id, execution.clone());
        }

        // Start workflow execution asynchronously
        let schedule_clone = schedule.clone();
        let workflow_service_clone = workflow_service.clone();
        let active_schedules_clone = active_schedules.clone();

        tokio::spawn(async move {
            let result = Self::execute_scheduled_workflow(
                &schedule_clone,
                &workflow_service_clone,
                execution_id,
            ).await;

            // Update execution status
            let mut active = active_schedules_clone.write().unwrap();
            if let Some(execution) = active.get_mut(&schedule_clone.id) {
                execution.completed_at = Some(Utc::now());
                match result {
                    Ok(workflow_execution_id) => {
                        execution.status = ExecutionStatus::Completed;
                        execution.workflow_execution_id = Some(workflow_execution_id);
                        info!("Schedule {} completed successfully", schedule_clone.id);
                    }
                    Err(e) => {
                        execution.status = ExecutionStatus::Failed;
                        execution.error_message = Some(e.to_string());
                        error!("Schedule {} failed: {}", schedule_clone.id, e);
                    }
                }
            }
        });

        Ok(())
    }

    /// Execute a scheduled workflow
    async fn execute_scheduled_workflow(
        schedule: &WorkflowSchedule,
        workflow_service: &Arc<WorkflowService>,
        execution_id: Uuid,
    ) -> Result<String, SchedulerError> {
        let _timer = Timer::start("schedule_execution");

        // Prepare workflow input with schedule context
        let mut workflow_input = schedule.workflow_input.clone();

        // Add schedule metadata to input
        if let serde_json::Value::Object(ref mut obj) = workflow_input {
            obj.insert("_schedule_id".to_string(), serde_json::Value::String(schedule.id.to_string()));
            obj.insert("_schedule_name".to_string(), serde_json::Value::String(schedule.name.clone()));
            obj.insert("_execution_id".to_string(), serde_json::Value::String(execution_id.to_string()));
            obj.insert("_triggered_at".to_string(), serde_json::Value::String(Utc::now().to_rfc3339()));
        }

        // Start the workflow
        let workflow_execution_id = workflow_service
            .start_workflow(
                schedule.tenant_id,
                schedule.workflow_id,
                workflow_input,
                schedule.timeout_seconds.map(std::time::Duration::from_secs),
            )
            .await
            .map_err(|e| SchedulerError::ExecutionFailed {
                reason: format!("Failed to start workflow: {}", e),
            })?;

        info!("Started workflow {} for schedule {}", workflow_execution_id, schedule.id);
        Ok(workflow_execution_id)
    }

    /// Cancel a schedule execution
    async fn cancel_schedule_execution(
        &self,
        schedule_id: Uuid,
        execution: &ScheduleExecution,
    ) -> Result<(), SchedulerError> {
        info!("Cancelling schedule execution: {}", schedule_id);

        // If there's a workflow execution, try to cancel it
        if let Some(ref workflow_execution_id) = execution.workflow_execution_id {
            if let Err(e) = self.workflow_service.cancel_workflow_execution(workflow_execution_id).await {
                warn!("Failed to cancel workflow execution {}: {}", workflow_execution_id, e);
            }
        }

        // Remove from active executions
        {
            let mut active = self.active_schedules.write().unwrap();
            active.remove(&schedule_id);
        }

        Ok(())
    }

    /// Create a new workflow schedule
    pub async fn create_schedule(
        &self,
        tenant_id: Uuid,
        schedule: CreateScheduleRequest,
    ) -> Result<WorkflowSchedule, SchedulerError> {
        // Validate schedule
        self.validate_schedule(&schedule)?;

        let schedule_id = Uuid::new_v4();
        let now = Utc::now();

        let workflow_schedule = WorkflowSchedule {
            id: schedule_id,
            tenant_id,
            name: schedule.name,
            description: schedule.description,
            workflow_id: schedule.workflow_id,
            workflow_input: schedule.workflow_input,
            schedule_type: schedule.schedule_type,
            enabled: schedule.enabled.unwrap_or(true),
            allow_concurrent: schedule.allow_concurrent.unwrap_or(false),
            max_retries: schedule.max_retries.unwrap_or(0),
            timeout_seconds: schedule.timeout_seconds,
            created_at: now,
            updated_at: now,
            last_triggered_at: None,
            next_trigger_at: self.calculate_next_trigger(&schedule.schedule_type, now)?,
        };

        // Store the schedule
        {
            let mut schedules = self.schedules.write().unwrap();
            schedules.insert(schedule_id, workflow_schedule.clone());
        }

        // Create audit entry
        let audit_context = AuditContext::new(None, Some(tenant_id))
            .with_schedule(schedule_id);
        let audit_entry = create_audit_entry(
            AuditAction::ScheduleCreated,
            audit_context,
            format!("Schedule '{}' created", workflow_schedule.name),
        );

        info!("Created schedule: {} ({})", workflow_schedule.name, schedule_id);
        Ok(workflow_schedule)
    }

    /// Update an existing workflow schedule
    pub async fn update_schedule(
        &self,
        tenant_id: Uuid,
        schedule_id: Uuid,
        update: UpdateScheduleRequest,
    ) -> Result<WorkflowSchedule, SchedulerError> {
        let mut schedules = self.schedules.write().unwrap();
        let schedule = schedules
            .get_mut(&schedule_id)
            .ok_or_else(|| SchedulerError::NotFound { id: schedule_id })?;

        // Verify tenant access
        if schedule.tenant_id != tenant_id {
            return Err(SchedulerError::NotFound { id: schedule_id });
        }

        let now = Utc::now();

        // Update fields
        if let Some(name) = update.name {
            schedule.name = name;
        }
        if let Some(description) = update.description {
            schedule.description = description;
        }
        if let Some(workflow_input) = update.workflow_input {
            schedule.workflow_input = workflow_input;
        }
        if let Some(schedule_type) = update.schedule_type {
            // Validate new schedule type
            self.validate_schedule_type(&schedule_type)?;
            schedule.schedule_type = schedule_type.clone();
            schedule.next_trigger_at = self.calculate_next_trigger(&schedule_type, now)?;
        }
        if let Some(enabled) = update.enabled {
            schedule.enabled = enabled;
        }
        if let Some(allow_concurrent) = update.allow_concurrent {
            schedule.allow_concurrent = allow_concurrent;
        }
        if let Some(max_retries) = update.max_retries {
            schedule.max_retries = max_retries;
        }
        if let Some(timeout_seconds) = update.timeout_seconds {
            schedule.timeout_seconds = timeout_seconds;
        }

        schedule.updated_at = now;

        let updated_schedule = schedule.clone();
        drop(schedules);

        // Create audit entry
        let audit_context = AuditContext::new(None, Some(tenant_id))
            .with_schedule(schedule_id);
        let audit_entry = create_audit_entry(
            AuditAction::ScheduleUpdated,
            audit_context,
            format!("Schedule '{}' updated", updated_schedule.name),
        );

        info!("Updated schedule: {} ({})", updated_schedule.name, schedule_id);
        Ok(updated_schedule)
    }

    /// Delete a workflow schedule
    pub async fn delete_schedule(
        &self,
        tenant_id: Uuid,
        schedule_id: Uuid,
    ) -> Result<(), SchedulerError> {
        // Cancel any active execution
        {
            let active = self.active_schedules.read().unwrap();
            if let Some(execution) = active.get(&schedule_id) {
                if let Err(e) = self.cancel_schedule_execution(schedule_id, execution).await {
                    warn!("Failed to cancel active execution for schedule {}: {}", schedule_id, e);
                }
            }
        }

        // Remove the schedule
        let schedule = {
            let mut schedules = self.schedules.write().unwrap();
            schedules.remove(&schedule_id)
        };

        let schedule = schedule.ok_or_else(|| SchedulerError::NotFound { id: schedule_id })?;

        // Verify tenant access
        if schedule.tenant_id != tenant_id {
            return Err(SchedulerError::NotFound { id: schedule_id });
        }

        // Create audit entry
        let audit_context = AuditContext::new(None, Some(tenant_id))
            .with_schedule(schedule_id);
        let audit_entry = create_audit_entry(
            AuditAction::ScheduleDeleted,
            audit_context,
            format!("Schedule '{}' deleted", schedule.name),
        );

        info!("Deleted schedule: {} ({})", schedule.name, schedule_id);
        Ok(())
    }

    /// Get a workflow schedule by ID
    pub async fn get_schedule(
        &self,
        tenant_id: Uuid,
        schedule_id: Uuid,
    ) -> Result<WorkflowSchedule, SchedulerError> {
        let schedules = self.schedules.read().unwrap();
        let schedule = schedules
            .get(&schedule_id)
            .ok_or_else(|| SchedulerError::NotFound { id: schedule_id })?;

        // Verify tenant access
        if schedule.tenant_id != tenant_id {
            return Err(SchedulerError::NotFound { id: schedule_id });
        }

        Ok(schedule.clone())
    }

    /// List workflow schedules for a tenant
    pub async fn list_schedules(
        &self,
        tenant_id: Uuid,
        enabled_only: Option<bool>,
    ) -> Result<Vec<WorkflowSchedule>, SchedulerError> {
        let schedules = self.schedules.read().unwrap();
        let filtered_schedules: Vec<WorkflowSchedule> = schedules
            .values()
            .filter(|s| s.tenant_id == tenant_id)
            .filter(|s| {
                if let Some(enabled) = enabled_only {
                    s.enabled == enabled
                } else {
                    true
                }
            })
            .cloned()
            .collect();

        Ok(filtered_schedules)
    }

    /// Trigger a schedule manually
    pub async fn trigger_schedule(
        &self,
        tenant_id: Uuid,
        schedule_id: Uuid,
    ) -> Result<String, SchedulerError> {
        let schedule = {
            let schedules = self.schedules.read().unwrap();
            schedules
                .get(&schedule_id)
                .ok_or_else(|| SchedulerError::NotFound { id: schedule_id })?
                .clone()
        };

        // Verify tenant access
        if schedule.tenant_id != tenant_id {
            return Err(SchedulerError::NotFound { id: schedule_id });
        }

        // Check if concurrent execution is allowed
        if !schedule.allow_concurrent {
            let active = self.active_schedules.read().unwrap();
            if active.contains_key(&schedule_id) {
                return Err(SchedulerError::AlreadyActive { id: schedule_id });
            }
        }

        // Trigger the schedule
        Self::trigger_schedule_internal(&schedule, &self.workflow_service, &self.active_schedules).await?;

        // Create audit entry
        let audit_context = AuditContext::new(None, Some(tenant_id))
            .with_schedule(schedule_id);
        let audit_entry = create_audit_entry(
            AuditAction::ScheduleTriggered,
            audit_context,
            format!("Schedule '{}' manually triggered", schedule.name),
        );

        info!("Manually triggered schedule: {} ({})", schedule.name, schedule_id);
        Ok("Schedule triggered successfully".to_string())
    }

    /// Get schedule execution status
    pub async fn get_schedule_execution(
        &self,
        tenant_id: Uuid,
        schedule_id: Uuid,
    ) -> Result<Option<ScheduleExecution>, SchedulerError> {
        // Verify schedule exists and tenant access
        let schedule = self.get_schedule(tenant_id, schedule_id).await?;

        let active = self.active_schedules.read().unwrap();
        Ok(active.get(&schedule_id).cloned())
    }

    /// Validate schedule configuration
    fn validate_schedule(&self, schedule: &CreateScheduleRequest) -> Result<(), SchedulerError> {
        // Validate name
        if schedule.name.is_empty() || schedule.name.len() > 255 {
            return Err(SchedulerError::Internal("Schedule name must be 1-255 characters".to_string()));
        }

        // Validate schedule type
        self.validate_schedule_type(&schedule.schedule_type)?;

        // Validate timeout
        if let Some(timeout) = schedule.timeout_seconds {
            if timeout == 0 || timeout > 86400 {
                return Err(SchedulerError::Internal("Timeout must be between 1 and 86400 seconds".to_string()));
            }
        }

        // Validate max retries
        if let Some(retries) = schedule.max_retries {
            if retries > 10 {
                return Err(SchedulerError::Internal("Max retries cannot exceed 10".to_string()));
            }
        }

        Ok(())
    }

    /// Validate schedule type
    fn validate_schedule_type(&self, schedule_type: &ScheduleType) -> Result<(), SchedulerError> {
        match schedule_type {
            ScheduleType::Cron { expression, timezone } => {
                validate_cron_expression(expression)
                    .map_err(|_| SchedulerError::InvalidCron { expression: expression.clone() })?;

                // Validate timezone
                timezone.parse::<chrono_tz::Tz>()
                    .map_err(|_| SchedulerError::Internal(format!("Invalid timezone: {}", timezone)))?;
            }
            ScheduleType::OneTime { execute_at } => {
                if *execute_at <= Utc::now() - Duration::minutes(1) {
                    return Err(SchedulerError::Internal("One-time schedule execution time must be in the future".to_string()));
                }
            }
            ScheduleType::Recurring { interval_seconds, .. } => {
                if *interval_seconds < 60 || *interval_seconds > 86400 * 7 {
                    return Err(SchedulerError::Internal("Recurring interval must be between 60 seconds and 7 days".to_string()));
                }
            }
        }
        Ok(())
    }

    /// Calculate next trigger time for a schedule
    fn calculate_next_trigger(
        &self,
        schedule_type: &ScheduleType,
        from_time: DateTime<Utc>,
    ) -> Result<Option<DateTime<Utc>>, SchedulerError> {
        match schedule_type {
            ScheduleType::Cron { expression, timezone } => {
                let schedule = Schedule::from_str(expression)
                    .map_err(|_| SchedulerError::InvalidCron { expression: expression.clone() })?;

                let tz = timezone.parse::<chrono_tz::Tz>()
                    .map_err(|_| SchedulerError::Internal(format!("Invalid timezone: {}", timezone)))?;

                let from_time_tz = from_time.with_timezone(&tz);
                let next_time = schedule.upcoming(tz).take(1).next();

                Ok(next_time.map(|t| t.with_timezone(&Utc)))
            }
            ScheduleType::OneTime { execute_at } => {
                Ok(Some(*execute_at))
            }
            ScheduleType::Recurring { interval_seconds, .. } => {
                Ok(Some(from_time + Duration::seconds(*interval_seconds as i64)))
            }
        }
    }
}

#[async_trait]
impl Service for SchedulerService {
    fn name(&self) -> &'static str {
        "scheduler-service"
    }

    async fn initialize(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        info!("Initializing scheduler service");
        self.start_scheduler().await?;
        Ok(())
    }

    async fn shutdown(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        info!("Shutting down scheduler service");
        self.stop_scheduler().await?;
        Ok(())
    }

    async fn health_check(&self) -> Result<ServiceHealth, Box<dyn std::error::Error + Send + Sync>> {
        let mut dependencies = Vec::new();

        // Check Temporal dependency
        let temporal_start = Instant::now();
        let temporal_status = match self.temporal_client.health_check().await {
            Ok(_) => HealthStatus::Healthy,
            Err(_) => HealthStatus::Unhealthy,
        };
        dependencies.push(DependencyHealth {
            name: "temporal".to_string(),
            status: temporal_status,
            response_time_ms: Some(temporal_start.elapsed().as_millis() as u64),
        });

        // Check if scheduler is running
        let scheduler_running = {
            let running = self.scheduler_running.read().unwrap();
            *running
        };

        let overall_status = if scheduler_running && matches!(temporal_status, HealthStatus::Healthy) {
            HealthStatus::Healthy
        } else if scheduler_running || matches!(temporal_status, HealthStatus::Healthy) {
            HealthStatus::Degraded
        } else {
            HealthStatus::Unhealthy
        };

        Ok(ServiceHealth {
            service_name: self.name().to_string(),
            status: overall_status,
            message: Some(format!("Scheduler running: {}", scheduler_running)),
            last_check: chrono::Utc::now(),
            dependencies,
        })
    }

    async fn metrics(&self) -> Result<ServiceMetrics, Box<dyn std::error::Error + Send + Sync>> {
        let uptime = self.start_time.elapsed();
        let schedules_count = {
            let schedules = self.schedules.read().unwrap();
            schedules.len() as u64
        };
        let active_executions = {
            let active = self.active_schedules.read().unwrap();
            active.len() as u32
        };

        Ok(ServiceMetrics {
            service_name: self.name().to_string(),
            uptime_seconds: uptime.as_secs(),
            request_count: schedules_count,
            error_count: 0, // Would be tracked separately
            success_rate: 1.0, // Would be calculated from actual metrics
            average_response_time_ms: 0.0, // Would be tracked separately
            active_operations: active_executions,
        })
    }
}

/// Workflow schedule definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowSchedule {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub name: String,
    pub description: String,
    pub workflow_id: Uuid,
    pub workflow_input: serde_json::Value,
    pub schedule_type: ScheduleType,
    pub enabled: bool,
    pub allow_concurrent: bool,
    pub max_retries: u32,
    pub timeout_seconds: Option<u64>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub last_triggered_at: Option<DateTime<Utc>>,
    pub next_trigger_at: Option<DateTime<Utc>>,
}

/// Schedule execution record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduleExecution {
    pub id: Uuid,
    pub schedule_id: Uuid,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub status: ExecutionStatus,
    pub workflow_execution_id: Option<String>,
    pub error_message: Option<String>,
}

/// Execution status
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionStatus {
    Running,
    Completed,
    Failed,
    Cancelled,
}

/// Schedule type definition
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ScheduleType {
    Cron {
        expression: String,
        timezone: String,
    },
    OneTime {
        execute_at: DateTime<Utc>,
    },
    Recurring {
        interval_seconds: u32,
        max_executions: Option<u32>,
    },
}

/// Request to create a new schedule
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateScheduleRequest {
    pub name: String,
    pub description: String,
    pub workflow_id: Uuid,
    pub workflow_input: serde_json::Value,
    pub schedule_type: ScheduleType,
    pub enabled: Option<bool>,
    pub allow_concurrent: Option<bool>,
    pub max_retries: Option<u32>,
    pub timeout_seconds: Option<u64>,
}

/// Request to update a schedule
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateScheduleRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub workflow_input: Option<serde_json::Value>,
    pub schedule_type: Option<ScheduleType>,
    pub enabled: Option<bool>,
    pub allow_concurrent: Option<bool>,
    pub max_retries: Option<u32>,
    pub timeout_seconds: Option<u64>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::WorkflowService;

    fn create_test_scheduler_service() -> SchedulerService {
        let config = Arc::new(Config::default());
        let workflow_service = Arc::new(WorkflowService::new_mock());
        let temporal_client = Arc::new(TemporalClient::new_mock());

        SchedulerService::new(workflow_service, temporal_client, config)
    }

    #[tokio::test]
    async fn test_scheduler_service_creation() {
        let service = create_test_scheduler_service();
        assert_eq!(service.name(), "scheduler-service");
    }

    #[tokio::test]
    async fn test_health_check() {
        let service = create_test_scheduler_service();
        let health = service.health_check().await.unwrap();
        assert_eq!(health.service_name, "scheduler-service");
    }

    #[test]
    fn test_cron_schedule_validation() {
        let service = create_test_scheduler_service();

        let valid_cron = ScheduleType::Cron {
            expression: "0 0 * * *".to_string(),
            timezone: "UTC".to_string(),
        };
        assert!(service.validate_schedule_type(&valid_cron).is_ok());

        let invalid_cron = ScheduleType::Cron {
            expression: "invalid cron".to_string(),
            timezone: "UTC".to_string(),
        };
        assert!(service.validate_schedule_type(&invalid_cron).is_err());
    }

    #[test]
    fn test_one_time_schedule_validation() {
        let service = create_test_scheduler_service();

        let future_time = Utc::now() + Duration::hours(1);
        let valid_onetime = ScheduleType::OneTime {
            execute_at: future_time,
        };
        assert!(service.validate_schedule_type(&valid_onetime).is_ok());

        let past_time = Utc::now() - Duration::hours(1);
        let invalid_onetime = ScheduleType::OneTime {
            execute_at: past_time,
        };
        assert!(service.validate_schedule_type(&invalid_onetime).is_err());
    }

    #[test]
    fn test_recurring_schedule_validation() {
        let service = create_test_scheduler_service();

        let valid_recurring = ScheduleType::Recurring {
            interval_seconds: 3600, // 1 hour
            max_executions: Some(10),
        };
        assert!(service.validate_schedule_type(&valid_recurring).is_ok());

        let invalid_recurring = ScheduleType::Recurring {
            interval_seconds: 30, // Too short
            max_executions: None,
        };
        assert!(service.validate_schedule_type(&invalid_recurring).is_err());
    }

    #[test]
    fn test_should_trigger_schedule_cron() {
        let now = Utc::now();
        let schedule = WorkflowSchedule {
            id: Uuid::new_v4(),
            tenant_id: Uuid::new_v4(),
            name: "Test Schedule".to_string(),
            description: "Test".to_string(),
            workflow_id: Uuid::new_v4(),
            workflow_input: serde_json::json!({}),
            schedule_type: ScheduleType::Cron {
                expression: "* * * * *".to_string(), // Every minute
                timezone: "UTC".to_string(),
            },
            enabled: true,
            allow_concurrent: false,
            max_retries: 0,
            timeout_seconds: None,
            created_at: now,
            updated_at: now,
            last_triggered_at: None,
            next_trigger_at: None,
        };

        // This would require more complex testing with specific times
        // For now, just test that the function doesn't panic
        let result = SchedulerService::should_trigger_schedule(&schedule, now);
        assert!(result.is_ok());
    }
}
