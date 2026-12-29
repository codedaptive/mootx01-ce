// Fingerprint256+Bits.swift

import Foundation

extension Fingerprint256 {
    /// Single-bit accessor. `index` in 0..<256.
    public func testBit(at index: Int) -> Bool { return self.bit(at: index) }

    /// Returns a copy with the bit at `index` set to `on`.
    /// `index` in 0..<256.
    ///
    /// Callers do `fp = fp.with(bit: i)` or
    /// `fp = fp.with(bit: i, set: false)`.
    @inlinable
    public func with(bit index: Int, set on: Bool = true) -> Fingerprint256 {
        precondition((0..<256).contains(index), "fingerprint bit index out of range")
        let mask = UInt64(1) << UInt64(index % 64)
        switch index / 64 {
        case 0:
            return Fingerprint256(
                block0: on ? (block0 | mask) : (block0 & ~mask),
                block1: block1, block2: block2, block3: block3)
        case 1:
            return Fingerprint256(
                block0: block0,
                block1: on ? (block1 | mask) : (block1 & ~mask),
                block2: block2, block3: block3)
        case 2:
            return Fingerprint256(
                block0: block0, block1: block1,
                block2: on ? (block2 | mask) : (block2 & ~mask),
                block3: block3)
        default:
            return Fingerprint256(
                block0: block0, block1: block1, block2: block2,
                block3: on ? (block3 | mask) : (block3 & ~mask))
        }
    }

    /// Bit-indexed access. `index` in 0..<256. Bit 0 is the
    /// least-significant bit of `block0`.
    public func bit(at index: Int) -> Bool {
        precondition((0..<256).contains(index),
                     "fingerprint bit index out of range")
        let block: UInt64
        switch index / 64 {
        case 0: block = block0
        case 1: block = block1
        case 2: block = block2
        default: block = block3
        }
        return (block >> (index % 64)) & 1 == 1
    }

    /// Returns the `UInt64` for block `index` in 0..<4.
    public func block(at index: Int) -> UInt64 {
        switch index {
        case 0: return block0
        case 1: return block1
        case 2: return block2
        case 3: return block3
        default:
            preconditionFailure("fingerprint block index out of range")
        }
    }

    /// Constructs a `Fingerprint256` from a 256-bit array of bits.
    /// Bit `n` of input lands at index `n` of the fingerprint.
    public static func fromBits(_ bits: [Bool]) -> Fingerprint256 {
        precondition(bits.count == 256,
                     "fingerprint requires exactly 256 bits")
        var b = [UInt64](repeating: 0, count: 4)
        for i in 0..<256 where bits[i] {
            b[i / 64] |= (UInt64(1) << (i % 64))
        }
        return Fingerprint256(
            block0: b[0], block1: b[1], block2: b[2], block3: b[3])
    }
}
