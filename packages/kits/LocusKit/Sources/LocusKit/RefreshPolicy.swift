import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

// MARK: - RefreshPolicy

/// How often the reference is re-grounded against its source. Per cookbook
/// § 2.4 bits 0–5. Scale-gapped encoding so future cadences slot in without
/// disturbing existing masks; unrecognised raws fall back to `.none`.
///
/// `Comparable` orders by raw value (increasing refresh aggressiveness:
/// none < monthly < weekly < daily < onDemand < realtime), matching the
/// `AssociationDecayClass` pattern.
public enum RefreshPolicy: Int, Sendable, Codable, Comparable {
    case none = 0
    case monthly = 16
    case weekly = 24
    case daily = 32
    case onDemand = 48
    case realtime = 56

    public static func < (lhs: RefreshPolicy, rhs: RefreshPolicy) -> Bool {
        lhs.rawValue < rhs.rawValue
    }
}
