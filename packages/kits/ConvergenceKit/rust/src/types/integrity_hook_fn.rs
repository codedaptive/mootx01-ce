use std::sync::Arc;
use super::applied_batch::AppliedBatch;
use super::sync_error::SyncError;

/// Hook type: a shareable, cloneable sync callback invoked once per pull batch.
/// `Arc<dyn Fn>` is Clone (pointer clone), so `SyncManifest: Clone`.
/// Closures that implement `Fn(&AppliedBatch) -> Result<(), SyncError>` are
/// `Send + Sync` when all captured data is `Send + Sync`.
pub type IntegrityHookFn = Arc<dyn Fn(&AppliedBatch) -> Result<(), SyncError> + Send + Sync>;
