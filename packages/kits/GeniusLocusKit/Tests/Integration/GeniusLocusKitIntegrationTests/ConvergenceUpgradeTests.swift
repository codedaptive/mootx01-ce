import ConvergenceKit
import ConvergenceKitFederation
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitSQLite
import Testing

@Suite(.scratchDirectory)
struct ConvergenceUpgradeTests {
    @Test func belowFloorConvergenceUpgradesThenEnablesSync() async throws {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let url = TestScratch.directory.appendingPathComponent("convergence-\(UUID()).sqlite")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5)))
        let owner = OwnerCredentials(ownerIdentifier: "convergence-upgrade")
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        try await EstateFormatStore(storage: storage).stamp(.v1_18, now: now)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner,
                                        identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        let zero = TypedValue.int(0)
        let metaColumns: [ColumnDeclaration] = [
            .text("table_name"), .text("primary_key"),
            ColumnDeclaration(name: "sync_hlc", type: .int, defaultValue: zero),
            ColumnDeclaration(name: "schema_version", type: .int, defaultValue: zero),
            ColumnDeclaration(name: "kit_id", type: .text, defaultValue: .text("")),
            ColumnDeclaration(name: "is_deleted", type: .int, defaultValue: zero),
            .blob("sync_hlc_wire", nullable: true),
        ]
        let metaColsColumns: [ColumnDeclaration] = [
            .text("table_name"), .text("primary_key"), .text("column_name"),
            ColumnDeclaration(name: "col_hlc", type: .int, defaultValue: zero),
            .blob("col_hlc_wire", nullable: true),
        ]
        let skewColumns: [ColumnDeclaration] = [
            .uuid("id"), .text("table_name"), .text("row_key"),
            ColumnDeclaration(name: "schema_version", type: .int, defaultValue: zero),
            .text("received_at"), .blob("payload"),
        ]
        let identityColumns: [ColumnDeclaration] = [
            .text("key_id"), .blob("secret_key"), .blob("public_key"), .text("created_at"),
        ]
        let outboxColumns: [ColumnDeclaration] = [
            .uuid("id"), .text("table_name"), .text("row_key"),
            ColumnDeclaration(name: "packed_hlc", type: .int, defaultValue: zero),
            .blob("payload"), .text("enqueued_at"), .blob("hlc_wire", nullable: true),
        ]
        let peerColumns: [ColumnDeclaration] = [
            .text("peer_id"), .blob("public_key"), .int("family_seed"), .int("family_dimension"),
            .text("paired_at"),
        ]
        let tables: [TableDeclaration] = [
            TableDeclaration(name: "_fed_sync_meta", columns: metaColumns, primaryKey: ["table_name", "primary_key"]),
            TableDeclaration(name: "_fed_sync_meta_cols", columns: metaColsColumns,
                             primaryKey: ["table_name", "primary_key", "column_name"]),
            TableDeclaration(name: "_fed_pending_skew", columns: skewColumns, primaryKey: ["id"]),
            TableDeclaration(name: "_fed_identity", columns: identityColumns, primaryKey: ["key_id"]),
            TableDeclaration(name: "_fed_outbox", columns: outboxColumns, primaryKey: ["id"]),
            TableDeclaration(name: "_fed_peers", columns: peerColumns, primaryKey: ["peer_id"]),
        ]
        try await storage.migrate(to: SchemaDeclaration(
            kitID: "ConvergenceKitFederation", version: 7, tables: tables))
        let manifest = SyncManifest(kitID: "GeniusLocusKit", schemaVersion: 1,
                                    zoneIdentifier: "upgrade-test", tables: [])
        let engine = FederationSyncEngine()
        await #expect(throws: SyncError.schemaUpgradeRequired(
            detail: "ensure _fed_sync_meta: frozen schema requires migration: ConvergenceKitFederation; run mootx01 upgrade")) {
            try await engine.enable(manifest: manifest, storage: storage)
        }
        let token = mintSchemaUpgradeAdmission()
        let admitted = try await GLKMigrationCatalog.upgradeStorage(storage, admission: token)
        _ = try await GLKMigrationCatalog.continueUpgrade(admitted, kit: kit, handle: handle,
                                                           admission: token, queue: makeInMemoryQueue(), now: now)
        #expect(try await storage.currentSchemaVersion(for: "ConvergenceKitFederation") == 8)
        try await engine.enable(manifest: manifest, storage: storage)
        guard case .enabled(let zone, _, _) = await engine.state else {
            Issue.record("Federation did not enable")
            return
        }
        #expect(zone == "upgrade-test")
        try await engine.disable()
        try await kit.close(handle)
    }
}
