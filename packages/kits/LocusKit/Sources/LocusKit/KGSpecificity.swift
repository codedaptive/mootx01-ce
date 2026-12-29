import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

/// How specific the fact's claim is along the entity-to-instance
/// spectrum. Per spec § 5.6. Scale-gapped encoding (raws 0/2/4/6) so
/// future intermediate tiers can slot in semantically without
/// disturbing existing equality or ordering masks. Sentinels at raws
/// 1, 3, 5 are intentionally `nil`.
///
/// `Comparable` so retrieval-layer filters such as
/// `fact.specificity >= .specific` compose without raw-value math,
/// matching the pattern `TunnelStrength` uses in
/// `TunnelOperational.swift`.
public enum KGSpecificity: Int, Sendable, Codable, Comparable {
    case general = 0
    case domain = 2
    case specific = 4
    case instance = 6

    public static func < (lhs: KGSpecificity, rhs: KGSpecificity) -> Bool {
        lhs.rawValue < rhs.rawValue
    }
}
