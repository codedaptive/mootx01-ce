import Foundation

public struct CommunityMigrationPlan: Sendable, Equatable, Identifiable {
    public let id: UUID
    public let estate: CommunityEstateSummary
    public let sourceVersion: String
    public let targetVersion: String
    public let expectedEffect: String

    public init(
        id: UUID,
        estate: CommunityEstateSummary,
        sourceVersion: String,
        targetVersion: String,
        expectedEffect: String
    ) {
        self.id = id
        self.estate = estate
        self.sourceVersion = sourceVersion
        self.targetVersion = targetVersion
        self.expectedEffect = expectedEffect
    }
}
