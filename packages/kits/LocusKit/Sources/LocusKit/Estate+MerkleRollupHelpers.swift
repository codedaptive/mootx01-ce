import Foundation
import MootProductIdentity
import OSLog
import PersistenceKit
import SubstrateLib
import SubstrateTypes
import SubstrateKernel

extension Estate {
    // MARK: - Helpers

    /// Extract a text value from a TypedValue, handling both .text and
    /// .uuid forms (SQLite read-back can return either).
    static func textValue(_ v: TypedValue?) -> String? {
        switch v {
        case .text(let s): return s
        case .uuid(let u): return u.uuidString
        case .none, .some(.null): return nil
        default: return nil
        }
    }

    /// Convert a drawer string ID to a deterministic UUID.
    /// Returns the UUID when the id is UUID text
    /// (`RowKeyDerivation.uuid(fromText:)`: 36 bytes, hyphenated,
    /// LOCUSKIT_SPEC B-7c); otherwise derives a stable UUID from SHA-256 of
    /// the string (first 16 bytes with UUID v5 version and variant bits set).
    /// Must stay in lockstep with `RowKeyDerivation.deterministicRowKey(from:)`.
    static func deterministicUUID(from stringId: String) -> UUID {
        if let uuid = RowKeyDerivation.uuid(fromText: stringId) {
            return uuid
        }
        let hash = SHA256.hash(Array(stringId.utf8))
        var bytes = Array(hash.prefix(16))
        // Set version nibble (byte 6 high nibble) to 5 (name-based SHA-1
        // by convention, repurposed here for deterministic derivation).
        bytes[6] = (bytes[6] & 0x0F) | 0x50
        // Set variant bits (byte 8 high 2 bits) to 10.
        bytes[8] = (bytes[8] & 0x3F) | 0x80
        return UUID(uuid: (
            bytes[0], bytes[1], bytes[2], bytes[3],
            bytes[4], bytes[5], bytes[6], bytes[7],
            bytes[8], bytes[9], bytes[10], bytes[11],
            bytes[12], bytes[13], bytes[14], bytes[15]
        ))
    }
}
