import Foundation
import LocusKit
import PersistenceKit

/// What one recall time convergence pass did.
public struct RecallTimeConvergenceReport: Sendable, Equatable {
    /// Recall-trace rows in the estate.
    public var examined = 0
    /// Whole-second rows rewritten in the millisecond form.
    public var rewritten = 0
    /// Rows of the whole-second length whose text the reader refuses; left
    /// unchanged.
    public var unreadable = 0
    public init() {}
}
