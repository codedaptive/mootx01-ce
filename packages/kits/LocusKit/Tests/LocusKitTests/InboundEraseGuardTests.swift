import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SQLite3
import SubstrateTypes
import Testing
@testable import LocusKit

/// S-3 at the inbound sync seam (LOCUSKIT_SPEC § S-3). A
/// peer's erase of a drawer this device knows was ever accepted is refused:
/// a tombstone (`deleteSync`) or an inbound drawer row whose state is
/// tombstoned (a peer's expunge). "Ever accepted" is the state, bit 31, or
/// this device's audit trail. The refusal is
/// `StorageError.constraintViolation(detail: everAcceptedEraseRefusal)`, which
/// the sync engines count as a conflict.
@Suite("Inbound sync refuses a peer's erase of a drawer that was ever accepted", .scratchDirectory)
struct InboundEraseGuardTests {

    private func t(_ epoch: TimeInterval) -> Date { Date(timeIntervalSince1970: epoch) }

    private struct Fixture {
        let url: URL
        let raw: any Storage
        let store: DrawerStore
        let seam: InboundSyncStorage
    }

    private func fixture() async throws -> Fixture {
        let url = TestScratch.directory
            .appendingPathComponent("locuskit-inbound-erase-\(UUID().uuidString).sqlite")
        let raw = TestStorage.sqlite(url)
        return Fixture(url: url, raw: raw, store: try await DrawerStore(storage: raw, now: TestInstant.now),
                       seam: InboundSyncStorage(wrapping: raw, now: TestInstant.clock))
    }

    private static let id = "c3c3c3c3-c3c3-4c3c-8c3c-c3c3c3c3c3c3"

    /// A drawer at trust canonical (raw 3 at shift 18), so S-1 admits accepted.
    private func drawer() -> Drawer {
        Drawer(id: Self.id, content: "a note the owner accepted", parentNodeId: "test-parent", addedBy: "test",
               filedAt: t(1_700_000_000), embeddingModelID: "minilm-v6",
               adjectiveBitmap: 3 << 18, operationalBitmap: 0, lineageID: UUID())
    }

    /// The ways a drawer reaches this device "ever accepted".
    private enum Mark: CaseIterable { case auditAndBit, auditOnly, bitOnly }

    /// File the drawer, then mark it per `mark`: accept-then-contest writes
    /// bit 31 and the audit trail; `auditOnly` clears bit 31 below the store,
    /// leaving only the trail; `bitOnly` is a bare row with bit 31 set, a synced
    /// row with no local accept.
    private func seed(_ f: Fixture, _ mark: Mark?) async throws {
        try await f.store.addDrawer(drawer(), now: TestInstant.now)
        switch mark {
        case .auditAndBit?, .auditOnly?:
            try await f.store.mutateState(drawerId: Self.id, to: .accepted, via: .promote, changedBy: "test",
                                          now: t(1_700_000_100))
            try await f.store.mutateState(drawerId: Self.id, to: .contested, via: .contest, changedBy: "test",
                                          now: t(1_700_000_200))
            if mark == .auditOnly { setOperational(f.url, 0) }
        case .bitOnly?:
            setOperational(f.url, DrawerFeatureFlags.everAccepted.rawValue)
        case nil:
            break
        }
    }

