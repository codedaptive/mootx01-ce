/// Events emitted by `SyncEngine.subscribe()`.
public enum SyncEvent: Sendable {
    case remoteChangesApplied(count: Int)
    case pushCompleted(receipt: SyncReceipt)
    case peerConnected(identity: String)
    case peerDisconnected(identity: String, reason: String)
    case error(SyncError)
    /// Records held in the schema-skew queue.
    ///
    /// Emitted during pull when inbound records have a schemaVersion GREATER
    /// than the local manifest version (the sender is on a newer schema).
    /// Also emitted from enable() when records still-held in the queue have
    /// a schemaVersion that is still newer than the now-enabled manifest.
    ///
    /// `count` is the number of records currently held — zero is not emitted.
    /// The held records are replayed automatically on the next enable() after
    /// the consumer updates its manifest's schemaVersion to match.
    case recordsHeldForMigration(count: Int)
    /// A CloudKit silent-push notification arrived for this engine's zone
    /// and the engine responded by nudging the poll scheduler.
    ///
    /// Emitted by `CloudKitSyncEngine.handleRemoteNotification(userInfo:)`
    /// BEFORE the nudge fires, so observers can distinguish a push-accelerated
    /// pull from a cadence-scheduled pull.
    ///
    /// This case is CloudKit-only. The None and Federation backends never emit it.
    /// Spec: CONVERGENCEKIT_SPEC.md § 5 B-3 (event stream).
    case remoteWakeReceived
}
