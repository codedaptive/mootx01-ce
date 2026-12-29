import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

// MARK: - ProposalConfidenceBucket

/// Coarse confidence bucket for the proposal. Per cookbook §2.4 bits
/// 24–29. Scale-gapped encoding (raws 0/8/16/32/48) so future
/// intermediate buckets can slot in without disturbing existing
/// equality or ordering masks; every other raw is an intentional
/// sentinel that falls back to `.null`.
///
/// `Comparable` so retrieval-layer filters such as
/// `proposal.confidenceBucket >= .high` compose without raw-value
/// math, matching the pattern `KGConfidenceBand` uses in
/// `KGConfidenceBand.swift`.
public enum ProposalConfidenceBucket: Int, Sendable, Codable, Comparable {
    case null = 0
    case low = 8
    case medium = 16
    case high = 32
    case verified = 48

    public static func < (lhs: ProposalConfidenceBucket, rhs: ProposalConfidenceBucket) -> Bool {
        lhs.rawValue < rhs.rawValue
    }
}
