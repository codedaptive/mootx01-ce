/// Errors surfaced by ConvergenceKit operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SyncError {
    NotEnabled,
    AlreadyEnabled,
    SchemaMismatch { expected: i32, received: i32 },
    KitMismatch { expected: String, received: String },
    TransportFailure { detail: String },
    DecodingFailure { detail: String },
    EncodingFailure { detail: String },
    PeerUnreachable { identity: String },
    AuthenticationFailed { detail: String },
    UnsupportedTable { name: String },
    SchemaUpgradeRequired { detail: String },
    SchemaNewerThanBuild { detail: String },
    /// The HLC generator's clock cannot advance: its last stamp is physical
    /// `i64::MAX` with logical `i32::MAX`, which has no successor. The
    /// Federation push returns it before any fence purge or send, so the
    /// outbox stays retained. Twin of Swift `hlcCounterExhausted`.
    HlcCounterExhausted,
    // ── Slot-registry errors ──────────────────────────────────────────────
    // These variants are thrown by the CloudKit backend, which is Swift-only
    // (CloudKit has no Rust API). They exist in the Rust error enum so
    // error-handling code and tests can name them without depending on CloudKit.
    //
    // Slot and fence epoch identify the writer across concurrent devices.

    /// This device's (slot, epoch) pair has been superseded: the slot was
    /// evicted and its epoch bumped while the device was inactive. Raised
    /// before any inbound records are applied. Never thrown by Rust code.
    ReenrollRequired {
        slot: i32,
        stale_epoch: i64,
        current_epoch: i64,
    },
    /// All 15 assignable node-ID slots (1–15) are occupied by recently-active
    /// devices. No records are applied. Never thrown by Rust code.
    SlotExhausted { active_count: usize },
}

impl std::error::Error for SyncError {}
