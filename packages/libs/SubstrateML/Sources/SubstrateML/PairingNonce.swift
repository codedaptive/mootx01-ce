// PairingNonce.swift
//
// Part of the federation pairing handshake; the overview is in PairingHandshake.swift.

import Foundation
import SubstrateTypes

public struct PairingNonce: Sendable, Equatable {
    public let bytes: [UInt8]   // 32 bytes

    public init(bytes: [UInt8]) {
        precondition(bytes.count == 32, "pairing nonce must be 32 bytes")
        self.bytes = bytes
    }

    /// Derive the SplitMix64 seed for shared-family generation.
    /// Mixes the nonce with the lower estate UUID (by sort order)
    /// to produce a 64-bit seed that both estates compute identically.
    public func seedWith(estateA: UUID, estateB: UUID) -> UInt64 {
        // Compare estate UUIDs by their 16 raw bytes, lexicographically. The
        // Rust port compares the same byte arrays; both ports must pick the
        // same lower estate or they derive different shared seeds.
        let aBytes = withUnsafeBytes(of: estateA.uuid) { Array($0) }
        let bBytes = withUnsafeBytes(of: estateB.uuid) { Array($0) }
        let lowerBytes: [UInt8]
        if lexLessOrEqual(aBytes, bBytes) {
            lowerBytes = aBytes
        } else {
            lowerBytes = bBytes
        }
        var h: UInt64 = 0xCBF29CE484222325
        for b in bytes {
            h ^= UInt64(b)
            h = h &* 0x100000001B3
        }
        for b in lowerBytes {
            h ^= UInt64(b)
            h = h &* 0x100000001B3
        }
        return h
    }
}

/// Lexicographic compare on byte arrays, file-scoped helper used
/// by PairingNonce.seedWith. Returns true when `a <= b` under raw
/// byte order.
fileprivate func lexLessOrEqual(_ a: [UInt8], _ b: [UInt8]) -> Bool {
    let n = Swift.min(a.count, b.count)
    for i in 0..<n {
        if a[i] != b[i] { return a[i] < b[i] }
    }
    return a.count <= b.count
}
