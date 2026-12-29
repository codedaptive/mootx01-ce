import Foundation

public struct CommunityEstateSummary: Sendable, Equatable, Identifiable {
    public let id: UUID
    public let name: String
    public let schemaVersion: String

    public init(id: UUID, name: String, schemaVersion: String) {
        self.id = id
        self.name = name
        self.schemaVersion = schemaVersion
    }
}
