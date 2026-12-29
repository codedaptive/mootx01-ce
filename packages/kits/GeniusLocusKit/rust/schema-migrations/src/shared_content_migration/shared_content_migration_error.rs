// The shared-content migration's error and its circuit-breaker identity.

use genius_locus_kit::estate_format::EstateFormatVersion;

use super::state_token::state_token;
use super::SharedContentMigrationState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SharedContentMigrationError {
    NotAdmitted(persistence_kit_schema_migrations::SchemaUpgradeNotAdmitted),
    OrphanedLegacySources {
        ids: Vec<String>,
        state: SharedContentMigrationState,
    },
    VerificationFailed {
        reason: String,
    },
    StorageFailure {
        state: SharedContentMigrationState,
        reason: String,
    },
    InjectedFault {
        after: SharedContentMigrationState,
    },
    InsufficientTrainingCapacity {
        content_count: usize,
        required_bytes: u64,
        budget_bytes: u64,
    },
    BelowCompiledFloor {
        found: EstateFormatVersion,
        floor: EstateFormatVersion,
    },
    UnsupportedFuture {
        found: EstateFormatVersion,
        current: EstateFormatVersion,
    },
    /// The circuit breaker parked this migration after repeated identical
    /// failures. Call `clear_parked_shared_content_migration` or wait for a
    /// version upgrade to allow retries. The moot-mgr respawn loop detects
    /// this case and idles instead of spinning at 100% CPU.
    MigrationParked {
        at_state: SharedContentMigrationState,
        failure_count: usize,
        error: String,
        parked_at: String,
    },
}

impl SharedContentMigrationError {
    /// A brief, stable description used by the circuit breaker to detect
    /// consecutive identical failures. Volatile per-run context (timestamps,
    /// row IDs) is excluded; the error class and first 200 chars of the
    /// reason form a stable identity key.
    pub fn brief_description(&self) -> String {
        match self {
            Self::NotAdmitted(error) => error.to_string(),
            SharedContentMigrationError::OrphanedLegacySources { state, .. } => {
                // state_token yields the camelCase token the record serializes.
                format!("orphanedLegacySources:{}", state_token(*state))
            }
            SharedContentMigrationError::VerificationFailed { reason } => {
                format!("verificationFailed:{}", &reason[..reason.len().min(200)])
            }
            SharedContentMigrationError::StorageFailure { state, reason } => {
                format!(
                    "storageFailure:{}:{}",
                    state_token(*state),
                    &reason[..reason.len().min(200)]
                )
            }
            SharedContentMigrationError::InjectedFault { after } => {
                format!("injectedFault:{}", state_token(*after))
            }
            SharedContentMigrationError::InsufficientTrainingCapacity { .. } => {
                "insufficientTrainingCapacity".to_string()
            }
            SharedContentMigrationError::BelowCompiledFloor { .. } => {
                "belowCompiledFloor".to_string()
            }
            SharedContentMigrationError::UnsupportedFuture { .. } => {
                "unsupportedFuture".to_string()
            }
            SharedContentMigrationError::MigrationParked { .. } => "migrationParked".to_string(),
        }
    }
}
