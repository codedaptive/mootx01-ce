import Foundation
import PersistenceKit

/// Per-row counts from one backfill run.
public struct KGFactSearchProjectionBackfillReport: Sendable, Equatable {
    /// Rows examined (those whose searchProjectionVersion differs from the
    /// target version, i.e. rows that need a projection written or refreshed).
    public var scanned: Int = 0
    /// Rows updated (projection written successfully).
    public var updated: Int = 0

    public init() {}
}
