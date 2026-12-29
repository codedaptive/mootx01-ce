// SessionID.swift
//
// The claim-session identifier, minted as a lowercase UUID.

import Foundation

public struct SessionID: Sendable, Hashable, Codable, RawRepresentable {
    public let rawValue: String

    public init(rawValue: String) {
        self.rawValue = rawValue
    }

    public static func mint() -> SessionID {
        SessionID(rawValue: UUID().uuidString.lowercased())
    }
}
