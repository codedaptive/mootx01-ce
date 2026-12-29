import Foundation
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitSQLite
import PersistenceKitInMemory
import PersistenceKitTestSupport
import Testing

// P14DerivationCoordinationMigrationTests: the marker backfill's transaction block gates foreign
// writes and writes through its own handle.

extension P14DerivationCoordinationMigrationTests {
    /// The marker backfill runs in a `storage.transaction` block. A write from
    /// another task while the block is open waits for it; when the block
    /// fails, that write survives and no marker lands (PERSISTENCEKIT_SPEC
    /// B-2a). A `WriteHold` parks the block's first `kg_facts` update and then
    /// fails it. A write that joined the block would vanish with its rollback.
    @Test("marker block: a foreign write waits for it and survives its rollback")
    func markerBlockIsGated() async throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let storage = try await historical(directory.appendingPathComponent("estate.sqlite"))
        try await storage.open(schema: SchemaDeclaration(kitID: "MarkerBlockProbe", version: 1,
            tables: [TableDeclaration(name: "probe_items",
                columns: [.uuid("id"), .text("val", nullable: true)], primaryKey: ["id"])]))
        try await fact("bound", source: "source", storage: storage)
        _ = try await bind("bound", source: "source", storage: storage)
        let hold = WriteHold(table: "kg_facts", failAfterRelease: true)
        let held = FaultingStorage(wrapping: storage, cell: FaultCell(table: "none"), hold: hold)
        let now = self.now
        let migration = Task { try await DerivationCoordinationMigration.run(storage: held, admission: mintSchemaUpgradeAdmission(), now: now) }
        await hold.waitUntilReached()
        let probe = Task {
            _ = try await storage.rowStore.insert(table: "probe_items",
                values: ["id": .uuid(UUID()), "val": .text("foreign")])
        }
        // WriteHold exposes entry and release, not a foreign write's queue admission.
        // Keep a bounded 500 ms absence probe (under five seconds); no PersistenceKit
        // seam may be added here. A write that joined the block can finish in this
        // window; a correctly gated write cannot finish before release.
        var finishedInside = false
        let clock = ContinuousClock()
        let deadline = clock.now.advanced(by: .milliseconds(500))
        while clock.now < deadline {
            if try await storage.rowStore.count(table: "probe_items", where: nil) > 0 { finishedInside = true; break }
            try await Task.sleep(for: .milliseconds(10))
        }
        await hold.release()
        await #expect(throws: WriteHold.Failure.self) { try await migration.value }
        try await probe.value
        #expect(!finishedInside, "the foreign write ran inside the open marker block")
        #expect(try await storage.rowStore.count(table: "probe_items", where: nil) == 1,
                "the foreign write must survive the block's rollback")
        #expect(try await row("bound", storage)["derivation_result_id"] == .null, "no marker may land")
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .v1_13, "the format must not be stamped")
    }

    /// The marker block writes through its own handle (PERSISTENCEKIT_SPEC
    /// B-2a), so its markers are in the block's transaction on every backend.
    /// `BlockHandleOnlyStorage` refuses a write through the storage's outer
    /// row store while the block is open.
    @Test("marker block: the markers are written through the block's own handle")
    func markerBlockUsesItsHandle() async throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let storage = try await historical(directory.appendingPathComponent("estate.sqlite"))
        try await fact("bound", source: "source", storage: storage)
        let resultID = try await bind("bound", source: "source", storage: storage)
        try await DerivationCoordinationMigration.run(storage: BlockHandleOnlyStorage(wrapping: storage), admission: mintSchemaUpgradeAdmission(), now: now)
        #expect(try await row("bound", storage)["derivation_result_id"] == .text(resultID))
    }
}
