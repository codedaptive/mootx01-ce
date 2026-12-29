// HyperplaneFamily+CanonicalHash.swift

import Foundation

extension HyperplaneFamily {
    /// Stable 64-bit hash of the family's content, used for audit
    /// trails when a pairing is established or dissolved. FNV-1a
    /// over the canonical wire serialization: blockIndex (1 byte),
    /// inputBitLength (4 bytes BE), then for each of the 64
    /// planes the positiveMask and negativeMask words BE.
    public func canonicalHash() -> UInt64 {
        var h: UInt64 = 0xCBF29CE484222325
        func mix(_ b: UInt8) {
            h ^= UInt64(b)
            h = h &* 0x100000001B3
        }
        mix(UInt8(truncatingIfNeeded: self.blockIndex))
        let len = UInt32(self.inputBitLength)
        for shift in stride(from: 24, through: 0, by: -8) {
            mix(UInt8((len >> shift) & 0xFF))
        }
        for plane in self.planes {
            for w in plane.positiveMask {
                for shift in stride(from: 56, through: 0, by: -8) {
                    mix(UInt8((w >> shift) & 0xFF))
                }
            }
            for w in plane.negativeMask {
                for shift in stride(from: 56, through: 0, by: -8) {
                    mix(UInt8((w >> shift) & 0xFF))
                }
            }
        }
        return h
    }
}
