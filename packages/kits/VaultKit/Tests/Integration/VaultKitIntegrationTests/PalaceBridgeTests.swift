import Testing
import Foundation
import SQLite3
import LocusKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
@testable import VaultKit

// PalaceBridge direct-import tests.
//
// Uses the same fixture palace as MemPalaceChromaAdapterTests:
// `Tests/VaultKitTests/Fixtures/mempalace/` (palace/chroma.sqlite3 + tunnels.json +
// knowledge_graph.sqlite3). Verifies that PalaceBridge lands drawers and
// tunnels from the fixture (count lower-bounds checked, not exact), respects
// its import guards (idempotence, tombstone, tunnel dedup), and files a diary
// receipt entry. This file holds the setup helpers; the tests are in
// PalaceBridgeTests+ImportGuards.swift (import, guards, receipt),
// +KGFacts.swift (KG fact anchor rejection and dedup), +Exportability.swift
// and +Limits.swift.
@Suite("PalaceBridge direct import")
struct PalaceBridgeTests {

    func openEstate() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "palacebridge-tests")
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_767_225_600))
        let handle = try await kit.open(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_767_225_600))
        return (kit, handle)
    }

    /// Build a minimal synthetic palace containing a single chroma document with
    /// the given exportability label. The document body is intentionally stable
    /// across calls; only the label changes, isolating the exportability-change
    /// detection path under test.
    func makePalaceDir(exportabilityLabel: String) throws -> URL {
        let palace = FileManager.default.temporaryDirectory
            .appendingPathComponent("vaultkit-exportability-\(UUID().uuidString)")
        let palaceSubdir = palace.appendingPathComponent("palace")
        try FileManager.default.createDirectory(
            at: palaceSubdir, withIntermediateDirectories: true)
        let chromaPath = palaceSubdir.appendingPathComponent("chroma.sqlite3").path

        var db: OpaquePointer?
        guard try SQLiteOpen.sqliteOpenV2(
            chromaPath, &db, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil) == SQLITE_OK else {
            // A non-OK SQLite open can return a handle. Neither the close defer
            // below nor the caller's removal defer is registered yet, so close the
            // handle and remove the palace here.
            sqlite3_close(db)
            try? FileManager.default.removeItem(at: palace)
            throw NSError(domain: "PalaceBridgeTests", code: 1,
                          userInfo: [NSLocalizedDescriptionKey: "Cannot open temp chroma db"])
        }
        defer { sqlite3_close(db) }

        // Schema mirrors the real MemPalace chroma.sqlite3 structure.
        let schema = """
            CREATE TABLE collections (
                id TEXT PRIMARY KEY, name TEXT NOT NULL, dimension INTEGER,
                database_id TEXT NOT NULL, config_json_str TEXT, schema_str TEXT
            );
            CREATE TABLE segments (
                id TEXT PRIMARY KEY, type TEXT NOT NULL,
                scope TEXT NOT NULL, collection TEXT NOT NULL
            );
            CREATE TABLE embeddings (
                id INTEGER PRIMARY KEY, segment_id TEXT NOT NULL,
                embedding_id TEXT NOT NULL, seq_id BLOB NOT NULL,
                created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
                UNIQUE (segment_id, embedding_id)
            );
            CREATE TABLE embedding_metadata (
                id INTEGER REFERENCES embeddings(id), key TEXT NOT NULL,
                string_value TEXT, int_value INTEGER, float_value REAL,
                bool_value INTEGER, PRIMARY KEY (id, key)
            );
            INSERT INTO collections (id, name, database_id)
            VALUES ('col-1', 'mempalace_drawers', 'db-1');
            INSERT INTO segments (id, type, scope, collection)
            VALUES ('seg-1', 'urn:chroma:segment/sqlite-metadata', 'METADATA', 'col-1');
            INSERT INTO embeddings (id, segment_id, embedding_id, seq_id)
            VALUES (1, 'seg-1', 'exportability-regression-doc-001', x'00');
            INSERT INTO embedding_metadata (id, key, string_value)
            VALUES (1, 'chroma:document',
                    'Stable content that never changes between imports.');
            """
        sqlite3_exec(db, schema, nil, nil, nil)

        // Insert the exportability label as a separate statement so it can vary
        // per call without affecting the schema setup above.
        let labelSQL = """
            INSERT INTO embedding_metadata (id, key, string_value)
            VALUES (1, 'exportability', '\(exportabilityLabel)');
            """
        sqlite3_exec(db, labelSQL, nil, nil, nil)

        return palace
    }

    /// Recall all currently-believed drawers (cluster A), sensitivity ceiling
    /// extended to Secret so all tiers are visible, recalled at `now` (pass
    /// an instant at or after the test's writes).
    func currentDrawersAll(
        kit: GeniusLocusKit, handle: EstateHandle, now: Date
    ) async throws -> [LocusKit.Drawer] {
        try await kit.recall(
            handle,
            RecallFrame(
                filterChain: [
                    .currentlyBelieve,
                    .any([.userConfirmed, .unconfirmed, .automatedConfirmedOnly]),
                    .any([.trustworthy, .requiresConfirmation]),
                    .sensitivityAtMost(.secret),
                ],
                hydrationLevel: .full,
                limit: 10_000_000
            ),
            now: now
        )
    }
}
