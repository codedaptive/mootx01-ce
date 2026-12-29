// DrawerCorruptFiledAtReadBackTests.swift

import Foundation
import Testing
import PersistenceKitSQLite
import SQLite3
@testable import LocusKit
import PersistenceKit
import PersistenceKitInMemory

// MARK: - filedAt / date corruption tests

@Suite("DrawerStore corrupt filedAt read-back", .scratchDirectory)
struct DrawerCorruptFiledAtReadBackTests {

    @Test("corrupt filedAt TEXT surfaces a fail-loud error, not epoch-0")
    func corruptFiledAtNotFabricated() async throws {
        let url = TestStorage.tempURL()

        let drawerID = TestStorage.tid("filedat-corrupt-d1")
        do {
            let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)
            try await store.addDrawer(sampleDrawer(id: "filedat-corrupt-d1"),
                                      now: corruptReadBackT(1_700_000_000))
        }

        // Corrupt filedAt with a non-empty, non-ISO8601 string.
        // For this timestamp column, SQLite's readColumn throws
        // StorageError.corruptStoredValue before the row reaches drawerFromRow.
        // InMemory passes the TEXT through to drawerFromRow, which throws
        // LocusKitError.corruptStoredValue (see DrawerFromRowDateDecodeTests).
        try rawExec(url, """
            UPDATE "drawers" SET "filedAt" = 'NOT-A-DATE'
            WHERE "id" = '\(drawerID)'
            """)

        let store2 = try await TestStorage.openStore(url)
        // The read must fail loudly with the SPECIFIC corruption error. A catch-all here
        // would also pass on a nil return or a wrong error type, proving less than the contract.
        await #expect(throws: StorageError.corruptStoredValue(
            table: "drawers",
            column: "filedAt",
            storedText: "NOT-A-DATE"
        )) {
            _ = try await store2.getDrawer(id: drawerID)
        }
    }

    @Test("corrupt tombstonedAt TEXT surfaces a fail-loud error, not epoch-0 tombstone")
    func corruptTombstonedAtNotFabricated() async throws {
        // tombstonedAt is declared ColumnType.timestamp in the schema; the SQLite
        // backend's readColumn throws StorageError.corruptStoredValue before the row reaches
        // optDate(). A corrupt tombstonedAt must surface as an error — never silently
        // become Date(timeIntervalSince1970: 0), which would fabricate a real
        // 1970-01-01 tombstone date that misrepresents the drawer's state.
        let url = TestStorage.tempURL()

        let drawerID = TestStorage.tid("tombstone-corrupt-d1")
        do {
            let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)
            try await store.addDrawer(sampleDrawer(id: "tombstone-corrupt-d1"),
                                      now: corruptReadBackT(1_700_000_000))
            let live = try await store.getDrawer(id: drawerID)
            #expect(live?.tombstonedAt == nil)
        }

        // Corrupt tombstonedAt with a non-empty, non-ISO8601 string.
        try rawExec(url, """
            UPDATE "drawers" SET "tombstonedAt" = 'NOT-A-DATE'
            WHERE "id" = '\(drawerID)'
            """)

        let store2 = try await TestStorage.openStore(url)
        // The read must fail loudly with the SPECIFIC corruption error (see
        // corruptFiledAtNotFabricated above).
        await #expect(throws: StorageError.corruptStoredValue(
            table: "drawers",
            column: "tombstonedAt",
            storedText: "NOT-A-DATE"
        )) {
            _ = try await store2.getDrawer(id: drawerID)
        }
    }

    @Test("valid filedAt round-trips without fabrication")
    func validFiledAtRoundTrips() async throws {
        let url = TestStorage.tempURL()

        let now = corruptReadBackT(1_700_000_000)
        let drawerID = TestStorage.tid("filedat-valid-d1")
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: now)
        try await store.addDrawer(sampleDrawer(id: "filedat-valid-d1"), now: now)
        let d = try await store.getDrawer(id: drawerID)
        // filedAt must round-trip within ISO8601 millisecond precision.
        let diff = abs(d!.filedAt.timeIntervalSince(now))
        #expect(diff < 0.001)
    }
}
