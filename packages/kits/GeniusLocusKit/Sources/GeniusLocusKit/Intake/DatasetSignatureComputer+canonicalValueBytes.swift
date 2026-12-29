import Foundation
import LocusKit
import PersistenceKit
import SubstrateKernel

extension DatasetSignatureComputer {
    // MARK: Canonical value bytes

    /// Encode a `TypedValue` to its canonical byte representation.
    ///
    /// The encoding is a type tag followed by a value-specific payload.
    /// Big-endian integers throughout, so the encoding is platform-independent.
    ///
    /// Tag assignments:
    ///   0x00  null
    ///   0x01  bool   — 1 payload byte (0x01 = true, 0x00 = false)
    ///   0x02  int    — 8 bytes i64 BE
    ///   0x03  bitmap — 8 bytes i64 BE (same wire as int; tag is distinct)
    ///   0x04  float  — 8 bytes u64 BE (f64.bitPattern; NaN bit-patterns
    ///                  are preserved — two NaN values are only equal if they
    ///                  have identical bit patterns, which is correct for a
    ///                  content fingerprint)
    ///   0x05  text   — u32 BE length + UTF-8 bytes
    ///   0x06  blob   — u32 BE length + raw bytes
    ///   0x07  uuid   — 16 bytes in RFC 4122 byte order (big-endian)
    ///   0x08  timestamp — 8 bytes i64 BE (seconds since Unix epoch,
    ///                     truncated; see note below)
    ///   0x09  json   — u32 BE length + raw JSON bytes
    ///   0x0A  hlc    — 8 bytes u64 BE (HLC.packed)
    ///   0x0B  fingerprint — 32 bytes (Fingerprint256.toBytes())
    ///   0x0C  array  — u32 BE element count + recursive encoding
    ///
    /// Timestamp note: Swift `Date.timeIntervalSince1970` is truncated to
    /// `Int64` (seconds), so sub-second values are lost. In practice, dataset
    /// rows use INTEGER / TEXT / REAL column types; timestamp values in dataset
    /// tables are uncommon in v1.
    static func canonicalValueBytes(_ value: TypedValue) -> [UInt8] {
        var out = [UInt8]()
        switch value {
        case .null:
            out.append(0x00)

        case .bool(let b):
            out.append(0x01)
            out.append(b ? 0x01 : 0x00)

        case .int(let i):
            out.append(0x02)
            appendI64BE(&out, i)

        case .bitmap(let i):
            // Same wire encoding as .int but distinct tag (0x03 vs 0x02)
            // so int(7) ≠ bitmap(7) in the fingerprint.
            out.append(0x03)
            appendI64BE(&out, i)

        case .float(let d):
            // f64 bit-pattern as u64 BE.
            // NaN bit-patterns are preserved exactly so two distinct NaN payloads
            // hash differently (correct for content fingerprints).
            out.append(0x04)
            appendU64BE(&out, d.bitPattern)

        case .text(let s):
            out.append(0x05)
            let bytes = Array(s.utf8)
            appendU32BE(&out, UInt32(bytes.count))
            out += bytes

        case .blob(let data):
            out.append(0x06)
            let bytes = [UInt8](data)
            appendU32BE(&out, UInt32(bytes.count))
            out += bytes

        case .uuid(let u):
            // RFC 4122 big-endian 16 bytes. Swift UUID.uuid is a tuple
            // of 16 UInt8 values in big-endian field order.
            out.append(0x07)
            let m = u.uuid
            out += [m.0, m.1, m.2, m.3, m.4, m.5, m.6, m.7,
                    m.8, m.9, m.10, m.11, m.12, m.13, m.14, m.15]

        case .timestamp(let d):
            // Encode as i64 seconds since Unix epoch (truncated). Sub-second
            // precision is lost; see the full note in the function doc comment.
            out.append(0x08)
            appendI64BE(&out, Int64(d.timeIntervalSince1970))

        case .json(let data):
            out.append(0x09)
            let bytes = [UInt8](data)
            appendU32BE(&out, UInt32(bytes.count))
            out += bytes

        case .hlc(let h):
            // HLC.packed is u64 (physicalTime in lower 40 bits, logicalCount
            // in bits 40–55, nodeID in bits 56–63). Big-endian 8 bytes.
            out.append(0x0A)
            appendU64BE(&out, h.packed)

        case .fingerprint(let f):
            out.append(0x0B)
            out += f.toBytes()

        case .array(let elements):
            out.append(0x0C)
            appendU32BE(&out, UInt32(elements.count))
            for elem in elements {
                out += canonicalValueBytes(elem)
            }
        }
        return out
    }
}
