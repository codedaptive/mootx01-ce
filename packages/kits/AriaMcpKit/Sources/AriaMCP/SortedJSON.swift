import Foundation

/// The JSON encoding of every encoded read-snapshot payload: object keys sorted, and `/` written
/// unescaped, the repository's serialized-JSON rule and the same bytes the Rust port writes.
///
/// A plain `JSONEncoder`'s key order is not guaranteed to match between two encodes of the same
/// value, and callers compare the served bytes, so every encoded snapshot payload goes
/// through `encode` here rather than through its own encoder. The fixed fault and
/// fallback bodies are literals and do not pass through it.
enum SortedJSON {
    /// The output formatting `encode` uses.
    static let outputFormatting: JSONEncoder.OutputFormatting = [.sortedKeys, .withoutEscapingSlashes]

    /// `value` encoded by a `JSONEncoder` with `outputFormatting`.
    static func encode<T: Encodable>(_ value: T) throws -> Data {
        let encoder = JSONEncoder()
        encoder.outputFormatting = outputFormatting
        return try encoder.encode(value)
    }
}
