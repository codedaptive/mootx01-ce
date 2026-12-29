// Fingerprint256+ByteAliases.swift

import Foundation

extension Fingerprint256 {
    /// Alias for `wireBytes`, used by tier contribution fingerprint code
    /// (§ 12.3).
    public func toBytes() -> [UInt8] { return self.wireBytes }

    /// Adapter alias for `init(wireBytes:)`, returning nil on
    /// invalid length rather than throwing. Used by code that
    /// prefers an optional return to throws.
    public static func fromBytes(_ bytes: [UInt8]) -> Fingerprint256? {
        return try? Fingerprint256(wireBytes: bytes)
    }
}
