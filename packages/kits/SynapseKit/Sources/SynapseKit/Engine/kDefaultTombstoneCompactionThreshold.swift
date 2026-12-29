import Foundation

/// Threshold: when the ratio (tombstoned / total) exceeds this value,
/// compaction is triggered automatically on the next write. Configurable
/// per store instance.
public let kDefaultTombstoneCompactionThreshold: Double = 0.25
