import Foundation
import Testing
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSchemaMigrations

@Suite struct AdmitStampTests {
    struct Row: Sendable, CustomTestStringConvertible {
        let name: String
        let stamp: EstateFormatVersion?
        let floor: EstateFormatVersion?
        let admitted: Bool
        let chainReachesCurrent: Bool
        let expected: Result<StampAdmission, GLKMigrationCatalogError>

        var testDescription: String { name }
    }

    @Test(arguments: [
        Row(name: "missing stamp", stamp: nil, floor: .v1_5,
            admitted: false, chainReachesCurrent: false,
            expected: .failure(.migrationRequired(cause: .unstamped))),
        Row(name: "current before floor and flags", stamp: .current,
            floor: EstateFormatVersion(major: 9, minor: 9),
            admitted: false, chainReachesCurrent: false, expected: .success(.current)),
        Row(name: "future before flags", stamp: EstateFormatVersion(major: 9, minor: 9),
            floor: .v1_5, admitted: false, chainReachesCurrent: false,
            expected: .failure(.unsupportedFuture(found: EstateFormatVersion(major: 9, minor: 9),
                                                  current: .v1_19))),
        Row(name: "below floor before offline", stamp: .v1_0, floor: .v1_5,
            admitted: false, chainReachesCurrent: false,
            expected: .failure(.belowCompiledFloor(found: .v1_0, floor: .v1_5))),
        Row(name: "not admitted before missing chain", stamp: .v1_5, floor: .v1_5,
            admitted: false, chainReachesCurrent: false,
            expected: .failure(.migrationRequired(cause: .formatStamp(stored: .v1_5, required: .current)))),
        Row(name: "not admitted without floor", stamp: .v1_0, floor: nil,
            admitted: false, chainReachesCurrent: true,
            expected: .failure(.migrationRequired(cause: .formatStamp(stored: .v1_0, required: .current)))),
        Row(name: "missing chain", stamp: .v1_5, floor: .v1_5,
            admitted: true, chainReachesCurrent: false,
            expected: .failure(.noHistoricalMigrationsCompiled(current: .v1_19))),
        Row(name: "missing chain without floor", stamp: .v1_0, floor: nil,
            admitted: true, chainReachesCurrent: false,
            expected: .failure(.noHistoricalMigrationsCompiled(current: .v1_19))),
        Row(name: "historical at floor", stamp: .v1_5, floor: .v1_5,
            admitted: true, chainReachesCurrent: true,
            expected: .success(.historical(found: .v1_5))),
        Row(name: "historical above floor", stamp: .v1_18, floor: .v1_5,
            admitted: true, chainReachesCurrent: true,
            expected: .success(.historical(found: .v1_18))),
        Row(name: "historical without floor", stamp: .v1_0, floor: nil,
            admitted: true, chainReachesCurrent: true,
            expected: .success(.historical(found: .v1_0))),
    ])
    func admitStampAnswersEveryRung(_ row: Row) {
        let actual: Result<StampAdmission, GLKMigrationCatalogError>
        do {
            actual = .success(try GLKMigrationCatalog.admitStamp(
                row.stamp, floor: row.floor, offlineUpgrade: row.admitted,
                chainReachesCurrent: row.chainReachesCurrent))
        } catch {
            actual = .failure(error)
        }
        #expect(actual == row.expected)
    }

