import Foundation
import MootProductIdentity
import LocusKit
import PersistenceKit
import PersistenceKitSQLite

extension TwentyRowEstateFixture {

    // MARK: - Deterministic identity

    /// Stable UUID-shaped id from a readable label, so a consumer can name a
    /// fixture row across runs. Same mixing construction as
    /// `LocusKitTests.TestStorage.tid`: FNV-1a as a mixing primitive with byte
    /// scattering across all 16 output bytes, then the v4 version and variant
    /// nibbles forced so the result parses as a UUID. Capture requires a UUID
    /// row identity, so a bare label will not do.
    public static func stableID(_ label: String) -> String {
        var bytes = [UInt8](repeating: 0, count: 16)
        var h: UInt64 = 0xcbf29ce484222325
        for (index, byte) in Array(label.utf8).enumerated() {
            h ^= UInt64(byte); h = h &* 0x100000001b3
            bytes[index % 16] ^= UInt8(h & 0xff)
            bytes[(index + 7) % 16] ^= UInt8((h >> 32) & 0xff)
        }
        for index in 0..<16 {
            h ^= UInt64(bytes[index]); h = h &* 0x100000001b3
            bytes[index] = bytes[index] &+ UInt8(h & 0xff)
        }
        bytes[6] = (bytes[6] & 0x0f) | 0x40
        bytes[8] = (bytes[8] & 0x3f) | 0x80
        let hex = bytes.map { String(format: "%02x", $0) }.joined()
        let a = hex.prefix(8)
        let b = hex.dropFirst(8).prefix(4)
        let c = hex.dropFirst(12).prefix(4)
        let d = hex.dropFirst(16).prefix(4)
        let e = hex.dropFirst(20).prefix(12)
        return "\(a)-\(b)-\(c)-\(d)-\(e)"
    }

    /// Fixed instant used as `now` for the generator's opens and captures and as
    /// every fact's `filedAt`, so rows carry no run-dependent value.
    /// 2026-01-01T00:00:00Z.
    static let fixedFactInstant = Date(timeIntervalSince1970: 1_767_225_600)
}
