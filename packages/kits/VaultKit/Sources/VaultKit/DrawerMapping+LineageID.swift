import Foundation
import GeniusLocusKit
import LocusKit

// DrawerMapping.lineageID, the deterministic FNV-1a lineage UUID for a stable source key.
extension DrawerMapping {

    // MARK: - Idempotency helpers

    /// Derive a deterministic `lineageID` from a note's stable source key
    /// so a re-import of the same note supersedes its drawer instead of
    /// duplicating it.
    ///
    /// Uses FNV-1a (128-bit) over the key's UTF-8 bytes. It is non-cryptographic,
    /// stable, and dependency-free, so every implementation derives the same
    /// lineage IDs from the same key. Collision resistance is not a security
    /// property here; a 128-bit space keeps distinct keys in distinct lineages
    /// for any realistic vault.
    public static func lineageID(forStableSourceKey key: String) -> UUID {
        // FNV-1a 128-bit constants (offset basis and prime).
        let offset = (high: UInt64(0x6c62272e07bb0142), low: UInt64(0x62b821756295c58d))
        let prime = (high: UInt64(0x0000000001000000), low: UInt64(0x000000000000013B))
        var h = offset
        for byte in key.utf8 {
            h.low ^= UInt64(byte)
            h = multiply128(h, prime)
        }
        return uuid(fromHigh: h.high, low: h.low)
    }

    /// 128-bit multiply (mod 2^128) of two (high, low) pairs.
    private static func multiply128(
        _ a: (high: UInt64, low: UInt64),
        _ b: (high: UInt64, low: UInt64)
    ) -> (high: UInt64, low: UInt64) {
        // low*low gives the full 128-bit base product; cross terms add into
        // the high word (their overflow beyond 2^128 is discarded mod 2^128).
        let lowProduct = a.low.multipliedFullWidth(by: b.low)
        var high = lowProduct.high
        high = high &+ (a.high &* b.low)
        high = high &+ (a.low &* b.high)
        return (high: high, low: lowProduct.low)
    }

    /// Pack a 128-bit hash into a `UUID`'s 16 bytes (big-endian high then
    /// low). The bytes are used as-is; uniqueness, not RFC-4122 version
    /// semantics, is what the lineage contract needs.
    private static func uuid(fromHigh high: UInt64, low: UInt64) -> UUID {
        func bytes(_ v: UInt64) -> [UInt8] {
            (0..<8).map { UInt8((v >> (56 - $0 * 8)) & 0xFF) }
        }
        let b = bytes(high) + bytes(low)
        return UUID(uuid: (
            b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7],
            b[8], b[9], b[10], b[11], b[12], b[13], b[14], b[15]
        ))
    }
}
