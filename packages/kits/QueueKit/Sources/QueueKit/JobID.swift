// JobID.swift
//
// The job identifier: 32 lowercase hex characters, a bare string on the wire.

import Foundation

public struct JobID: Sendable, Hashable, Codable, RawRepresentable {
    public let rawValue: String

    public init(rawValue: String) {
        self.rawValue = rawValue
    }

    /// Create a fresh JobID as a UUID rendered to 32 lowercase hex
    /// characters with no hyphens (QUEUEKIT_INTERFACE § 2).
    public static func generate() -> JobID {
        let uuid = UUID().uuid
        var hex = ""
        for byte in [uuid.0, uuid.1, uuid.2, uuid.3, uuid.4, uuid.5, uuid.6, uuid.7,
                     uuid.8, uuid.9, uuid.10, uuid.11, uuid.12, uuid.13, uuid.14, uuid.15] {
            hex += String(format: "%02x", byte)
        }
        return JobID(rawValue: hex)
    }

    public init(from decoder: Decoder) throws {
        self.rawValue = try decoder.singleValueContainer().decode(String.self)
    }

    public func encode(to encoder: Encoder) throws {
        var c = encoder.singleValueContainer()
        try c.encode(rawValue)
    }
}
