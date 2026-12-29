/// The outcome of a resident reconcile cycle. An export cycle includes conflicts
/// and blocked deletions from its inbound drain and any failed-import retry.
public struct ReconcileReport: Sendable, Equatable {
    /// Drawers written or updated by an import, or notes exported by an export cycle.
    /// An export's count does not include drawers synced by its inbound drain.
    public var syncCount: Int
    /// Conflict events recorded in this cycle; the estate remains authoritative.
    public var conflictsResolved: Int
    /// Vault deletion events reported but NOT applied to the estate.
    public var vaultDeletionsBlocked: Int

    public init(syncCount: Int = 0, conflictsResolved: Int = 0, vaultDeletionsBlocked: Int = 0) {
        self.syncCount = syncCount
        self.conflictsResolved = conflictsResolved
        self.vaultDeletionsBlocked = vaultDeletionsBlocked
    }
}
