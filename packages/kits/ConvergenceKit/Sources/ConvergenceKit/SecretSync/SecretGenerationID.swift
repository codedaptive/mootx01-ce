import Foundation

/// Identifier for a single immutable sealed generation.
public struct SecretGenerationID: RawRepresentable, Sendable, Codable, Hashable {
    public let rawValue: UUID

    public init(rawValue: UUID) {
        self.rawValue = rawValue
    }

    public init(_ rawValue: UUID) {
        self.rawValue = rawValue
    }
}
