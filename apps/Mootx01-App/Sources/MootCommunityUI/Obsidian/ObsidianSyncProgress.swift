import Foundation

// MARK: - ObsidianSyncProgress

/// CONTRACT-05: Outstanding work as of the current synchronization pass.
/// Daemon-supplied; the model renders it without recomputing totals.
public struct ObsidianSyncProgress: Sendable, Equatable {
    /// Records not yet synchronized in the current pass.
    public let pendingCount: Int
    /// Total records in scope for the current pass.
    public let totalCount: Int

    public init(pendingCount: Int, totalCount: Int) {
        self.pendingCount = pendingCount
        self.totalCount = totalCount
    }
}
