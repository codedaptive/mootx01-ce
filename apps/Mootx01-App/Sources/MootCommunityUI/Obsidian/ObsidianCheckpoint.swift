import Foundation

// MARK: - ObsidianCheckpoint

/// CONTRACT-05: The daemon's record of the last successful synchronization
/// checkpoint. Provided by the daemon; the model displays it verbatim.
public struct ObsidianCheckpoint: Sendable, Equatable {
    /// When the last successful sync completed. Injected from the daemon;
    /// the model never reads a clock to derive this value.
    public let timestamp: Date
    /// Number of records confirmed synchronized at this checkpoint.
    public let recordCount: Int

    public init(timestamp: Date, recordCount: Int) {
        self.timestamp = timestamp
        self.recordCount = recordCount
    }
}
