import Testing
import Foundation
import SQLite3
import LocusKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
@testable import VaultKit

// PalaceBridge refused-batch tests.
//
// A typed `VerbError.disciplineViolation` refusal inside a palace import does not abort the
// import. A refused chroma window re-runs one frame at a time as captureBatch batches of one.
// A refused frame counts in `drawersSkippedPartialWrite` when its lineage already exists and in
// `itemsSkipped` when it does not. Committed frames count as written or updated. The KG entity
// pass refuses the same way through `kit.capture`. The import then files its receipt. Any error
// that is not the typed refusal still throws out of `importPalace`.
//
// Fixture values are plain ASCII with no quote characters, because the palace builders splice
// them straight into SQL text.
@Suite("PalaceBridge refused batch (palace half)")
struct PalaceRefusedBatchTests {

    // MARK: - Fixtures

    /// Instant of the second, refused import: one hour after `PalaceImportTestSupport.fixedNow`.
    /// The two receipts file at different instants, so a test picks the second one by `filedAt`.
    static let secondImportNow = Date(timeIntervalSince1970: 1_765_003_600)

    /// Two rows. A refusal on the first leaves the second to commit, so the counts show both
    /// outcomes in one window.
    static let chromaRows: [PalaceImportTestSupport.ChromaRow] = [
        PalaceImportTestSupport.ChromaRow(embeddingID: "refused-batch-row-one", content: "row one body"),
        PalaceImportTestSupport.ChromaRow(embeddingID: "refused-batch-row-two", content: "row two body"),
    ]

