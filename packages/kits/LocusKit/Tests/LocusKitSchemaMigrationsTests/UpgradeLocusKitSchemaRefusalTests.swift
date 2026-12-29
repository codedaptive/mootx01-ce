import Foundation
import Testing
import LocusKit
import LocusKitSchemaMigrations
import PersistenceKit
import PersistenceKitSchemaMigrations

@Suite struct UpgradeLocusKitSchemaRefusalTests {
    @Test(arguments: [
        UpgradeCase(stored: 25, empty: false, admitted: false, target: 25,
            outcome: .notAdmitted, calls: []),
        UpgradeCase(stored: 25, empty: false, admitted: true, target: 25,
            outcome: .report(25), calls: ["currentSchemaVersion LocusKit"]),
        UpgradeCase(stored: 0, empty: true, admitted: true, target: 25,
            outcome: .report(0), calls: ["currentSchemaVersion LocusKit", "hasNoTables"]),
        UpgradeCase(stored: 0, empty: false, admitted: true, target: 25,
            outcome: .notSupported("LocusKit schema 0 has no upgrade path"),
            calls: ["currentSchemaVersion LocusKit", "hasNoTables"]),
        UpgradeCase(stored: 10, empty: false, admitted: true, target: 25,
            outcome: .notSupported("LocusKit schema 10 cannot be upgraded on PostgreSQL: migrateSchema does not join the upgrade transaction"),
            calls: ["currentSchemaVersion LocusKit", "configuration"], backend: .postgresql(connectionString: "")),
        UpgradeCase(stored: 15, empty: false, admitted: true, target: 25,
            outcome: .notSupported("LocusKit schema 15 has no upgrade path"),
            calls: ["currentSchemaVersion LocusKit"]),
        UpgradeCase(stored: 24, empty: false, admitted: true, target: 25,
            outcome: .featureGated("migrateSchema"),
            calls: ["currentSchemaVersion LocusKit", "schemaLadderBase"], hasLadderBase: false),
        UpgradeCase(stored: 25, empty: false, admitted: true, target: 18,
            outcome: .notSupported("LocusKit schema upgrade target 18 is not a ladder version"), calls: [])
    ])
    func upgradeRefusalsAndNoOpReports(_ row: UpgradeCase) async {
        let storage = ScriptedStorage(version: row.stored, empty: row.empty, backend: row.backend,
            hasLadderBase: row.hasLadderBase)
        let admission = row.admitted ? mintSchemaUpgradeAdmission() : nil
        do {
            let report = try await upgradeLocusKitSchema(storage: storage, admission: admission,
                resolveForeignKey: Resolver(), through: row.target)
            if case .report(let reached) = row.outcome {
                #expect(report.storedVersion == row.stored)
                #expect(report.reachedVersion == reached)
                #expect(report.hopsApplied == [])
                #expect(report.identityBackfill == nil)
            } else {
                Issue.record("upgrade returned instead of refusing")
            }
        } catch let error as SchemaUpgradeNotAdmitted {
            #expect(row.outcome == .notAdmitted)
            #expect(String(describing: error).contains("mootx01 upgrade"))
        } catch let error as LocusKitError {
            if case .notSupported(let text) = row.outcome {
                #expect(error == .notSupported(text))
            } else {
                Issue.record("unexpected LocusKit error: \(error)")
            }
        } catch let error as StorageError {
            if case .featureGated(let feature) = row.outcome {
                #expect(error == .featureGated(feature: feature))
            } else {
                Issue.record("unexpected storage error: \(error)")
            }
        } catch {
            Issue.record("unexpected error: \(error)")
        }
        #expect(storage.calls == row.calls)
    }

    @Test func repairRequiresAdmission() async {
        let storage = ScriptedStorage(version: 25, empty: false)
        do {
            _ = try await repairLocusKitAccessFields(storage: storage, admission: nil,
                now: Date(timeIntervalSince1970: 1_700_000_000))
            Issue.record("repair returned instead of refusing")
        } catch let error as SchemaUpgradeNotAdmitted {
            #expect(String(describing: error).contains("mootx01 upgrade"))
        } catch {
            Issue.record("unexpected error: \(error)")
        }
        #expect(storage.calls == [])
    }
}
