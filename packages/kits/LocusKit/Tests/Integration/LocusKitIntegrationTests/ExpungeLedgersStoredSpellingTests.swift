import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SQLite3
import SubstrateTypes
import Testing
@testable import LocusKit

@Suite("ExpungeLedgersStoredSpelling", .scratchDirectory)
struct ExpungeLedgersStoredSpellingTests {
    /// An expunge by a mixed-case caller id records the drawer in `erasure_ledger` under the stored row's
    /// id, so the inbound seam refuses a peer's copy in its upper and lower spellings.
    @Test("expunge ledgers the stored spelling and refuses inbound copies", arguments: ["InMemory", "SQLite"])
    func parity_expunge_ledgers_stored_spelling_and_refuses_inbound_copies(_ backend: String) async throws {
        let lower = "0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d"
        let upper = "0A1B2C3D-4E5F-4A6B-8C7D-9E0F1A2B3C4D"
        let mixed = "0a1B2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d"
        let spellings: [TypedValue] = [.text(lower), .text(upper), .text(mixed)]
        let url = TestStorage.tempURL()
        let base: any Storage = backend == "InMemory"
            ? InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
            : TestStorage.sqlite(url)
        let filedAt = Date(timeIntervalSince1970: 1_700_000_000)
        let store = try await DrawerStore(storage: base, now: filedAt)
        let lineage = UUID()
        let siblingID = "22222222-2222-4222-8222-222222222222"
        try await store.addDrawer(Drawer(
            id: lower, content: "a note the owner later erased", parentNodeId: "test-parent", addedBy: "test",
            filedAt: filedAt, embeddingModelID: "minilm-v6", adjectiveBitmap: 3 << 18,
            operationalBitmap: 0, lineageID: lineage), now: filedAt)
        try await store.addDrawer(Drawer(
            id: siblingID, content: "a sibling note", parentNodeId: "test-parent", addedBy: "test",
            filedAt: filedAt, embeddingModelID: "minilm-v6", adjectiveBitmap: 3 << 18,
            operationalBitmap: 0, lineageID: lineage), now: filedAt)
        let drawerKey = StoragePredicate.eq(Column(table: "drawers", name: "id"), .text(lower))
        let preErase = try #require(try await base.rowStore.query(
            table: "drawers", where: drawerKey, orderBy: [], limit: 1, offset: nil).first)
            .values.filter { !$0.key.hasPrefix("g_") }
        _ = try await store.expungeGated(
            drawerId: mixed, changedBy: "test", now: Date(timeIntervalSince1970: 1_700_000_300))
        let siblingEvents = try await store.auditEventsForRow(try #require(UUID(uuidString: siblingID)))
        let tombstone = try #require(siblingEvents.first { $0.verb == "tombstone" })
        #expect(tombstone.reason == "lineage expunge cascade from 0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d")

        let ledger = try await base.rowStore.query(
            table: "erasure_ledger", where: .in(Column(table: "erasure_ledger", name: "drawer_id"), spellings),
            orderBy: [], limit: nil, offset: nil)
        #expect(ledger.count == 1, "\(backend): one ledger entry")
        #expect(ledger.first?["drawer_id"] == .text("0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d"),
                "\(backend): ledger retains the stored spelling")

        if backend == "InMemory" {
            #expect(try await base.rowStore.delete(table: "drawers", where: drawerKey) == 1)
        } else {
            var db: OpaquePointer?
            #expect(try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil) == SQLITE_OK)
            #expect(sqlite3_exec(db, "DELETE FROM drawers WHERE id = '\(lower)';", nil, nil, nil) == SQLITE_OK)
            sqlite3_close(db)
        }
        let allSpellings = StoragePredicate.in(Column(table: "drawers", name: "id"), spellings)
        #expect(try await base.rowStore.count(table: "drawers", where: allSpellings) == 0)
        let seam = InboundSyncStorage(wrapping: base, now: { filedAt })
        for id in [upper, lower] {
            var sent = preErase
            sent["id"] = .text(id)
            do {
                _ = try await seam.rowStore.insertSync(table: "drawers", values: sent)
                Issue.record("\(backend): inbound \(id) was applied instead of refused")
            } catch StorageError.constraintViolation(let detail) {
                #expect(detail == "R-7: a write to an erased drawer is refused", "\(backend): inbound \(id)")
            } catch {
                Issue.record("\(backend): inbound \(id) returned unexpected error: \(error)")
            }
            #expect(try await base.rowStore.count(table: "drawers", where: allSpellings) == 0,
                    "\(backend): inbound \(id) leaves no drawer row")
        }
    }
}