    /// Opens a fresh in-memory estate and keeps the storage handle. The pend fixture writes belief-state bits
    /// into the row store, because no public verb sets `pending`.
    func openEstateKeepingStorage() async throws -> (GeniusLocusKit, EstateHandle, InMemoryStorage) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "palace-refused-batch-tests")
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_767_225_600))
        let handle = try await kit.open(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_767_225_600))
        return (kit, handle, storage)
    }

    /// A fresh palace root directory. The caller removes it.
    private func makePalaceRoot() -> URL {
        FileManager.default.temporaryDirectory
            .appendingPathComponent("palace-refused-\(UUID().uuidString)", isDirectory: true)
    }

    /// Writes a palace whose `palace/chroma.sqlite3` holds one `mempalace_drawers` row per entry,
    /// each row carrying `exportabilityLabel`. The schema is `PalaceImportTestSupport.chromaSchemaSQL`.
    /// The import reads no closets and no tunnels here.
    func makeChromaPalace(rows: [PalaceImportTestSupport.ChromaRow], exportabilityLabel: String) throws -> URL {
        let palace = makePalaceRoot()
        do {
            let subdir = palace.appendingPathComponent("palace", isDirectory: true)
            try FileManager.default.createDirectory(at: subdir, withIntermediateDirectories: true)
            var db: OpaquePointer?
            guard try SQLiteOpen.sqliteOpenV2(
                subdir.appendingPathComponent("chroma.sqlite3").path, &db,
                SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil) == SQLITE_OK else {
                // A non-OK SQLite open can return a handle, so close it before throwing.
                sqlite3_close(db)
                throw NSError(domain: "PalaceRefusedBatchTests", code: 2,
                              userInfo: [NSLocalizedDescriptionKey: "cannot open temp chroma db"])
            }
            defer { sqlite3_close(db) }

            try PalaceImportTestSupport.runFixtureSQL(db, PalaceImportTestSupport.chromaSchemaSQL)

            for (index, row) in rows.enumerated() {
                let rowID = index + 1
                try PalaceImportTestSupport.runFixtureSQL(db, """
                    INSERT INTO embeddings (id, segment_id, embedding_id, seq_id)
                    VALUES (\(rowID), 'seg-1', '\(row.embeddingID)', x'00');
                    INSERT INTO embedding_metadata (id, key, string_value)
                    VALUES (\(rowID), 'chroma:document', '\(row.content)');
                    INSERT INTO embedding_metadata (id, key, string_value)
                    VALUES (\(rowID), 'exportability', '\(exportabilityLabel)');
                    """)
            }
        } catch {
            try? FileManager.default.removeItem(at: palace)
            throw error
        }
        return palace
    }

    /// Writes a palace whose `knowledge_graph.sqlite3` holds one entity and no triples. The import
    /// reads both tables, so both exist. With no chroma file, the drawer pass is skipped and the
    /// entity is the only drawer written.
    func makeKGPalace(entityID: String, name: String) throws -> URL {
        let palace = makePalaceRoot()
        do {
            try FileManager.default.createDirectory(at: palace, withIntermediateDirectories: true)
            var db: OpaquePointer?
            guard try SQLiteOpen.sqliteOpenV2(
                palace.appendingPathComponent("knowledge_graph.sqlite3").path, &db,
                SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil) == SQLITE_OK else {
                sqlite3_close(db)
                throw NSError(domain: "PalaceRefusedBatchTests", code: 3,
                              userInfo: [NSLocalizedDescriptionKey: "cannot open temp KG db"])
            }
            defer { sqlite3_close(db) }

            // created_at is NULL, so the entity carries no event time and falls back to `now`.
            try PalaceImportTestSupport.runFixtureSQL(db, """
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
                CREATE TABLE entities (id TEXT PRIMARY KEY, name TEXT, type TEXT,
                                       properties TEXT, created_at TEXT);
                INSERT INTO entities (id, name, type, properties, created_at)
                VALUES ('\(entityID)', '\(name)', 'concept', '{}', NULL);
                """)
        } catch {
            try? FileManager.default.removeItem(at: palace)
            throw error
        }
        return palace
    }

    /// Sets the head of `lineage` to Pending: bits 0-5 of `adjectiveBitmap` take `State.pending`
    /// and every other bit is kept. The head is read back before this returns, so a refusal the
    /// test asserts later comes from a head that really is Pending.
    func pendHead(
        of lineage: UUID, kit: GeniusLocusKit, handle: EstateHandle, storage: InMemoryStorage
    ) async throws {
        let before = try await kit.allDrawers(in: handle).filter { $0.lineageID == lineage }
        #expect(before.count == 1, "fixture: the lineage must hold exactly one drawer before pending")
        let head = try #require(before.first)
        let bitmap = (head.adjectiveBitmap & ~Int64(63)) | Int64(State.pending.rawValue)
        _ = try await storage.rowStore.update(
            table: "drawers",
            values: ["adjectiveBitmap": .bitmap(bitmap)],
            where: .eq(Column(table: "drawers", name: "id"), .text(head.id)))

        let after = try await kit.allDrawers(in: handle).first { $0.id == head.id }
        let reread = try #require(after)
        #expect((reread.adjectiveBitmap & 63) == Int64(State.pending.rawValue),
            "fixture: the head must read back as pending")
    }

    /// The chroma scenario shared by `refusedChromaUpdateIsCountedAndImportContinues` and
    /// `palaceReceiptCarriesDrawersSkippedPartialWrite`. Import 1 files the rows with exportability
    /// `public`. The first row's head is then set to Pending. Import 2 files the same rows with
    /// exportability `private`, so every row is an update, and the first row's update is the one
    /// the estate refuses. Returns import 2's report and the pended lineage. Both palaces are
    /// deleted before this returns.
    func runRefusedChromaScenario(
        kit: GeniusLocusKit, handle: EstateHandle, storage: InMemoryStorage
    ) async throws -> (report: ImportReport, pendedLineage: UUID) {
        let bridge = PalaceBridge(kit: kit)

        let firstPalace = try makeChromaPalace(rows: Self.chromaRows, exportabilityLabel: "public")
        defer { try? FileManager.default.removeItem(at: firstPalace) }
        let first = try await bridge.importPalace(at: firstPalace, into: handle, now: PalaceImportTestSupport.fixedNow)
        #expect(first.drawersWritten == Self.chromaRows.count, "fixture: import 1 must write every row")

        let pendedLineage = DrawerMapping.lineageID(forStableSourceKey: Self.chromaRows[0].embeddingID)
        try await pendHead(of: pendedLineage, kit: kit, handle: handle, storage: storage)

        let secondPalace = try makeChromaPalace(rows: Self.chromaRows, exportabilityLabel: "private")
        defer { try? FileManager.default.removeItem(at: secondPalace) }
        let report = try await bridge.importPalace(at: secondPalace, into: handle, now: Self.secondImportNow)
        return (report, pendedLineage)
    }
}
