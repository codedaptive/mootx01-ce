import Foundation

extension DenseHit {
    // MARK: - Float distance encoding

    /// Encode a Float distance as an Int32 whose integer order equals the
    /// float order (SPEC B-13f), so rawDistance sorts correctly for signed
    /// distances such as the negated dot product.
    ///
    /// The Float bit pattern read as Int32 is already ordered for
    /// non-negative values (sign bit clear, larger magnitude = larger bits).
    /// A negative value has the sign bit set, so it reads as a negative
    /// Int32, but its magnitude bits run the wrong way; flipping the 31
    /// non-sign bits (`^ 0x7FFF_FFFF`) reverses them, which puts
    /// more-negative floats at smaller integers while keeping every negative
    /// below every non-negative. -0.0 encodes as +0.0 (0) so the two zeros,
    /// equal as floats, are equal as integers. The mapping is a bijection on
    /// all other bit patterns, so `decodeFloatDistance` recovers the value
    /// exactly. The Rust port's `DenseHit::encode_float_distance` is the same
    /// function.
    public static func encodeFloatDistance(_ distance: Float) -> Int32 {
        let bits = Int32(bitPattern: distance.bitPattern)
        if bits == Int32.min { return 0 }            // -0.0: the sign bit alone
        return bits < 0 ? bits ^ 0x7FFF_FFFF : bits
    }

    /// Invert `encodeFloatDistance`. The non-sign-bit flip is its own
    /// inverse and leaves the sign bit set, so a negative raw value decodes
    /// with the same XOR.
    public static func decodeFloatDistance(_ raw: Int32) -> Float {
        let bits = raw < 0 ? raw ^ 0x7FFF_FFFF : raw
        return Float(bitPattern: UInt32(bitPattern: bits))
    }
}
