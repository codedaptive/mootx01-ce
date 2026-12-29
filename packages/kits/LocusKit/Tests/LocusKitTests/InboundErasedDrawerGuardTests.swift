import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SQLite3
import SubstrateTypes
import Testing
@testable import LocusKit

/// R-7 at the inbound sync seam (LOCUSKIT_SPEC § R-7): an inbound sync write
/// (`insertSync` / `upsertSync`) to a drawer this device has erased is
/// refused, whatever HLC the inbound copy carries. "Erased" is the drawer id,
/// in any spelling, in `erasure_ledger`, or a held drawers row with that id
/// that is tombstoned (state tombstoned, or `tombstonedAt` set). The refusal
/// is `StorageError.constraintViolation(detail: erasedDrawerWriteRefusal)`,
/// which the sync engines count as a conflict and skip, and nothing is
/// written: the scrubbed row and the ledger stay as they were.
///
/// This file holds the suite's shared fixtures and helpers, used by every
/// `InboundErasedDrawerGuardTests+*.swift` part, so it runs past 150 lines.
@Suite("Inbound sync refuses a write to an erased drawer (R-7)", .scratchDirectory)
struct InboundErasedDrawerGuardTests {

    /// The refusal text, spelled out so this suite pins the bytes the Rust
    /// port shares.
    private static let refusal = "R-7: a write to an erased drawer is refused"

    /// The rule-3 refusal text, spelled out for the same reason.
    static let noEstateRefusal =
        "R-7: a peer's erase cannot be ledgered: the estate has no readable estate_uuid"

    func t(_ epoch: TimeInterval) -> Date { Date(timeIntervalSince1970: epoch) }

    struct Fixture {
        let url: URL
        let raw: any Storage
        let store: DrawerStore
        let seam: InboundSyncStorage
        let ceiling: SensitivityFilteredStorage
    }

    /// A LocusKit estate on SQLite (default) or in memory. For the in-memory
    /// one, `url` names no file and is unused.
    func fixture(inMemory: Bool = false) async throws -> Fixture {
        let url = TestScratch.directory
            .appendingPathComponent("locuskit-inbound-erased-\(UUID().uuidString).sqlite")
        let raw: any Storage = inMemory
            ? InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
            : TestStorage.sqlite(url)
        return Fixture(url: url, raw: raw, store: try await DrawerStore(storage: raw, now: TestInstant.now),
                       seam: InboundSyncStorage(wrapping: raw, now: TestInstant.clock),
                       ceiling: SensitivityFilteredStorage(wrapping: raw, now: TestInstant.clock))
    }

    /// Uppercase (the Swift spelling) of a UUID with hex letters, so its
    /// lowercase (the Rust spelling) differs.
    static let id = "D7D7D7D7-D7D7-4D7D-8D7D-D7D7D7D7D7D7"
    private static let content = "a note the owner later erased"

    /// A never-accepted drawer at trust canonical, so a local expunge is
    /// admitted (S-3 refuses an expunge of an ever-accepted drawer).
    func drawer(_ id: String = Self.id) -> Drawer {
        Drawer(id: id, content: Self.content, parentNodeId: "test-parent", addedBy: "test",
               filedAt: t(1_700_000_000), embeddingModelID: "minilm-v6",
               adjectiveBitmap: 3 << 18, operationalBitmap: 0, lineageID: UUID())
    }

    var drawerKey: StoragePredicate { .idEq(Column(table: "drawers", name: "id"), Self.id) }

    /// The stored drawers row(s) for the id, every spelling, generated
    /// columns (`g_*`, derived by the store, never sent) dropped.
    func storedRows(_ f: Fixture, id: String = Self.id) async throws -> [[String: TypedValue]] {
        try await f.raw.rowStore.query(table: "drawers", where: .idEq(Column(table: "drawers", name: "id"), id),
                                       orderBy: [], limit: nil, offset: nil)
            .map { $0.values.filter { !$0.key.hasPrefix("g_") } }
    }

    func ledgerRows(_ f: Fixture, id: String = Self.id) async throws -> [[String: TypedValue]] {
        try await f.raw.rowStore.query(table: "erasure_ledger",
                                       where: .idEq(Column(table: "erasure_ledger", name: "drawer_id"), id),
                                       orderBy: [], limit: nil, offset: nil).map(\.values)
    }

    /// File the drawer and capture the pre-erase row a peer still holds, then
    /// erase it through the real expunge path (row scrubbed in place,
    /// `tombstonedAt` stamped, ledger written).
    func fileAndExpunge(_ f: Fixture) async throws -> [String: TypedValue] {
        try await f.store.addDrawer(drawer(), now: TestInstant.now)
        let preErase = try #require(try await storedRows(f).first)
        _ = try await f.store.expungeGated(drawerId: Self.id, changedBy: "test", now: t(1_700_000_300))
        return preErase
    }

