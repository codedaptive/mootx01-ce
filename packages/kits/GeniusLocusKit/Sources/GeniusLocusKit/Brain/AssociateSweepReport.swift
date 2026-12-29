
import Foundation
import LocusKit
import SynapseKit
import CorpusKit

/// Outcome of one `associateSweep` pass.
///
/// Fields mirror the ContradictionHuntReport shape so callers can reason
/// about both passes with consistent vocabulary.
///
/// - `probed`: number of item IDs sampled from the VectorStore (the probe set).
/// - `candidatePairs`: unique proximity pairs found by the two-lane kNN scan
///   before any settled-set filter is applied (within-pass dedup only).
/// - `written`: pairs written as new associations this pass.
/// - `deduplicated`: pairs skipped because an active association already exists
///   (settled-set filter — durable across calls).
public struct AssociateSweepReport: Sendable {
    /// Number of item IDs probed (the recency-ordered probe set).
    public let probed: Int
    /// Unique proximity-candidate pairs found by the two-lane kNN scan.
    public let candidatePairs: Int
    /// Pairs written as new associations this pass.
    public let written: Int
    /// Pairs skipped because an active association already existed.
    public let deduplicated: Int
    /// (probe, lane) scans whose ENTIRE ladder pool was one distance tie
    /// group (rung 4): no clean cut exists,
    /// so the probe contributed zero pairs from that lane rather than a
    /// run-dependent subset. Non-zero values are surfaced on the dream
    /// association line — the disclosure, not a silent absorption.
    public let nonUniqueProbes: Int

    public init(probed: Int, candidatePairs: Int, written: Int,
                deduplicated: Int, nonUniqueProbes: Int = 0) {
        self.probed = probed
        self.candidatePairs = candidatePairs
        self.written = written
        self.deduplicated = deduplicated
        self.nonUniqueProbes = nonUniqueProbes
    }
}
