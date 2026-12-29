// AuditValue.swift

import Foundation

/// Typed audit value. Fields can be bitmaps (UInt64), strings,
/// fingerprints, or integers. A missing value is `nil` at the AuditEntry
/// level, which marks the capture / retract boundary.
///
/// Wire format: externally-tagged single-key object with camelCase
/// variant names. Example outputs:
///
///   {"bitmap": 42}
///   {"string": "hello"}
///   {"fingerprint": {"block0": 1, ...}}
///   {"integer": -1}
///
/// The custom Codable below emits the externally-tagged shape above.
/// Swift's synthesized encoding would use positional `_0` keys instead.
public enum AuditValue: Hashable, Sendable, Codable {
    case bitmap(UInt64)
    case string(String)
    case fingerprint(Fingerprint256)
    case integer(Int64)

    private enum CodingKeys: String, CodingKey {
        case bitmap, string, fingerprint, integer
    }

    // Arbitrary keys keep unknown tags visible when checking object cardinality;
    // a container keyed only by CodingKeys would hide them from allKeys.
    private struct DecodingKey: CodingKey, Equatable {
        let stringValue: String
        var intValue: Int? { nil }

        init?(stringValue: String) { self.stringValue = stringValue }
        init?(intValue: Int) { return nil }
    }

    /// Decodes exactly one known tag with a non-null value of its declared type.
    /// Extra keys, including unknown keys, are rejected.
    public init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: DecodingKey.self)
        guard container.allKeys.count == 1,
              let key = container.allKeys.first,
              let variant = CodingKeys(rawValue: key.stringValue) else {
            throw DecodingError.dataCorrupted(.init(codingPath: decoder.codingPath,
                debugDescription: "AuditValue must have exactly one of: bitmap, string, fingerprint, integer"))
        }
        // decode (not decodeIfPresent) rejects null for every tagged value.
        switch variant {
        case .bitmap: self = .bitmap(try container.decode(UInt64.self, forKey: key))
        case .string: self = .string(try container.decode(String.self, forKey: key))
        case .fingerprint: self = .fingerprint(try container.decode(Fingerprint256.self, forKey: key))
        case .integer: self = .integer(try container.decode(Int64.self, forKey: key))
        }
    }

    /// Encodes as the externally tagged single-key object shown above.
    public func encode(to encoder: Encoder) throws {
        var container = encoder.container(keyedBy: CodingKeys.self)
        switch self {
        case .bitmap(let v):       try container.encode(v, forKey: .bitmap)
        case .string(let v):       try container.encode(v, forKey: .string)
        case .fingerprint(let v):  try container.encode(v, forKey: .fingerprint)
        case .integer(let v):      try container.encode(v, forKey: .integer)
        }
    }
}
