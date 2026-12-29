import EngramLib
import Foundation
import IntellectusLib
import PersistenceKit
import SubstrateML
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

public extension Estate {
    /// Shared refusal text for adjective corrections on every non-active drawer.
    private static let inactiveAdjectiveCorrectionReason =
        "adjective correction refused: the drawer is not active"

    /// Require active state before an adjective correction reaches the audit gate.
    ///
    /// State occupies the low six bits; raw 0 is active. Check the masked raw
    /// directly so undeclared states are refused and reported without decoding.
    internal static func requireActiveAdjectiveCorrection(_ adjectiveBitmap: Int64) throws {
        let raw = Int(adjectiveBitmap & 63)
        guard raw == State.active.rawValue else {
            throw LocusKitError.disciplineViolation(
                from: raw,
                to: raw,
                reason: inactiveAdjectiveCorrectionReason
            )
        }
    }
}
