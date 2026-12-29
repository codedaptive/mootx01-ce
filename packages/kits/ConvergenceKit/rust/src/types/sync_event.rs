use super::sync_error::SyncError;
use super::sync_receipt::SyncReceipt;

/// Events emitted by `SyncEngine::subscribe`.
#[derive(Debug, Clone)]
pub enum SyncEvent {
    RemoteChangesApplied { count: usize },
    PushCompleted { receipt: SyncReceipt },
    PeerConnected { identity: String },
    PeerDisconnected { identity: String, reason: String },
    Error(SyncError),
    /// Records held in the schema-skew queue.
    ///
    /// Emitted during pull when inbound records have a `schema_version` greater
    /// than the local manifest version (the sender is on a newer schema). Also
    /// emitted from enable() when records still-held in the queue have a
    /// `schema_version` that is still newer than the now-enabled manifest.
    ///
    /// `count` is the number of records currently held — zero is not emitted.
    /// The held records are replayed automatically on the next `enable()` after
    /// the consumer updates its manifest's `schema_version` to match.
    RecordsHeldForMigration { count: usize },
    /// A CloudKit silent-push notification arrived for the engine's zone and
    /// the engine responded by nudging the poll scheduler. CloudKit is Swift-only
    /// (§ 7 Exempt). This variant exists for vocabulary parity and is never
    /// constructed or matched in Rust.
    RemoteWakeReceived,
}
