// BotLink+SerializeStdout.swift
//
// Serializes an outcome's JSON value for stdout.

import Foundation

extension BotLink {
    /// Serialize the outcome's JSON value for stdout: one line, sorted keys
    /// (deterministic), slashes unescaped.
    ///
    /// - Parameter json: the JSON value (object or array).
    /// - Returns: the serialized string, or a shaped serialization-failure
    ///   object as a last resort (never non-JSON stdout).
    public static func serializeStdout(_ json: Any) -> String {
        guard JSONSerialization.isValidJSONObject(json),
              let data = try? JSONSerialization.data(
                withJSONObject: json,
                options: [.sortedKeys, .withoutEscapingSlashes]
              ) else {
            return #"{"error":"internal: stdout value not serializable","ok":false}"#
        }
        return String(decoding: data, as: UTF8.self)
    }
}
