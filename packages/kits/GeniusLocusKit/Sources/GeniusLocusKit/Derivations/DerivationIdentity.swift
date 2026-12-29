import Foundation
import CryptoKit

public enum DerivationIdentity {
    public static func contentDigest(_ text: String) -> String { rawDigest(Data(text.utf8)) }

    public static func rawDigest(_ data: Data) -> String {
        SHA256.hash(data: data).map { String(format: "%02x", $0) }.joined()
    }

    public static func digest(namespace: String, canonicalData: Data) -> String {
        rawDigest(Data((namespace + "\n").utf8) + canonicalData)
    }

    /// Version-one canonical encoding. Arrays retain order; domain set/range
    /// normalization belongs to the typed envelope, not this generic encoder.
    public static func canonicalData<T: Encodable>(_ value: T) throws -> Data {
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.sortedKeys, .withoutEscapingSlashes]
        encoder.dateEncodingStrategy = .millisecondsSince1970
        return try encoder.encode(value)
    }

    public static func resultID(digest: String) throws -> String {
        guard isDigest(digest) else { throw DerivationStoreError.invalid("invalid SHA-256 digest") }
        var bytes = Array(SHA256.hash(data: Data(("moot.derivation-result-id.v1\n" + digest).utf8)).prefix(16))
        bytes[6] = (bytes[6] & 0x0f) | 0x50
        bytes[8] = (bytes[8] & 0x3f) | 0x80
        return UUID(uuid: (bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
                           bytes[8], bytes[9], bytes[10], bytes[11], bytes[12], bytes[13], bytes[14], bytes[15]))
            .uuidString.lowercased()
    }

    static func isDigest(_ value: String) -> Bool {
        value.utf8.count == 64 && value.utf8.allSatisfy { (48...57).contains($0) || (97...102).contains($0) }
    }
}
