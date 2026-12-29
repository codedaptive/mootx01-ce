import Foundation
import LocusKit
import PersistenceKit
import SubstrateKernel

// MARK: - DatasetSignatureComputer

/// Pure, stateless computation helpers for dataset signature preimages.
///
/// Kept as a separate enum so the preimage logic can be unit-tested
/// without an actor or live storage backend. All methods are deterministic
/// given the same inputs.
enum DatasetSignatureComputer {

    // MARK: - Byte helpers (big-endian, no Foundation dependency)

    static func appendU32BE(_ out: inout [UInt8], _ v: UInt32) {
        out.append(UInt8((v >> 24) & 0xFF))
        out.append(UInt8((v >> 16) & 0xFF))
        out.append(UInt8((v >> 8)  & 0xFF))
        out.append(UInt8(v         & 0xFF))
    }

    static func appendU64BE(_ out: inout [UInt8], _ v: UInt64) {
        out.append(UInt8((v >> 56) & 0xFF))
        out.append(UInt8((v >> 48) & 0xFF))
        out.append(UInt8((v >> 40) & 0xFF))
        out.append(UInt8((v >> 32) & 0xFF))
        out.append(UInt8((v >> 24) & 0xFF))
        out.append(UInt8((v >> 16) & 0xFF))
        out.append(UInt8((v >> 8)  & 0xFF))
        out.append(UInt8(v         & 0xFF))
    }

    static func appendI64BE(_ out: inout [UInt8], _ v: Int64) {
        appendU64BE(&out, UInt64(bitPattern: v))
    }

    /// Append a u32-BE length prefix followed by the string's UTF-8 bytes.
    static func appendLengthPrefixedUTF8(_ out: inout [UInt8], _ s: String) {
        let bytes = Array(s.utf8)
        appendU32BE(&out, UInt32(bytes.count))
        out += bytes
    }
}
