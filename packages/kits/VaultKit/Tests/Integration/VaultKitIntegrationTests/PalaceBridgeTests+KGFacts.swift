import Testing
import Foundation
import SQLite3
import LocusKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
@testable import VaultKit

extension PalaceBridgeTests {
    // MARK: - Foreign-anchor rejection

    @Test("CAND-042: KG fact with a sourceDrawerID that has no corresponding lineage in the estate is rejected")
    func foreignAnchorFactRejected() async throws {
        // Import the fixture palace first so the estate has some drawers.
        let (kit, handle) = try await openEstate()
        let bridge = PalaceBridge(kit: kit)
        // The test's one instant for every import; after
        // openEstate's 1_767_225_600 open instant.
        let now = Date(timeIntervalSince1970: 1_790_000_000)

        _ = try await bridge.importPalace(
            at: PalaceImportTestSupport.fixturePalaceURL, into: handle, now: now
        )

        // Capture the count of KG facts after the first (real) import.
        let kgFactsBefore = try await kit.recallKGFacts(handle)

        // Build a synthetic palace directory with a knowledge_graph.sqlite3
        // whose single triple references a source_drawer_id that does not
        // correspond to any lineage in the estate. The foreign ID can never
        // map to an existing lineage because DrawerMapping.lineageID is
        // deterministic (UUIDv5 from the source key), so a random string
        // will never collide with an imported drawer's lineageID.
        //
        // Note: PalaceBridge reads the KG store from
        // `<palaceRoot>/knowledge_graph.sqlite3` (MemPalaceChromaAdapter.knowledgeGraphRelativePath),
        // so the file must be at the root of the synthetic palace directory.
        let syntheticPalace = FileManager.default.temporaryDirectory
            .appendingPathComponent("synthetic-palace-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: syntheticPalace) }
        try FileManager.default.createDirectory(
            at: syntheticPalace, withIntermediateDirectories: true)
        let kgPath = syntheticPalace.appendingPathComponent("knowledge_graph.sqlite3").path

        // Create the KG SQLite file through PersistenceKit's initialised
        // SQLCipher route, with read-write/create access for the fixture.
        var dbHandle: OpaquePointer?
        let openResult = try SQLiteOpen.sqliteOpenV2(
            kgPath, &dbHandle, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
        #expect(openResult == SQLITE_OK, "cannot create temp KG db")
        let createSQL = """
            CREATE TABLE triples (
                id TEXT PRIMARY KEY,
                subject TEXT NOT NULL DEFAULT '',
                predicate TEXT NOT NULL DEFAULT '',
                object TEXT NOT NULL DEFAULT '',
                valid_from TEXT,
                valid_to TEXT,
                confidence REAL,
                source_drawer_id TEXT NOT NULL DEFAULT ''
            );
            INSERT INTO triples (id, subject, predicate, object, source_drawer_id)
            VALUES ('t-foreign', 'alien:subject', 'alien:predicate', 'alien:object',
                    'totally-foreign-drawer-id-not-in-estate');
            CREATE TABLE entities (id TEXT PRIMARY KEY, name TEXT, type TEXT,
                                   properties TEXT, created_at TEXT);
            """
        sqlite3_exec(dbHandle, createSQL, nil, nil, nil)
        sqlite3_close(dbHandle)

        // importPalace of the synthetic palace. The foreign-anchor triple
        // must be rejected (itemsSkipped incremented).
        let second = try await bridge.importPalace(
            at: syntheticPalace, into: handle, now: now
        )
        let kgFactsAfter = try await kit.recallKGFacts(handle)

        // The foreign-anchor triple must be counted as skipped.
        #expect(second.itemsSkipped >= 1,
            "CAND-042 regression: foreign-anchor KG fact must be rejected (itemsSkipped >= 1)")
        // The KG fact count must not grow — the foreign-anchor fact was rejected.
        #expect(kgFactsAfter.count == kgFactsBefore.count,
            "CAND-042 regression: foreign-anchor KG fact must not land in the estate")
    }

    // MARK: - KG fact deduplication on re-import

    @Test("CAND-049: re-importing an identical KG fact does not create a duplicate")
    func kgFactDeduplicationOnReimport() async throws {
        let (kit, handle) = try await openEstate()
        let bridge = PalaceBridge(kit: kit)
        let now = Date(timeIntervalSince1970: 1_790_000_000)

        // First import brings KG facts in from the fixture.
        let first = try await bridge.importPalace(
            at: PalaceImportTestSupport.fixturePalaceURL, into: handle, now: now
        )
        let kgFactsAfterFirst = try await kit.recallKGFacts(handle)
        let countAfterFirst = kgFactsAfterFirst.count

        // Re-import the same fixture. Without dedup, every triple would create
        // a new KGFact row, doubling the count each time.
        let second = try await bridge.importPalace(
            at: PalaceImportTestSupport.fixturePalaceURL, into: handle, now: now
        )
        let kgFactsAfterSecond = try await kit.recallKGFacts(handle)
        let countAfterSecond = kgFactsAfterSecond.count

        // The first import must have written some KG facts (fixture guard).
        #expect(first.fdcUnclassified > 0,
            "fixture must produce at least one KG fact on first import")
        // The second import's itemsSkipped must account for the duplicate facts.
        #expect(second.itemsSkipped > 0,
            "CAND-049 regression: re-import should skip duplicate KG facts")
        // KG fact count must not grow on re-import — all identical facts must be deduped.
        #expect(countAfterSecond == countAfterFirst,
            "CAND-049 regression: re-import must not duplicate KG facts (count must be stable)")
    }
}
