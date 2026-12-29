import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

// MARK: - DriftSeverity

/// How far the reference has drifted from its source since last grounded.
/// Per cookbook § 2.4 bits 6–11. Scale-gapped encoding (raws 0/16/32/48);
/// unrecognised raws fall back to `.none`.
///
/// `Comparable` orders by raw value (increasing severity:
/// none < minor < major < critical).
public enum DriftSeverity: Int, Sendable, Codable, Comparable {
    case none = 0
    case minor = 16
    case major = 32
    case critical = 48

    public static func < (lhs: DriftSeverity, rhs: DriftSeverity) -> Bool {
        lhs.rawValue < rhs.rawValue
    }
}
