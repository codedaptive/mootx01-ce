// InboundErasedDrawerGuardTests+ErasedDrawerRefusals.swift
// InboundErasedDrawerGuardTests: cases 1 to 3, ledger only, tombstone only, an erase marker for an erased drawer, and spelling.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SQLite3
import SubstrateTypes
import Testing
@testable import LocusKit

extension InboundErasedDrawerGuardTests {
    /// The scrubbed row after an expunge: content empty, `tombstonedAt` set,
    /// and the ledger holds the id.
    private func expectScrubbed(_ s: Snapshot, _ label: String) {
        #expect(s.rows.count == 1, "\(label): one stored row")
        #expect(s.rows.first?["content"] == .text(""), "\(label): content stays scrubbed")
        #expect(s.rows.first?["tombstonedAt"].map { $0 != .null } == true, "\(label): tombstonedAt stays set")
        #expect(s.ledger.count == 1, "\(label): the ledger holds the id")
    }

    // MARK: Cases 1 and 3: the erase was never stamped outbound, or is an update

    @Test("case 1/3: an inbound upsert of the pre-erase content of an expunged drawer is refused, every entry point")
    func preEraseCopyIsRefused() async throws {
        for entry in Entry.allCases {
            let f = try await fixture()
            let preErase = try await fileAndExpunge(f)
            let before = try await snapshot(f)
            expectScrubbed(before, "\(entry)")
            await expectRefused("\(entry)") { try await write(f, entry, insert: false, preErase) }
            #expect(try await snapshot(f) == before, "\(entry): row and ledger unchanged")
        }
    }

    // MARK: Case 2: a peer copy with a newer HLC

    /// The HLC a sync engine compares is record metadata, not a drawers
    /// column, so the seam never sees it: the newer copy here is the one a
    /// peer edited after the erase (new content, a later `filedAt`), which
    /// LWW would apply because its HLC is newer.
    @Test("case 2: an inbound copy with a newer HLC and edited content is refused")
    func newerCopyIsRefused() async throws {
        for entry in Entry.allCases {
            let f = try await fixture()
            var sent = try await fileAndExpunge(f)
            sent["content"] = .text("the peer edited the note after the erase")
            sent["filedAt"] = .timestamp(t(1_800_000_000))
            let before = try await snapshot(f)
            await expectRefused("\(entry)") { try await write(f, entry, insert: false, sent) }
            #expect(try await snapshot(f) == before, "\(entry): row and ledger unchanged")
        }
    }

    // MARK: Ledger only

    @Test("ledger only: a ledgered id with no held row refuses an insert")
    func ledgerOnlyIsRefused() async throws {
        for entry in Entry.allCases {
            let f = try await fixture()
            let preErase = try await fileAndExpunge(f)
            // Remove the scrubbed row below the store; the ledger stays.
            var db: OpaquePointer?
            #expect(try SQLiteOpen.sqliteOpenV2(f.url.path, &db, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil) == SQLITE_OK)
            #expect(sqlite3_exec(db, "DELETE FROM drawers WHERE id = '\(Self.id)';", nil, nil, nil) == SQLITE_OK)
            sqlite3_close(db)
            let before = try await snapshot(f)
            #expect(before.rows.isEmpty && before.ledger.count == 1, "\(entry): ledger only")
            await expectRefused("\(entry)") { try await write(f, entry, insert: true, preErase) }
            #expect(try await snapshot(f) == before, "\(entry): no row written, ledger unchanged")
        }
    }

    // MARK: Tombstone only

    /// A tombstoned row with no ledger entry: the shape a peer's erase leaves on an
    /// estate that holds no ledger entry for it. The row is written below the seam,
    /// so the ledger stays empty.
    @Test("tombstone only: a tombstoned drawer with no ledger entry refuses a later write")
    func tombstoneOnlyIsRefused() async throws {
        for entry in Entry.allCases {
            let f = try await fixture()
            try await f.store.addDrawer(drawer(), now: TestInstant.now)
            let preErase = try #require(try await storedRows(f).first)
            _ = try await f.raw.rowStore.update(table: "drawers",
                values: ["content": .text(""), "tombstonedAt": .timestamp(t(1_700_000_400))],
                where: drawerKey)
            let before = try await snapshot(f)
            #expect(before.ledger.isEmpty, "\(entry): no ledger entry")
            #expect(before.rows.first?["tombstonedAt"].map { $0 != .null } == true, "\(entry): tombstoned")
            await expectRefused("\(entry)") { try await write(f, entry, insert: false, preErase) }
            #expect(try await snapshot(f) == before, "\(entry): row unchanged")
        }
    }

    // MARK: An erase marker for an already erased drawer

    @Test("an inbound erase marker for a drawer already erased here is refused, independent of HLC")
    func eraseMarkerForErasedDrawerIsRefused() async throws {
        let f = try await fixture()
        _ = try await fileAndExpunge(f)
        var marker = try #require(try await storedRows(f).first)
        marker["tombstonedAt"] = .timestamp(t(1_700_000_900))
        let before = try await snapshot(f)
        await expectRefused("erase marker") {
            _ = try await f.seam.rowStore.upsertSync(table: "drawers", values: marker, conflictColumns: ["id"])
        }
        #expect(try await snapshot(f) == before, "row and ledger unchanged")
    }

    // MARK: Spelling

    @Test("spelling: erased under one letter case, inbound under the other, either direction, is refused")
    func otherSpellingIsRefused() async throws {
        // Swift erased (uppercase ledger), the inbound row is Rust-spelled.
        do {
            let f = try await fixture()
            var sent = try await fileAndExpunge(f)
            sent["id"] = .text(Self.id.lowercased())
            let before = try await snapshot(f)
            await expectRefused("lowercase inbound") {
                _ = try await f.ceiling.rowStore.upsertSync(table: "drawers", values: sent, conflictColumns: ["id"])
            }
            #expect(try await snapshot(f) == before, "lowercase inbound: no twin row, ledger unchanged")
        }
        // A Rust-spelled ledger entry (lowercase), no held row, the inbound
        // row Swift-spelled. (An `id` key sent under another letter case is
        // refused before this rule, by `refuseCaseVariantColumns`.)
        do {
            let f = try await fixture()
            try await f.store.addDrawer(drawer(), now: TestInstant.now)
            var sent = try #require(try await storedRows(f).first)
            var db: OpaquePointer?
            #expect(try SQLiteOpen.sqliteOpenV2(f.url.path, &db, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil) == SQLITE_OK)
            #expect(sqlite3_exec(db, "DELETE FROM drawers WHERE id = '\(Self.id)';", nil, nil, nil) == SQLITE_OK)
            sqlite3_close(db)
            try await ErasureLedgerOps.recordErasure(rowStore: f.raw.rowStore, drawerId: Self.id.lowercased(),
                                                     erasedHlc: HLC(physicalTime: 1, logicalCount: 0, nodeID: 1))
            sent["id"] = .text(Self.id)
            let before = try await snapshot(f)
            await expectRefused("rust ledger") {
                _ = try await f.seam.rowStore.insertSync(table: "drawers", values: sent)
            }
            #expect(try await snapshot(f) == before, "rust ledger: nothing written")
        }
    }
}
