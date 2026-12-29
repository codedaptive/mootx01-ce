// derivation_sync_storage/failure_reporter.rs — FailureReporter, the receiver of observer failures.

use super::DerivationSyncFailure;

/// Receives observer failures synchronously on the process-wide derived-observer driver thread.
pub type FailureReporter = dyn Fn(&DerivationSyncFailure) + Send + Sync;
