import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

/// Extract a field value as an integer.
/// Per spec § 7.7: "field value as integer, 1 instruction."
///
/// - Parameters:
///   - bitmap: the full Int64 bitmap column value.
///   - shift: right-shift to align the field to bit 0.
///   - mask: low-aligned field mask. Only its popcount, the field width, is used.
@inlinable
public func shiftExtract(_ bitmap: Int64, shift: Int, mask: Int64) -> Int64 {
    // Routes through SubstrateKernel's parametric `BitField.extractField`. `mask`
    // is low-aligned (e.g. 0x3F for a 6-bit field), so the field width is
    // popcount(mask). Constant masks fold popcount to a literal. A zero mask is the
    // "no field" case and yields 0, since BitField's primitive rejects width 0.
    guard mask != 0 else { return 0 }
    return BitField.extractField(bitmap, shift: shift, width: BitField.popcount(mask))
}
