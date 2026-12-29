//! `SyncEngineEntry`: A paired sync engine and its human-readable backend label.

use super::*;

/// A paired sync engine and its human-readable backend label.
///
/// Stored in `EstateCoordinator::sync_engines[handle]`. The `backend_name` is
/// set once at registration and is immutable for the engine's lifetime on that
/// handle. Re-registering replaces the entry entirely.
pub struct SyncEngineEntry {
    /// The active sync engine, erased to the `SyncEngine` trait object.
    pub engine: Box<dyn SyncEngine>,
    /// Human-readable backend label: "none", "cloudkit", or "federation".
    /// Callers supply this because Rust trait objects cannot recover the
    /// concrete type name from a `Box<dyn SyncEngine>`.
    pub backend_name: String,
}
