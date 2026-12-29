import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit

/// What one convergence pass did. Every `kg_fact_canonical_values` row is counted exactly once.
public struct CanonicalPayloadConvergenceReport: Sendable, Equatable {
    /// Rows read.
    public var examined = 0
    /// Rust-format rows rewritten in the shared format.
    public var rewritten = 0
    /// Rows already in the shared format; left unchanged.
    public var current = 0
    /// Every other row (neither format, an earlier-format value the upgrade
    /// cannot convert or whose identity columns disagree with it, or a
    /// non-text fact id); left unchanged, and readers skip it.
    public var unreadable = 0
    public init() {}
}
