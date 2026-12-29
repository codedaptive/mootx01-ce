import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

/// Strength axis — scale-gapped encoding (raw values 0/2/4/6) so
/// future intermediate tiers can slot in semantically without
/// disturbing existing equality or ordering masks. Per spec § 5.6.
/// `Comparable` so retrieval-layer filters such as
/// `tunnel.strength >= .strong` compose without raw-value math.
/// Sentinels: raw values 1, 3, 5 are intentionally `nil`.
public enum TunnelStrength: Int, Sendable, Codable, Comparable {
    case weak = 0
    case normal = 2
    case strong = 4
    case loadBearing = 6

    public static func < (lhs: TunnelStrength, rhs: TunnelStrength) -> Bool {
        lhs.rawValue < rhs.rawValue
    }
}
