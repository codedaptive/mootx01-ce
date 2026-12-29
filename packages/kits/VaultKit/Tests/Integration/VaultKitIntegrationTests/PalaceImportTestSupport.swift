import Foundation
import SQLite3
import PersistenceKitSQLite

enum PalaceImportTestSupport {

    /// The shared fixture palace root, resolved from this source file's path
    /// (Tests/Integration/VaultKitIntegrationTests up to Tests/).
    static var fixturePalaceURL: URL {
        URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .appendingPathComponent("VaultKitTests/Fixtures/mempalace")
    }

    /// Instant of an import in the refusal suites. Fixed, so the import is deterministic and its
    /// receipt files at a known time.
    static let fixedNow = Date(timeIntervalSince1970: 1_765_000_000)

    /// One chroma drawer row. `embeddingID` is the stable source key, so the same ID in two
    /// palaces maps to one lineage.
    struct ChromaRow: Sendable {
        let embeddingID: String
        let content: String
    }

    /// The MemPalace `chroma.sqlite3` schema, with one `mempalace_drawers` collection and its
    /// metadata segment `seg-1`. A fixture inserts its rows into that segment.
    static let chromaSchemaSQL = """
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
        """

    static func collisionPalace(triples: String = "", tunnels: Bool = false) throws -> URL {
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent("signature-collision-\(UUID().uuidString)")
        try FileManager.default.copyItem(at: fixturePalaceURL, to: root)
        do {
            var db: OpaquePointer?
            guard try SQLiteOpen.sqliteOpenV2(
                root.appendingPathComponent("knowledge_graph.sqlite3").path, &db,
                SQLITE_OPEN_READWRITE, nil) == SQLITE_OK else {
                sqlite3_close(db)
                throw NSError(domain: "PalaceImportTestSupport", code: 2)
            }
            defer { sqlite3_close(db) }
            try runFixtureSQL(db, "DELETE FROM triples; " + triples)
            if tunnels {
                let records: [[String: Any]] = [
                    ["id": "collision-a", "source": ["wing": "mootx01", "room": "decisions"],
                     "target": ["wing": "fulcrum", "room": "R"], "label": "x\u{1F}y"],
                    ["id": "collision-b", "source": ["wing": "mootx01", "room": "decisions"],
                     "target": ["wing": "fulcrum", "room": "R\u{1F}x"], "label": "y"],
                ]
                try JSONSerialization.data(withJSONObject: records).write(
                    to: root.appendingPathComponent("tunnels.json"))
            }
            return root
        } catch {
            try? FileManager.default.removeItem(at: root)
            throw error
        }
    }

    /// A palace with an empty chroma store, one keyed entity and triple, and extra KG rows.
    static func keylessKGPalace(extraRows: String) throws -> URL {
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent("keyless-kg-\(UUID().uuidString)")
        do {
            let palace = root.appendingPathComponent("palace")
            try FileManager.default.createDirectory(at: palace, withIntermediateDirectories: true)
            for (url, sql) in [
                (palace.appendingPathComponent("chroma.sqlite3"), chromaSchemaSQL),
                (root.appendingPathComponent("knowledge_graph.sqlite3"), """
                    CREATE TABLE entities (id TEXT PRIMARY KEY, name TEXT, type TEXT,
                                           properties TEXT, created_at TEXT);
                    CREATE TABLE triples (
                        id TEXT PRIMARY KEY, subject TEXT NOT NULL DEFAULT '',
                        predicate TEXT NOT NULL DEFAULT '', object TEXT NOT NULL DEFAULT '',
                        valid_from TEXT, valid_to TEXT, confidence REAL,
                        source_drawer_id TEXT NOT NULL DEFAULT '', source_closet TEXT,
                        source_file TEXT, adapter_name TEXT, extracted_at TEXT
                    );
                    INSERT INTO entities (id, name) VALUES ('entity-normal', 'Alpha');
                    INSERT INTO triples (id, subject, predicate, object)
                        VALUES ('triple-normal', 'Alpha', 'knows', 'Beta');
                    """ + extraRows),
            ] {
                var db: OpaquePointer?
                guard try SQLiteOpen.sqliteOpenV2(
                    url.path, &db, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil) == SQLITE_OK else {
                    sqlite3_close(db)
                    throw NSError(domain: "PalaceImportTestSupport", code: 2)
                }
                defer { sqlite3_close(db) }
                try runFixtureSQL(db, sql)
            }
            return root
        } catch {
            try? FileManager.default.removeItem(at: root)
            throw error
        }
    }

    /// Runs a SQL batch and throws on any SQLite error. A broken fixture therefore fails here, and
    /// cannot pass as a palace the import silently ignores.
    static func runFixtureSQL(_ db: OpaquePointer?, _ sql: String) throws {
        guard sqlite3_exec(db, sql, nil, nil, nil) == SQLITE_OK else {
            throw NSError(domain: "PalaceImportTestSupport", code: 1,
                          userInfo: [NSLocalizedDescriptionKey: "fixture SQL failed"])
        }
    }
}
