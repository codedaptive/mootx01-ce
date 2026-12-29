import Foundation

public struct CommunityMigrationProgress: Sendable, Equatable {
    public let operationID: UUID
    public let plan: CommunityMigrationPlan
    public let completedUnits: Int
    public let totalUnits: Int

    public init(
        operationID: UUID,
        plan: CommunityMigrationPlan,
        completedUnits: Int,
        totalUnits: Int
    ) {
        self.operationID = operationID
        self.plan = plan
        self.completedUnits = completedUnits
        self.totalUnits = totalUnits
    }
}
