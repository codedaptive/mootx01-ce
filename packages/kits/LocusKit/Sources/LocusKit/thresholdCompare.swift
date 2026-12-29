import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

/// Test whether a field satisfies a threshold condition.
/// Extracts the field at `mask`/`shift` then compares with `op`.
/// Per spec § 7.7: "cluster membership on gradient-ordered fields,
/// 1 instruction (after AND-mask)."
///
/// - Parameters:
///   - bitmap: the full Int64 bitmap column value.
///   - mask: bitmask isolating the field. Only its popcount, the field width, is used.
///   - shift: right-shift that moves the field to the integer's low bits, e.g.
///     `shift: 18` for the trust field (bits 18–23).
///   - op: comparison operator.
///   - value: threshold value to compare against (in field-natural units,
///     i.e. after the shift has been applied).
@inlinable
public func thresholdCompare(
    _ bitmap: Int64,
    mask: Int64,
    shift: Int,
    op: ThresholdOp,
    value: Int64
) -> Bool {
    // Only popcount(mask), the field width, is used. The field's position comes
    // from `shift` (e.g. `0x3F << 18` with `shift: 18` for trust). BitField returns
    // the low-aligned field value, the shape the threshold compares against.
    // A zero mask yields field 0.
    let field = mask == 0 ? 0 : BitField.extractField(bitmap, shift: shift, width: BitField.popcount(mask))
    switch op {
    case .lessThan:            return field < value
    case .lessThanOrEqual:     return field <= value
    case .greaterThanOrEqual:  return field >= value
    }
}
