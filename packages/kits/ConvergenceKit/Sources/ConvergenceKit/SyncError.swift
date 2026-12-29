/// Errors surfaced by ConvergenceKit operations.
public enum SyncError: Error, Sendable, Equatable {
    case notEnabled
    case alreadyEnabled
    case schemaMismatch(expected: Int, received: Int)
    case kitMismatch(expected: String, received: String)
    case transportFailure(detail: String)
    case decodingFailure(detail: String)
    case encodingFailure(detail: String)
    case peerUnreachable(identity: String)
    case authenticationFailed(detail: String)
    case unsupportedTable(name: String)
    /// A remote record's `recordName` could not be parsed as a UUID.
    /// Fabricating a fresh UUID from a corrupt `recordName` would create a
    /// phantom local row that desynchronises on every subsequent sync round.
    /// The record is quarantined: the pull loop counts it as a conflict,
    /// logs it, and continues to the next record rather than aborting the batch.
    case corruptRemoteIdentity(recordName: String)

    // ── Slot-registry errors ────────────────────────────────────────────────
    // CloudKit-only. Slot and fence epoch identify the writer across concurrent devices.

    /// This device's (slot, epoch) pair has been superseded: the slot was
    /// evicted and its epoch bumped while this device was inactive.
    ///
    /// Recovery: the engine re-claims a fresh slot, re-mints pending outbox
    /// HLCs under the new nodeID, then resumes the pull cycle. No inbound
    /// records are applied until re-enrollment is complete — applying records
    /// with the old (colliding) nodeID would produce LWW ties that different
    /// replicas resolve differently.
    ///
    /// Signature matches CONVERGENCEKIT_INTERFACE.md §4.
    case reenrollRequired(slot: Int, staleEpoch: Int, currentEpoch: Int)

    /// All 15 assignable node-ID slots (1–15) are occupied by recently-active
    /// devices, so the claim fails with this error. It reaches the caller rather
    /// than being dropped: hitting the 15-machine ceiling is an operational
    /// signal that warrants attention.
    ///
    /// Signature matches CONVERGENCEKIT_INTERFACE.md §4.
    case slotExhausted(activeCount: Int)

    /// The HLC generator refused a stamp because its last stamp has no
    /// representable successor (`HLCError.counterExhausted`: physical
    /// Int64.max with logical Int32.max). Thrown by `OutboxStore.remintAll`,
    /// the CloudKit push heartbeat and the Federation push. Both ports return
    /// it: in the same state the Rust Federation push returns
    /// `SyncError::HlcCounterExhausted`.
    case hlcCounterExhausted
    case schemaUpgradeRequired(detail: String)
    case schemaNewerThanBuild(detail: String)
}