    func expectRefused(_ label: String, _ body: () async throws -> Void) async {
        do {
            try await body()
            Issue.record("\(label): the write to the erased drawer was applied")
        } catch StorageError.constraintViolation(let detail) {
            #expect(detail == Self.refusal, "\(label)")
        } catch {
            Issue.record("\(label): unexpected \(error)")
        }
    }

    /// The state an attempt must leave: the stored rows and the ledger as
    /// captured before it.
    struct Snapshot: Equatable {
        let rows: [[String: TypedValue]]
        let ledger: [[String: TypedValue]]
    }

    func snapshot(_ f: Fixture) async throws -> Snapshot {
        Snapshot(rows: try await storedRows(f), ledger: try await ledgerRows(f))
    }

    /// Every entry point the seam serves an inbound drawer write through.
    enum Entry: CaseIterable { case seamDirect, seamTransaction, ceilingDirect, ceilingTransaction }

    func write(_ f: Fixture, _ entry: Entry, insert: Bool, _ row: [String: TypedValue]) async throws {
        @Sendable func apply(_ rows: any RowStore) async throws {
            if insert {
                _ = try await rows.insertSync(table: "drawers", values: row)
            } else {
                _ = try await rows.upsertSync(table: "drawers", values: row, conflictColumns: ["id"])
            }
        }
        switch entry {
        case .seamDirect: try await apply(f.seam.rowStore)
        case .seamTransaction:
            try await f.seam.transaction(isolation: .serializable) { txn in try await apply(txn.rowStore) }
        case .ceilingDirect: try await apply(f.ceiling.rowStore)
        case .ceilingTransaction:
            try await f.ceiling.transaction(isolation: .serializable) { txn in try await apply(txn.rowStore) }
        }
    }

    /// The erase marker a peer sends for `row`: content scrubbed and
    /// `tombstonedAt` stamped, as a peer's expunge leaves the row.
    func eraseMarker(_ row: [String: TypedValue]) -> [String: TypedValue] {
        var marker = row
        marker["content"] = .text("")
        marker["tombstonedAt"] = .timestamp(t(1_700_000_400))
        return marker
    }

    func deleteSync(_ f: Fixture, _ entry: Entry, id: String = Self.id) async throws -> Int {
        @Sendable func apply(_ rows: any RowStore) async throws -> Int {
            try await rows.deleteSync(table: "drawers", where: .eq(Column(table: "drawers", name: "id"), .text(id)))
        }
        switch entry {
        case .seamDirect: return try await apply(f.seam.rowStore)
        case .seamTransaction:
            return try await f.seam.transaction(isolation: .serializable) { txn in try await apply(txn.rowStore) }
        case .ceilingDirect: return try await apply(f.ceiling.rowStore)
        case .ceilingTransaction:
            return try await f.ceiling.transaction(isolation: .serializable) { txn in try await apply(txn.rowStore) }
        }
    }

    /// The ledger rows for the id, any spelling: the stored `drawer_id` text
    /// and that `erased_hlc` is an HLC.
    func expectLedgered(_ f: Fixture, as sent: String, _ label: String, id: String = Self.id) async throws {
        let ledger = try await ledgerRows(f, id: id)
        #expect(ledger.count == 1, "\(label): the ledger holds the id")
        #expect(ledger.first?["drawer_id"] == .text(sent), "\(label): recorded as sent")
        if case .hlc? = ledger.first?["erased_hlc"] {} else {
            Issue.record("\(label): erased_hlc is not an HLC: \(String(describing: ledger.first?["erased_hlc"]))")
        }
    }

    /// Delete the manifest's `estate_uuid`, so no erase can be ledgered.
    func dropEstateUUID(_ f: Fixture) async throws {
        _ = try await f.raw.rowStore.delete(table: "manifest",
            where: .eq(Column(table: "manifest", name: "key"), .text("estate_uuid")))
    }

    /// Expect the rule-3 refusal: an erase that must be ledgered on an estate
    /// with no readable `estate_uuid`.
    func expectNoEstateRefusal(_ label: String, _ body: () async throws -> Void) async {
        do {
            try await body()
            Issue.record("\(label): the erase was applied with no ledger entry")
        } catch StorageError.constraintViolation(let detail) {
            #expect(detail == Self.noEstateRefusal, "\(label)")
        } catch {
            Issue.record("\(label): unexpected \(error)")
        }
    }
}
