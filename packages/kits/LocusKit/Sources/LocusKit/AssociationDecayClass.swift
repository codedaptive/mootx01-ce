import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

// MARK: - AssociationDecayClass

/// How fast an association ages out of relevance. Per cookbook §2.4 bits
/// 12–17. Scale-gapped encoding (raws 0/16/32/48) so future intermediate
/// tiers can slot in without disturbing existing equality or ordering
/// masks; every other raw is an intentional sentinel that falls back to
/// `.pinned`.
///
/// `Comparable` so retrieval/decay-layer filters such as
/// `association.decayClass >= .normal` compose without raw-value math,
/// matching `TunnelStrength` / `ProposalConfidenceBucket`. Ordering runs
/// pinned < slow < normal < fast — increasing decay speed.
public enum AssociationDecayClass: Int, Sendable, Codable, Comparable {
    case pinned = 0
    case slow = 16
    case normal = 32
    case fast = 48

    public static func < (lhs: AssociationDecayClass, rhs: AssociationDecayClass) -> Bool {
        lhs.rawValue < rhs.rawValue
    }
}
