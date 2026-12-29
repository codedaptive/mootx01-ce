// The circuit breaker's record of consecutive identical failures.

use serde::{Deserialize, Serialize};

use super::SharedContentMigrationState;

/// Tracks consecutive identical failures to detect deterministic failure loops.
/// Stored as an optional field in the migration record for backward compatibility:
/// old records deserialize with `circuit_breaker == None` via serde default.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CircuitBreakerState {
    /// Number of consecutive failures at `last_failure_state` with `last_failure_error`.
    #[serde(rename = "failureCount")]
    pub failure_count: usize,
    /// The committed migration state active when the last failure occurred.
    #[serde(rename = "lastFailureState", default)]
    pub last_failure_state: Option<SharedContentMigrationState>,
    /// A brief, stable description of the last failure (for identity matching).
    #[serde(rename = "lastFailureError", default)]
    pub last_failure_error: Option<String>,
    /// ISO8601 timestamp when the circuit breaker parked this migration.
    /// None until the failure threshold is reached.
    #[serde(rename = "parkedAt", default)]
    pub parked_at: Option<String>,
    /// The migration implementation version token active when the park was set.
    /// A version change causes the park to auto-clear on the next run.
    #[serde(rename = "parkedUnderMigrationVersion", default)]
    pub parked_under_migration_version: Option<String>,
}
