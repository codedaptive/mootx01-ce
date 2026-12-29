// DrawerCorruptLineageIDReadBackTests.swift

import Foundation
import Testing
import PersistenceKitSQLite
import SQLite3
@testable import LocusKit
import PersistenceKit
import PersistenceKitInMemory

// MARK: - lineageID corruption tests

@Suite("DrawerStore corrupt lineageID read-back", .scratchDirectory)
struct DrawerCorruptLineageIDReadBackTests {

    @Test("corrupt non-empty lineageID TEXT throws corruptStoredValue, not random UUID")
    func corruptLineageIDThrows() async throws {
        let url = TestStorage.tempURL()

        let drawerID = TestStorage.tid("lineage-corrupt-d1")
        // Write via store, then let store go out of scope (WAL checkpoint).
        do {
            let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)
            try await store.addDrawer(sampleDrawer(id: "lineage-corrupt-d1"),
                                      now: corruptReadBackT(1_700_000_000))
            // Verify clean round-trip before corruption.
            let clean = try await store.getDrawer(id: drawerID)
            #expect(clean != nil)
        }

        // Store is out of scope — WAL checkpointed. Corrupt the lineageID.
        try rawExec(url, """
            UPDATE "drawers" SET "lineageID" = 'NOT-A-UUID'
            WHERE "id" = '\(drawerID)'
            """)

        // Reopen and attempt read-back — must throw, not silently substitute.
        let store2 = try await TestStorage.openStore(url)
        await #expect(throws: LocusKitError.corruptStoredValue(
            table: "drawers",
            column: "lineageID",
            storedText: "NOT-A-UUID"
        )) {
            _ = try await store2.getDrawer(id: drawerID)
        }
    }

    @Test("empty-string lineageID is the intentional unset sentinel — does not throw")
    func emptyLineageIDYieldsFreshUUID() async throws {
        let url = TestStorage.tempURL()

        let drawerID = TestStorage.tid("lineage-empty-d2")
        do {
            let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)
            try await store.addDrawer(sampleDrawer(id: "lineage-empty-d2"),
                                      now: corruptReadBackT(1_700_000_000))
        }

        // Force lineageID to empty string — the documented "unset" sentinel
        // that becomes a fresh per-row UUID on read-back (intentional contract).
        try rawExec(url, """
            UPDATE "drawers" SET "lineageID" = ''
            WHERE "id" = '\(drawerID)'
            """)

        let store2 = try await TestStorage.openStore(url)
        // Must not throw; the resulting drawer has a fresh (non-nil) UUID.
        let d = try await store2.getDrawer(id: drawerID)
        let lineage = try #require(d?.lineageID)
        // A fresh UUID is never the nil UUID (all-zeros).
        #expect(lineage != UUID(uuidString: "00000000-0000-0000-0000-000000000000")!)
    }

    @Test("valid UUID lineageID round-trips without throwing")
    func validLineageIDRoundTrips() async throws {
        let url = TestStorage.tempURL()

        let fixedLineage = UUID()
        let drawerID = TestStorage.tid("lineage-valid-d3")
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)
        try await store.addDrawer(sampleDrawer(id: "lineage-valid-d3",
                                               lineageID: fixedLineage),
                                  now: corruptReadBackT(1_700_000_000))
        let d = try await store.getDrawer(id: drawerID)
        #expect(d?.lineageID == fixedLineage)
    }
}
