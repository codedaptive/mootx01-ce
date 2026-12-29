import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

// MARK: - Template mask (ADR-037)

public extension KGFact {
    /// Highest template bit. Bit 63 is the Int64 sign bit and is never assigned.
    static let maximumTemplateBit = 62

    /// The set template bits, ascending. Bit 63 is ignored: it is never assigned.
    var templateBits: [Int] {
        (0...Self.maximumTemplateBit).filter { templateBitmap & (Int64(1) << $0) != 0 }
    }

    /// The mask with each listed bit set, or nil when any bit is outside 0–62.
    /// Encode side of the `template_bits_v1.json` conformance vector.
    static func templateBitmap(forBits bits: [Int]) -> Int64? {
        guard bits.allSatisfy({ (0...maximumTemplateBit).contains($0) }) else { return nil }
        return bits.reduce(Int64(0)) { $0 | (Int64(1) << $1) }
    }
}
