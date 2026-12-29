// APIJSON.swift
//
// The shared JSON encoder for read and control payloads.

import Foundation

// MARK: - JSON encoding helper

/// Shared JSON encoder for read/control payloads.
///
/// Sorted keys make responses byte-stable (testable; cache-friendly); no
/// pretty-printing keeps the wire compact. Dates are never encoded directly —
/// every payload timestamp field is already an ISO-8601 String, so no date
/// strategy is needed (and none is set, to avoid an accidental epoch-float path).
public enum APIJSON {
    /// Encode a Codable payload to compact, key-sorted JSON `Data`.
    ///
    /// - Parameter value: The payload to encode.
    /// - Returns: UTF-8 JSON data.
    /// - Throws: An encoding error if the value is not representable.
    public static func encode<T: Encodable>(_ value: T) throws -> Data {
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.sortedKeys]
        return try encoder.encode(value)
    }
}
