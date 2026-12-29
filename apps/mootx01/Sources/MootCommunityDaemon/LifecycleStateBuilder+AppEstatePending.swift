import GeniusLocusKit
import ServingLib

extension LifecycleStateBuilder {
    static func appEstatePending(
        planID: String, estateID: String, estateName: String
    ) -> [String: JSONValue] {
        migrationRequired(plan: MigrationPlanData(
            id: planID,
            estate: EstateSummaryData(id: estateID, name: estateName, schemaVersion: "none"),
            sourceVersion: "none",
            targetVersion: EstateFormatVersion.current.description,
            expectedEffect: CommunityAppEstatePending.expectedEffect
        ))
    }
}
