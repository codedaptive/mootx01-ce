// Fingerprint256+Wire.swift

import Foundation

extension Fingerprint256 {
    /// 32-byte little-endian wire encoding. Block 0 first, byte
    /// order within each block is little-endian.
    public var wireBytes: [UInt8] {
        var bytes = [UInt8]()
        bytes.reserveCapacity(32)
        for word in [block0, block1, block2, block3] {
            for shift in stride(from: 0, through: 56, by: 8) {
                bytes.append(UInt8((word >> shift) & 0xFF))
            }
        }
        return bytes
    }

    /// Inverse of `wireBytes`. Throws on incorrect length.
    public init(wireBytes bytes: [UInt8]) throws {
        guard bytes.count == 32 else {
            throw Fingerprint256Error.invalidWireLength(bytes.count)
        }
        func word(at start: Int) -> UInt64 {
            var w: UInt64 = 0
            for i in 0..<8 {
                w |= UInt64(bytes[start + i]) << (i * 8)
            }
            return w
        }
        self.init(
            block0: word(at: 0),
            block1: word(at: 8),
            block2: word(at: 16),
            block3: word(at: 24))
    }
}
