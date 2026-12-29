import AriaMCPWire
import Foundation
import ServingLib

/// The argument readers the decoder shares: required text, optional arrays,
/// objects and string arrays, the `topics` value, and the invalid-argument
/// error they raise.
extension AriaV2DataMobilityRequest {
    /// The `topics` argument as sent (nil when omitted), checked against its values.
    static func topicsMode(_ decoder: AriaV2ArgumentDecoder) throws -> String? {
        let topics = try decoder.optionalString("topics")
        guard ["cycle", "now"].contains(topics ?? "cycle") else { throw invalid("topics", "topics must be cycle or now.") }
        return topics
    }

    static func decoder(_ arguments: JSONValue, _ keys: Set<String>) throws -> AriaV2ArgumentDecoder { try .init(arguments, allowedKeys: keys) }
    static func text(_ decoder: AriaV2ArgumentDecoder, _ key: String) throws -> String {
        let value = try decoder.requireString(key).trimmingCharacters(in: .whitespacesAndNewlines)
        guard !value.isEmpty else { throw invalid(key, "Argument '\(key)' must not be empty.") }
        return value
    }
    static func optionalArray(_ decoder: AriaV2ArgumentDecoder, _ key: String) throws -> [JSONValue]? {
        guard let value = decoder.arguments[key] else { return nil }
        guard let array = value.arrayValue else { throw invalid(key, "Argument '\(key)' must be an array.") }
        return array
    }
    static func optionalObject(_ decoder: AriaV2ArgumentDecoder, _ key: String) throws -> JSONValue? {
        guard let value = decoder.arguments[key] else { return nil }
        guard value.objectValue != nil else { throw invalid(key, "Argument '\(key)' must be an object.") }
        return value
    }
    static func optionalStringArray(_ decoder: AriaV2ArgumentDecoder, _ key: String) throws -> [String]? {
        guard let values = try optionalArray(decoder, key) else { return nil }
        return try values.map { value in
            guard let string = value.stringValue, !string.isEmpty else {
                throw invalid(key, "Argument '\(key)' entries must be non-empty strings.")
            }
            return string
        }
    }
    static func invalid(_ path: String, _ message: String) -> JSONRPCError { AriaV2InvalidArgument(path: path, message: message).jsonRPCError }
}
