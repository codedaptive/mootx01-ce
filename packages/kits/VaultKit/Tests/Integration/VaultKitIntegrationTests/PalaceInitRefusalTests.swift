import Testing
import Foundation
import SQLite3
import LocusKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
@testable import EstateEncryption
@testable import VaultKit

// PalaceInitRefusal: a refused SQLite initialisation reaches the palace import unchanged.
//
// `SQLiteOpen.sqliteOpenV2` reads the recorded `sqlite3_initialize()` result before every open. A
// failed result refuses the open with `StorageError.sqliteInitializeFailed(rc:)` and opens nothing.
// Every VaultKit read of a MemPalace store reaches SQLite through one common open,
// `SQLiteReadOnly.init` (SQLiteReadOnly.swift), so the typed refusal must surface from
// `importPalace` and from `importMemPalace` with its rc intact. It must not come back as a
// VaultKit adapter error, and the estate's drawer, tunnel, KG fact and VaultKit receipt counts must not
// change.
//
// The seam is `EstateEncryptionMigrator.sqliteInitializeOverride`, a TaskLocal. It is installed only
// around the VaultKit call. Fixtures and the estate are built outside it, so the fixture opens run
// for real and only the import sees the refusal.
//
// Each refusal test asserts that the seam was read at least once. That proves the open reached the
// initialisation check, so a pass cannot come from a path that never touched SQLite. Each control
// runs the same fixture with no seam and must import, which shows the fixture is valid and that the
// refusal comes from the seam alone.
//
// Fixture values are plain ASCII with no quote characters, because the palace builders splice them
// straight into SQL text.

/// The shared refusal vector: the rc the seam records for a failed initialisation. 21 is
/// `SQLITE_MISUSE`. Every refusal test asserts the thrown rc equals this value exactly.
let refusalRC: Int32 = 21

@Suite("PalaceInitRefusal: a refused SQLite initialise reaches the palace import unchanged")
struct PalaceInitRefusalTests {

    // MARK: - Fixtures

    /// The wing every chroma fixture row carries; tunnel observations span every wing.
    private static let wing = "refusal-wing"

    /// Two rows. A control import writes both, so a count of two shows every row landed.
    static let chromaRows: [PalaceImportTestSupport.ChromaRow] = [
        PalaceImportTestSupport.ChromaRow(embeddingID: "init-refusal-row-one", content: "row one body"),
        PalaceImportTestSupport.ChromaRow(embeddingID: "init-refusal-row-two", content: "row two body"),
    ]

