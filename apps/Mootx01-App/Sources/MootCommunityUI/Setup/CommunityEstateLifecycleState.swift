import Foundation

public enum CommunityEstateLifecycleState: Sendable, Equatable {
    case checking
    case needsCreation
    case chooseExisting([CommunityEstateSummary])
    case missingKey(estate: CommunityEstateSummary, choices: [CommunityRecoveryChoice])
    case corrupt(estate: CommunityEstateSummary, diagnosis: String, choices: [CommunityRecoveryChoice])
    case incompatible(estate: CommunityEstateSummary, reason: String)
    case migrationRequired(CommunityMigrationPlan)
    case migrating(CommunityMigrationProgress)
    case ready(CommunityEstateReceipt)
    case cancelled(resumable: Bool)
    case blocked(reason: String)
}
