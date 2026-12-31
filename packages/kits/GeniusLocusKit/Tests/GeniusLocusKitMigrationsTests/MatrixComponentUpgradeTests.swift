import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitSQLite
import Testing

@Suite("Interrupted matrix component upgrade", .scratchDirectory)
struct MatrixComponentUpgradeTests {
    @Test("catalog upgrade preserves a known composite layout and refuses incomplete layouts",
          arguments: ["complete", "partial", "malformed"])
    func upgradeMatrixComponent(layout: String) async throws {
        let now = Date(timeIntervalSince1970: 1_790_300_000)
        let url = TestScratch.directory.appendingPathComponent("estate.sqlite")
        let configuration = EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0))
        let fixture = try SQLiteStorage(configuration: configuration)
        let owner = OwnerCredentials(ownerIdentifier: "matrix-component-fixture")
        _ = try await LocusKit.Estate.create(storage: fixture, owner: owner, now: now)
        var tables = MatrixRecordStore.schemaDeclaration.tables
        if layout == "partial" {
            tables.removeAll { $0.name == "matrix_state" }
        } else {
            let index = try #require(tables.firstIndex { $0.name == "matrix_state" })
            let table = tables[index]
            let columns = layout == "complete"
                ? table.columns + [.text("historical_extra", nullable: true)]
                : table.columns.map { $0.name == "reclaimed_bytes" ? .text("reclaimed_bytes") : $0 }
            tables[index] = TableDeclaration(name: table.name, columns: columns, primaryKey: table.primaryKey,
                uniqueConstraints: table.uniqueConstraints, generatedColumns: table.generatedColumns,
                appendOnly: table.appendOnly, hashable: table.hashable)
        }
        try await fixture.open(schema: SchemaDeclaration(kitID: "GeniusLocusKit", version: 60, tables: tables))
        try await EstateFormatStore(storage: fixture).stamp(layout == "complete" ? .v1_19 : .v1_16, now: now)
        let estateID = UUID().uuidString
        _ = try await fixture.rowStore.upsert(table: "matrix_calibration", values: [
            "estate_id": .text(estateID), "model_id": .text("fixture-model"), "bucket": .int(3),
            "count": .int(7), "success_rate": .float(0.75), "updated_seconds": .float(1234),
            "ext": .json(Data("{\"origin\":\"fixture\"}".utf8))
        ], conflictColumns: ["estate_id", "model_id", "bucket"])
        _ = try await fixture.rowStore.upsert(table: "matrix_cells", values: [
            "estate_id": .text(estateID), "generation": .text("generation-1"), "cell_id": .text("cell-1"),
            "family": .text("fixture-family"), "a_field": .text("a"), "a_kind": .text("text"),
            "a_value": .text("alpha"), "b_field": .text("b"), "b_kind": .text("text"),
            "b_value": .text("beta"), "lag": .int(2), "count": .int(9), "decayed": .float(2.5),
            "ext": .json(Data("{\"origin\":\"fixture\"}".utf8))
        ], conflictColumns: ["estate_id", "generation", "cell_id"])
        let calibration = try #require(try await fixture.rowStore.query(table: "matrix_calibration").first).values
        let cell = try #require(try await fixture.rowStore.query(table: "matrix_cells").first).values
        await fixture.close()
        let storage = try SQLiteStorage(configuration: configuration)
        #expect(try await storage.currentSchemaVersion(for: "GeniusLocusKit") == 60)
        #expect(try await storage.currentSchemaVersion(for: "GeniusLocusKitMatrixRecords") == 0)
        if layout != "complete" {
            #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .v1_16)
            #expect(try await storage.schemaLedgerVersion(for: "GeniusLocusKit.grants") == .version(0))
            #expect(try await !storage.tableExists("grants"))
        }
        await #expect(throws: StorageError.frozenSchemaRequiresMigration(
            kitID: "GeniusLocusKitMatrixRecords", storedVersion: 0, declaredVersion: 2)) {
            try await storage.open(schema: MatrixRecordStore.schemaDeclaration)
        }
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        if layout == "complete" {
            await #expect(throws: Never.self) {
                for _ in 0..<2 {
                    let result = try await GLKMigrationCatalog.upgrade(
                        kit: kit, handle: handle, admission: mintSchemaUpgradeAdmission(),
                        queue: makeInMemoryQueue(), now: now)
                    #expect(result.format == .v1_19)
                    #expect(try await storage.currentSchemaVersion(for: "GeniusLocusKitMatrixRecords") == 2)
                    #expect(try await storage.currentSchemaVersion(for: "GeniusLocusKit") == GeniusLocusKitSchema.version)
                    #expect(try await storage.rowStore.query(table: "matrix_calibration").count == 1)
                    #expect(try await storage.rowStore.query(table: "matrix_calibration").first?.values == calibration)
                    #expect(try await storage.rowStore.query(table: "matrix_cells").count == 1)
                    #expect(try await storage.rowStore.query(table: "matrix_cells").first?.values == cell)
                }
            }
        } else {
            let refusal = await #expect(throws: StorageError.self) {
                _ = try await GLKMigrationCatalog.upgrade(
                    kit: kit, handle: handle, admission: mintSchemaUpgradeAdmission(),
                    queue: makeInMemoryQueue(), now: now)
            }
            if case let .some(.constraintViolation(detail)) = refusal {
                #expect(detail.contains("matrix_state"))
            } else {
                Issue.record("Expected a matrix layout constraint violation")
            }
            #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .v1_16)
            #expect(try await storage.schemaLedgerVersion(for: "GeniusLocusKit.grants") == .version(0))
            #expect(try await !storage.tableExists("grants"))
            #expect(try await storage.currentSchemaVersion(for: "GeniusLocusKitMatrixRecords") == 0)
            try await storage.openExisting(schema: SchemaDeclaration(
                kitID: "GeniusLocusKit", version: 60, tables: tables))
            #expect(try await storage.rowStore.query(table: "matrix_calibration").first?.values == calibration)
            #expect(try await storage.rowStore.query(table: "matrix_cells").first?.values == cell)
        }
        try await kit.close(handle)
        await storage.close()
    }
}
