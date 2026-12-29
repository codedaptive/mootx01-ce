import LocusKitSchemaMigrations

extension UpgradeCommand {
    static func kgFactIdentityBackfillLine(_ report: KGFactIdentityBackfillReport) -> String {
        guard report.scanned > 0 else { return "  ✓ kg_facts identity columns: nothing to backfill" }
        return "  ✓ kg_facts identity backfill: \(report.scanned) scanned — "
            + "addedBy \(report.hostIdentities), foreignSourceKey \(report.foreignPalaceKeys), "
            + "foreignRecordID \(report.tripleIDs), local anchors kept \(report.localDrawerIDs) "
            + "(sensitivity inherited \(report.inheritanceApplied)), unclassified \(report.unclassified)"
    }
}
