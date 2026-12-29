import GeniusLocusKit
import AriaMCP
import ServingLib

extension LifecycleStateBuilder {

    static func upgradeRequired(
        planID: String, estateID: String, estateName: String, found: EstateFormatVersion?
    ) -> [String: JSONValue] {
        let source = found?.description ?? "none"
        return migrationRequired(plan: MigrationPlanData(
            id: planID,
            estate: EstateSummaryData(id: estateID, name: estateName, schemaVersion: source),
            sourceVersion: source,
            targetVersion: EstateFormatVersion.current.description,
            expectedEffect: "Run mootx01 upgrade with the estate stopped; it brings the estate to this build's format."
        ))
    }
}
