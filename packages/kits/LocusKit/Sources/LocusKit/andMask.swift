import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

/// Packed-layout field-extraction helpers per cookbook § 2.8.
///
/// LocusKit stores three packed Int64 bitmaps per drawer (adjective,
/// operational, provenance). The recall evaluator reads typed fields
/// out of those packed bitmaps via three functions: `andMask` (this file),
/// `thresholdCompare` (thresholdCompare.swift) and `shiftExtract` (shiftExtract.swift).
///
/// These are NOT math primitives. They are domain-layout accessors:
/// they read named bit fields out of a single Int64 according to the
/// cookbook § 2.8 packing rules. They have no algorithm to prove and
/// no platform optimization to gate — each compiles to one or two
/// Swift instructions and is `@inlinable` so the evaluator's hot path
/// is a single instruction sequence per row.
///
/// The math primitives (XOR, popcount, Hamming, OR-reduction, SimHash,
/// SHA-256, etc.) live in the substrate packages (SubstrateTypes, SubstrateKernel,
/// SubstrateML) at Fingerprint256 width, where they participate in the conformance
/// gate and the platform-kernel dispatch (cookbook § 4.4). Code needing these
/// operations constructs a Fingerprint256 and calls the substrate directly. The
/// three files hold only these field accessors.

/// Test whether the field at `mask` equals `expected`.
/// Delegates to `BitField.maskedEquals(bitmap, mask:expected:)` —
/// semantically `(bitmap & mask) == expected`.
/// Per spec § 7.7: "field equality on contiguous fields, 1 instruction."
///
/// - Parameters:
///   - bitmap: the full Int64 bitmap column value.
///   - mask: bitmask isolating the field (e.g. `0xF` for bits 0–3).
///   - expected: the field's expected value, already aligned to the
///     field's bit position (NOT pre-shifted; the mask and expected
///     share the same bit range, as `BitField.maskedEquals` requires).
@inlinable
public func andMask(_ bitmap: Int64, mask: Int64, expected: Int64) -> Bool {
    // Delegates to SubstrateKernel's `BitField.maskedEquals` (conformance-gated,
    // CRC 0x54f6c65f), the one implementation of `(bitmap & mask) == expected`.
    BitField.maskedEquals(bitmap, mask: mask, expected: expected)
}
