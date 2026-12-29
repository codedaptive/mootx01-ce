// FeatureNarrowing.swift
//
// Part of the per-stream feature extractors; the overview is in FeatureExtractors.swift.

import Foundation
import SubstrateTypes

// MARK: - Feature narrowing

/// Narrows a scaled feature value into the integer a subhash word carries,
/// with exactly the semantics of Rust's `as` cast,
/// so the same word enters the fingerprint for every input:
///
/// - in range: truncate toward zero (never round: stored fingerprints carry
///   truncated words, so rounding would change them);
/// - NaN: 0;
/// - out of range, including the infinities: saturate at the type's bounds.
///
/// Swift's `Int64(_:)` / `UInt64(_:)` on a floating-point value trap outside
/// the target range, so a NaN or infinite HealthKit/EventKit/sensor value
/// would crash the extractor where the `as` cast saturates. The range checks run in
/// floating point before any conversion. Pinned by the conformance vectors
/// in Tests/SharedVectors/ambient_narrowing.tsv.
enum FeatureNarrowing {
    /// 2^63, exactly representable. `Double(Int64.max)` rounds up to this
    /// value, so every Double at or above it is out of Int64 range and every
    /// Double below it (and at or above -2^63) truncates into range.
    private static let twoPow63: Double = 9_223_372_036_854_775_808
    /// 2^64, exactly representable; the first Double above UInt64's range.
    private static let twoPow64: Double = 18_446_744_073_709_551_616

    /// Rust `x as i64` for an f64 or f32 value.
    static func int64<F: BinaryFloatingPoint>(_ x: F) -> Int64 {
        // Widening Float to Double is exact, so the f32 case narrows the same
        // value Rust's `f32 as i64` narrows.
        let d = Double(x)
        if d.isNaN { return 0 }
        if d >= twoPow63 { return .max }
        if d < -twoPow63 { return .min }
        return Int64(d)
    }

    /// Rust `x as u64` for an f64 or f32 value: negatives (and NaN) give 0.
    static func uint64<F: BinaryFloatingPoint>(_ x: F) -> UInt64 {
        let d = Double(x)
        if d.isNaN || d <= 0 { return 0 }
        if d >= twoPow64 { return .max }
        return UInt64(d)
    }

    /// Rust `x as u64` for a signed integer (`i64` / `i32`): the
    /// two's-complement bits, sign-extended to 64 bits. Swift's `UInt64(_:)`
    /// traps on a negative value instead.
    static func bits(_ x: Int) -> UInt64 {
        UInt64(bitPattern: Int64(x))
    }
}
