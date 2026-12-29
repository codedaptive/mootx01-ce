import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

// MARK: - Confidence (cookbook §2.5 bits 24-29)

/// Confidence axis — system posterior. Lives in bits 24–29 of
/// `provenance` (6 bits scale-gapped per cookbook §2.5).
///
/// Five scale-gapped cases: null=0, low=16, medium=32, high=48, verified=56.
/// `Comparable` orders them by raw value.
public enum Confidence: Int, Sendable, Codable, Comparable {
    case null = 0
    case low = 16
    case medium = 32
    case high = 48
    case verified = 56

    public static func < (lhs: Confidence, rhs: Confidence) -> Bool {
        lhs.rawValue < rhs.rawValue
    }
}