    /// A fresh in-memory estate and its handle. The estate is not SQLite-backed, so no step here
    /// goes through the seam.
    func openEstate() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "palace-init-refusal-tests")
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_767_225_600))
        let handle = try await kit.open(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_767_225_600))
        return (kit, handle)
    }

    /// A fresh palace root directory. The caller removes it.
    private func makePalaceRoot() -> URL {
        FileManager.default.temporaryDirectory
            .appendingPathComponent("palace-init-refusal-\(UUID().uuidString)", isDirectory: true)
    }

    /// A palace root holding `palace/chroma.sqlite3` only. The file has no `knowledge_graph.sqlite3`
    /// and there is no `tunnels.json`. Each row carries a document, the `public` exportability label
    /// and the shared wing. The schema is `PalaceImportTestSupport.chromaSchemaSQL`.
    func makeChromaPalace() throws -> URL {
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
                throw NSError(domain: "PalaceInitRefusalTests", code: 2,
                              userInfo: [NSLocalizedDescriptionKey: "cannot open temp chroma db"])
            }
            defer { sqlite3_close(db) }

            try PalaceImportTestSupport.runFixtureSQL(db, PalaceImportTestSupport.chromaSchemaSQL)

            for (index, row) in Self.chromaRows.enumerated() {
                let rowID = index + 1
                try PalaceImportTestSupport.runFixtureSQL(db, """
                    INSERT INTO embeddings (id, segment_id, embedding_id, seq_id)
                    VALUES (\(rowID), 'seg-1', '\(row.embeddingID)', x'00');
                    INSERT INTO embedding_metadata (id, key, string_value)
                    VALUES (\(rowID), 'chroma:document', '\(row.content)');
                    INSERT INTO embedding_metadata (id, key, string_value)
                    VALUES (\(rowID), 'exportability', 'public');
                    INSERT INTO embedding_metadata (id, key, string_value)
                    VALUES (\(rowID), 'wing', '\(Self.wing)');
                    """)
            }
        } catch {
            try? FileManager.default.removeItem(at: palace)
            throw error
        }
        return palace
    }

    /// A palace root holding `knowledge_graph.sqlite3` only. It has one entity and one triple, and no
    /// chroma file and no `tunnels.json`. The entity becomes one drawer and the triple one KG fact, so
    /// the control shows both writes and the refused import shows neither.
    func makeKGPalace() throws -> URL {
        let palace = makePalaceRoot()
        do {
            try FileManager.default.createDirectory(at: palace, withIntermediateDirectories: true)
            var db: OpaquePointer?
            guard try SQLiteOpen.sqliteOpenV2(
                palace.appendingPathComponent("knowledge_graph.sqlite3").path, &db,
                SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil) == SQLITE_OK else {
                sqlite3_close(db)
                throw NSError(domain: "PalaceInitRefusalTests", code: 3,
                              userInfo: [NSLocalizedDescriptionKey: "cannot open temp KG db"])
            }
            defer { sqlite3_close(db) }

            // created_at is NULL, so the entity carries no event time and falls back to `now`. The
            // triple's valid_from, valid_to and confidence are NULL, so it yields exactly one KG fact.
            // Its source_drawer_id is empty, so it needs no anchor drawer in the estate.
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
                VALUES ('init-refusal-entity-1', 'refusal entity', 'concept', '{}', NULL);
                INSERT INTO triples (id, subject, predicate, object, valid_from, valid_to,
                                     confidence, source_drawer_id)
                VALUES ('init-refusal-triple-1', 'refusal subject', 'relates', 'refusal object',
                        NULL, NULL, NULL, '');
                """)
        } catch {
            try? FileManager.default.removeItem(at: palace)
            throw error
        }
        return palace
    }

    // MARK: - Estate state and error capture

    /// Counts exposed by public GeniusLocusKit reads: drawers, tunnels across every wing, KG facts
    /// including retired states, and non-tombstoned diary entries filed by VaultKit. These observations
    /// retain the APIs' visibility filters; unchanged counts are not an audit of every possible write
    /// or of changes to existing rows. With no `tunnels.json`, the tunnel count is only a write tripwire,
    /// not evidence that the tunnel-import stage was reached. Success controls also prove a receipt
    /// is observable through the same counter used by the refusal tests.
    struct EstateCounts: Equatable, Sendable {
        let drawers: Int
        let tunnels: Int
        let facts: Int
        let receipts: Int
    }

    /// Read estate counts outside the initialization seam, without reaching around GeniusLocusKit.
    func estateCounts(_ kit: GeniusLocusKit, _ handle: EstateHandle) async throws -> EstateCounts {
        let drawers = try await kit.allDrawers(in: handle).count
        let tunnels = try await kit.allTunnels(in: handle).count
        let facts = try await kit.recallKGFactTimeline(handle).count
        let diaryEntries = try await kit.recallDiaryEntries(handle)
        let receipts = diaryEntries.filter { $0.agentName == VaultBridge.receiptAgentName }.count
        return EstateCounts(drawers: drawers, tunnels: tunnels, facts: facts, receipts: receipts)
    }

    /// The error `body` throws, or nil when `body` returns. A refusal test asserts on this value.
    func errorThrown<T>(_ body: () async throws -> T) async -> (any Error)? {
        do {
            _ = try await body()
            return nil
        } catch {
            return error
        }
    }

    /// Checks the refusal the seam must produce. The seam was read at least once, so the open reached
    /// the initialisation check. The thrown error is the typed `StorageError` with rc 21, and it is not
    /// a `VaultKitError`, which would mean a VaultKit path replaced or wrapped the refusal.
    func expectInitRefusal(
        _ thrown: (any Error)?, seam: EstateEncryptionMigrator.SQLiteInitializeOverride
    ) throws {
        #expect(seam.initialiserRuns >= 1,
                "the seam was never read: the open did not reach SQLite initialisation")
        let error = try #require(thrown, "the import returned: no refusal was thrown")
        #expect((error as? StorageError) == .sqliteInitializeFailed(rc: refusalRC),
                "thrown: \(error)")
        #expect(!(error is VaultKitError), "a VaultKit error replaced the refusal: \(error)")
    }
}
