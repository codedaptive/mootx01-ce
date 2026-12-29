import Foundation
import GeniusLocusKit
import PersistenceKit

/// What one backfill pass did. Every acceptance pointer is counted exactly once.
public struct DerivationQualityRankBackfillReport: Sendable, Equatable {
    /// Acceptance pointers read.
    public var examined = 0
    /// Accepted results given their pointer's rank.
    public var backfilled = 0
    /// Accepted results that already carried it; left unchanged.
    public var current = 0
    /// Pointers whose result row is gone (a discard or retraction that
    /// arrived by sync); nothing to write, and the receiver restores the work
    /// key from its survivors.
    public var missing = 0
    public init() {}
}