    @Test func upgradeStorageRequiresAdmissionBeforeAnyStorageCall() async throws {
        let storage = MigrationRecordingStorage(InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory)))
        let error = try await #require(throws: SchemaUpgradeNotAdmitted.self) {
            try await GLKMigrationCatalog.upgradeStorage(storage, admission: nil)
        }
        #expect(error.description == "schema upgrade refused: not admitted by the upgrader; run mootx01 upgrade")
        #expect(storage.calls.isEmpty)
    }

    @Test("a composite row behind the current version moves to it; an absent one stays absent",
          arguments: [(59, 60), (nil, 0)] as [(Int?, Int)])
    func currentUpgradeRunsGeometryComponentsCorpusThenConvergence(composite: Int?, upgraded: Int) async throws {
        let now = Date(timeIntervalSince1970: 0)
        let base = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "current-upgrade")
        _ = try await LocusKit.Estate.create(storage: base, owner: owner, now: now)
        try await EstateFormatStore(storage: base).stamp(.current, now: now)
        if let composite {
            try await base.open(schema: SchemaDeclaration(kitID: "GeniusLocusKit", version: composite, tables: []))
        }
        let storage = MigrationRecordingStorage(base)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner, now: now)
        storage.reset()

        let admitted = try await GLKMigrationCatalog.upgradeStorage(storage, admission: mintSchemaUpgradeAdmission())
        #expect(admitted.format == .current)
        let afterAdmission = storage.calls
        #expect(afterAdmission.contains("query:glk_estate_format"))
        #expect(afterAdmission.allSatisfy {
            ["configuration", "encryptionPending", "rowStore", "query:glk_estate_format",
             "currentSchemaVersion:GLKEstateFormat", "schemaLedgerVersion:GLKEstateFormat",
             "openExisting:GLKEstateFormat", "tableExists:glk_estate_format"].contains($0)
        })
        let result = try await GLKMigrationCatalog.continueUpgrade(
            admitted, kit: kit, handle: handle, admission: mintSchemaUpgradeAdmission(),
            queue: makeInMemoryQueue(), now: now)
        #expect(result.format == .current)
        #expect(!result.migrated)
        #expect(result.migrationState == nil)
        #expect(Array(storage.calls.prefix(afterAdmission.count)) == afterAdmission)
        let steps = Array(storage.calls.dropFirst(afterAdmission.count))
        let glkSteps = ["normalizeGeometry", "schemaLadderBase", "schemaLadderBase", "schemaLadderBase",
                        "schemaLadderBase", "schemaLadderBase", "currentSchemaVersion:GeniusLocusKit"]
            + (composite == nil ? [] : ["schemaLadderBase"])
        #expect(Array(steps.prefix(glkSteps.count)) == glkSteps)
        #expect(Array(steps.suffix(2)) == ["currentSchemaVersion:ConvergenceKit",
                                           "currentSchemaVersion:ConvergenceKitFederation"])
        let corpusSteps = steps.dropFirst(glkSteps.count).dropLast(2)
        #expect(corpusSteps.contains("currentSchemaVersion:CorpusKitAttached"))
        #expect(corpusSteps.contains("currentSchemaVersion:CorpusKit"))
        #expect(corpusSteps.allSatisfy {
            $0 == "configuration" || $0.hasPrefix("tableExists:")
                || ($0.hasPrefix("currentSchemaVersion:") && !$0.contains("ConvergenceKit"))
        }, "an estate without a corpus is only read: \(corpusSteps)")
        for (kitID, version) in [
            ("GLKEstateFormat", 1), ("GeniusLocusKit.grants", 26), ("GeniusLocusKitMatrixRecords", 2),
            ("GeniusLocusKitDerivations", 2), ("GeniusLocusKitPreferredWorker", 1), ("GeniusLocusKit", upgraded),
            ("SynapseKit", 0), ("CorpusKitWingLexicon", 0),
        ] {
            #expect(try await base.currentSchemaVersion(for: kitID) == version, "\(kitID)")
        }
        try await kit.close(handle)
    }

    @Test func markVacuumPendingRequiresAdmission() async throws {
        let base = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let storage = MigrationRecordingStorage(base)
        let now = Date(timeIntervalSince1970: 1_790_000_000)
        let error = try await #require(throws: SchemaUpgradeNotAdmitted.self) {
            try await GLKMigrationCatalog.markVacuumPending(storage: storage, admission: nil, step: "whole-record-vacuum", now: now)
        }
        #expect(error.description == "schema upgrade refused: not admitted by the upgrader; run mootx01 upgrade")
        #expect(storage.calls.isEmpty)
        try await GLKMigrationCatalog.markVacuumPending(storage: storage, admission: mintSchemaUpgradeAdmission(), step: "whole-record-vacuum", now: now)
        let rows = try await base.rowStore.query(table: "glk_upgrade_pending", where: nil)
        #expect(rows.count == 1)
        #expect(rows.first?["step"] == .text("whole-record-vacuum"))
    }
    @Test func vacuumIfPendingRequiresAdmissionAndConsumesMarksAfterMaintenance() async throws {
        let base = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let storage = MigrationRecordingStorage(base)
        let admission = mintSchemaUpgradeAdmission()
        let error = try await #require(throws: SchemaUpgradeNotAdmitted.self) {
            try await GLKMigrationCatalog.vacuumIfPending(storage: storage, admission: nil)
        }
        #expect(error.description == "schema upgrade refused: not admitted by the upgrader; run mootx01 upgrade")
        #expect(storage.calls.isEmpty)
        #expect(try await !GLKMigrationCatalog.vacuumIfPending(storage: storage, admission: admission))
        #expect(try await base.hasNoTables())
        try await GLKMigrationCatalog.markVacuumPending(storage: storage, admission: admission,
            step: "whole-record-vacuum", now: Date(timeIntervalSince1970: 1_790_000_000))
        storage.reset()
        #expect(try await GLKMigrationCatalog.vacuumIfPending(storage: storage, admission: admission))
        #expect(storage.calls.filter { $0 == "performMaintenance" }.count == 1)
        #expect(try await base.rowStore.query(table: "glk_upgrade_pending", where: nil).isEmpty)
        storage.reset()
        #expect(try await !GLKMigrationCatalog.vacuumIfPending(storage: storage, admission: admission))
        #expect(!storage.calls.contains("performMaintenance"))
    }

    @Test func noHistoricalMigrationsCompiledText() {
        #expect(GLKMigrationCatalogError.noHistoricalMigrationsCompiled(current: .v1_19).description
                == "this GLK 1.19 build contains no historical migration capsules")
    }
}