    private func setOperational(_ url: URL, _ value: Int64) {
        var db: OpaquePointer?
        let rc: Int32
        do {
            rc = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
        } catch {
            Issue.record(error); return
        }
        guard rc == SQLITE_OK, let db else { Issue.record("SQLiteOpen.sqliteOpenV2 open failed"); return }
        defer { sqlite3_close(db) }
        #expect(sqlite3_exec(db, "UPDATE drawers SET operationalBitmap = \(value) WHERE id = '\(Self.id)';",
                             nil, nil, nil) == SQLITE_OK)
    }

    private var key: StoragePredicate { .eq(Column(table: "drawers", name: "id"), .text(Self.id)) }

    /// The row a peer that expunged the drawer sends: the stored row with its
    /// state tombstoned (and bit 26 set, as `expungeGated` writes) and its
    /// content zeroed.
    private func expungedRow(_ f: Fixture) async throws -> [String: TypedValue] {
        let row = try #require(try await f.raw.rowStore.query(table: "drawers", where: key, orderBy: [],
                                                             limit: 1, offset: nil).first)
        // Generated columns (`g_*`) are derived by the store, never sent.
        var values = row.values.filter { !$0.key.hasPrefix("g_") }
        let adjective: Int64
        switch values["adjectiveBitmap"] {
        case .bitmap(let bits)?, .int(let bits)?: adjective = bits
        default: Issue.record("stored adjective \(String(describing: values["adjectiveBitmap"]))"); return values
        }
        values["adjectiveBitmap"] = .bitmap((adjective & ~63) | Int64(State.tombstoned.rawValue) | (1 << 26))
        values["content"] = .text("")
        return values
    }

    private func expectRefused(_ label: String, _ body: () async throws -> Void) async {
        do {
            try await body()
            Issue.record("\(label): the peer's erase was applied")
        } catch StorageError.constraintViolation(let detail) {
            #expect(detail == InboundSyncStorage.everAcceptedEraseRefusal, "\(label)")
        } catch {
            Issue.record("\(label): unexpected \(error)")
        }
    }

    private func expectIntact(_ f: Fixture, _ label: String) async throws {
        let after = try #require(try await f.store.getDrawer(id: Self.id), "\(label): the drawer survives")
        #expect(after.content == drawer().content && after.tombstonedAt == nil && after.state != .tombstoned,
                "\(label): the row is as it was")
    }

    @Test("a peer's tombstone for a drawer that was ever accepted is refused, directly and inside a transaction")
    func tombstoneIsRefused() async throws {
        for mark in Mark.allCases {
            for inTransaction in [false, true] {
                let f = try await fixture()
                try await seed(f, mark)
                let label = "\(mark) inTransaction=\(inTransaction)"
                await expectRefused(label) {
                    if inTransaction {
                        try await f.seam.transaction(isolation: .serializable) { txn in
                            _ = try await txn.rowStore.deleteSync(table: "drawers", where: key)
                        }
                    } else {
                        _ = try await f.seam.rowStore.deleteSync(table: "drawers", where: key)
                    }
                }
                try await expectIntact(f, label)
            }
        }
    }

    @Test("a peer's expunge, a drawer row sent tombstoned, is refused for a drawer that was ever accepted")
    func expungedRowIsRefused() async throws {
        for mark in Mark.allCases {
            let f = try await fixture()
            try await seed(f, mark)
            let sent = try await expungedRow(f)
            await expectRefused("\(mark)") {
                _ = try await f.seam.rowStore.upsertSync(table: "drawers", values: sent, conflictColumns: ["id"])
            }
            try await expectIntact(f, "\(mark)")
        }
    }

    /// Forged erase rows, each carrying one erase marker alone. `tombstonedAt`
    /// with the state left as stored hides the drawer from every reader and puts
    /// it in the integrity sweep's set; a tombstoned state under the id's other
    /// letter case would file a twin of the held drawer. Each is refused, directly
    /// and inside a transaction, and the drawer stays the only row with its id.
    @Test("each erase marker alone is refused: tombstonedAt with the state as stored, and the other id spelling")
    func eachEraseMarkerAloneIsRefused() async throws {
        let vectors = ["tombstonedAt only", "tombstonedAt under another key case", "uppercase id, tombstoned state"]
        for vector in vectors {
            for inTransaction in [false, true] {
                let f = try await fixture()
                try await seed(f, .auditAndBit)
                var sent = try await expungedRow(f)
                switch vector {
                case "tombstonedAt only":
                    sent["adjectiveBitmap"] = try await storedRow(f)["adjectiveBitmap"]
                    sent["tombstonedAt"] = .timestamp(t(1_700_000_500))
                case "tombstonedAt under another key case":
                    sent["adjectiveBitmap"] = try await storedRow(f)["adjectiveBitmap"]
                    sent["TOMBSTONEDAT"] = .timestamp(t(1_700_000_500))
                default:
                    sent["id"] = .text(Self.id.uppercased())
                }
                let row = sent
                let label = "\(vector) inTransaction=\(inTransaction)"
                await expectRefused(label) {
                    if inTransaction {
                        try await f.seam.transaction(isolation: .serializable) { txn in
                            _ = try await txn.rowStore.upsertSync(table: "drawers", values: row, conflictColumns: ["id"])
                        }
                    } else {
                        _ = try await f.seam.rowStore.upsertSync(table: "drawers", values: row, conflictColumns: ["id"])
                    }
                }
                try await expectIntact(f, label)
                let twins = try await f.raw.rowStore.count(table: "drawers",
                    where: .idEq(Column(table: "drawers", name: "id"), Self.id))
                #expect(twins == 1, "\(label): no twin row")
            }
        }
    }

    private func storedRow(_ f: Fixture) async throws -> [String: TypedValue] {
        try #require(try await f.raw.rowStore.query(table: "drawers", where: key, orderBy: [],
                                                   limit: 1, offset: nil).first).values
    }

    @Test("a peer's tombstone or expunge of a drawer never accepted here is applied")
    func neverAcceptedIsApplied() async throws {
        let f = try await fixture()
        try await seed(f, nil)
        let sent = try await expungedRow(f)
        _ = try await f.seam.rowStore.upsertSync(table: "drawers", values: sent, conflictColumns: ["id"])
        #expect(try await f.store.getDrawer(id: Self.id)?.state == .tombstoned, "the expunge lands")
        #expect(try await f.seam.rowStore.deleteSync(table: "drawers", where: key) == 1, "the tombstone lands")
        #expect(try await f.store.getDrawer(id: Self.id) == nil)
    }
}
