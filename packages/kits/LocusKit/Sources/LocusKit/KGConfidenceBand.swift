import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

/// Coarse confidence band for the fact. Per spec § 5.6. Scale-gapped
/// encoding with one near-zero cluster (`.unknown` / `.low` /
/// `.medium` at raws 0/1/2) and a gap before `.high` (raw 4) and
/// `.certain` (raw 6); sentinels at raws 3, 5 are intentionally
/// `nil` so a future `veryHigh` tier can slot between `.high` and
/// `.certain` without renumbering.
///
/// `Comparable` so retrieval-layer filters such as
/// `fact.confidenceBand >= .high` compose without raw-value math.
/// Distinct from `Confidence` on the provenance bitmap — that axis
/// describes the *source* of a drawer, this axis describes the
/// *extractor*'s belief in the fact.
public enum KGConfidenceBand: Int, Sendable, Codable, Comparable {
    case unknown = 0
    case low = 1
    case medium = 2
    case high = 4
    case certain = 6

    public static func < (lhs: KGConfidenceBand, rhs: KGConfidenceBand) -> Bool {
        lhs.rawValue < rhs.rawValue
    }
}
