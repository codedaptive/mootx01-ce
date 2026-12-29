import Foundation
import SubstrateTypes

/// Exact timestamp-number handling shared by every sync JSON wire entry point.
/// Foundation does not expose number text and can round a fractional literal to
/// an integer, so timestamp validation must precede JSONDecoder's numeric reads.
package enum SyncWireJSON {
    /// Judges and canonicalizes timestamp payloads before decoding the wire value.
    package static func decode<T: Decodable>(_ type: T.Type, from data: Data) throws -> T {
        try JSONDecoder().decode(type, from: canonicalizeTimestampPayloads(data))
    }

    /// Scans JSON and rewrites only numeric timestamp payloads to integer text.
    /// Other bytes, including whitespace, escapes and unrelated numbers, survive
    /// unchanged. Malformed JSON and refused timestamps throw dataCorrupted.
    package static func canonicalizeTimestampPayloads(_ data: Data) throws -> Data {
        guard String(data: data, encoding: .utf8) != nil else { throw invalidJSON() }
        var scanner = Scanner(bytes: Array(data))
        return try scanner.canonicalize()
    }

    static func timestampSeconds(_ text: ArraySlice<UInt8>) throws -> Int64 {
        let value: Int128
        do {
            value = try JSONWholeNumber.decode(text, in: -9_007_199_254_740_992...9_007_199_254_740_992)
        } catch {
            switch error {
            case .exponentTooLarge: throw refusal("timestamp seconds exponent out of range")
            case .fraction: throw refusal("timestamp seconds must be an integer")
            case .outOfRange: throw refusal("timestamp seconds out of range")
            case .malformed: throw invalidJSON()
            }
        }
        guard let seconds = Int64(exactly: value) else { throw refusal("timestamp seconds out of range") }
        return seconds
    }
}
