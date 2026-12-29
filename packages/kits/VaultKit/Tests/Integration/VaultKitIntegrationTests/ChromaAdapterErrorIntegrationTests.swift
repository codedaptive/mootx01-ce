import Foundation
import PersistenceKitSQLite
import SQLite3
import Testing
import VaultKit

@Suite("MemPalace adapter and SQLite refusal paths")
struct ChromaAdapterErrorIntegrationTests {
    // Twin of Rust's ordinary_failure_on_a_non_sqlite_chroma_file_stays_an_adapter_error.
    // Exercise the real read-only SQLite path, without an initialisation override.
    // The ordinary foreign-file failure is an adapter error, not an initialisation refusal.
    @Test("a plain-text chroma file stays a typed adapterError")
    func ordinaryFailureOnANonSQLiteChromaFileStaysAnAdapterError() throws {
        let files = FileManager.default
        let root = files.temporaryDirectory
            .appendingPathComponent("vaultkit-chroma-error-\(UUID().uuidString)", isDirectory: true)
        try files.createDirectory(at: root, withIntermediateDirectories: false)
        defer {
            do {
                try files.removeItem(at: root)
            } catch {
                Issue.record("Could not remove the disposable palace: \(error)")
            }
        }

        let palace = root.appendingPathComponent("palace", isDirectory: true)
        try files.createDirectory(at: palace, withIntermediateDirectories: false)
        try Data(String(repeating: "plain text, not an SQLite database. ", count: 8).utf8)
            .write(to: palace.appendingPathComponent("chroma.sqlite3"))

        do {
            _ = try MemPalaceChromaAdapter().toIR(vaultURL: root)
            Issue.record("A non-SQLite chroma file must be refused with VaultKitError.adapterError")
        } catch let error as VaultKitError {
            guard case .adapterError(let message) = error else {
                Issue.record("Expected VaultKitError.adapterError, got \(error)")
                return
            }
            #expect(
                message.hasPrefix("prepare segment lookup:")
                    || message.hasPrefix("read segment lookup:"),
                "The ordinary foreign-file failure keeps its segment-lookup prefix: \(message)")
        } catch {
            Issue.record("Expected VaultKitError.adapterError, not \(String(reflecting: type(of: error)))")
        }
    }

    // Twin of Rust's knowledge_graph_prepare_failures_name_the_scan.
    // Real SQLite files reach each private KG scan through the public adapter.
    @Test("knowledge-graph SQLite prepare failures name the scan")
    func knowledgeGraphPrepareFailuresNameTheScan() throws {
        let cases: [(name: String, schema: String?, prefix: String?)] = [
            ("no-kg", nil, nil),
            ("no-entities", "", "prepare entities scan: "),
            ("no-triples", """
                CREATE TABLE entities (
                    id TEXT PRIMARY KEY, name TEXT, type TEXT, properties TEXT, created_at TEXT
                );
                """, "prepare triples scan: "),
        ]
        let files = FileManager.default
        for fixture in cases {
            let root = files.temporaryDirectory
                .appendingPathComponent("vaultkit-kg-prepare-\(fixture.name)-\(UUID().uuidString)",
                    isDirectory: true)
            try files.createDirectory(at: root, withIntermediateDirectories: false)
            defer {
                do {
                    try files.removeItem(at: root)
                } catch {
                    Issue.record("Could not remove the disposable \(fixture.name) palace: \(error)")
                }
            }
            let palace = root.appendingPathComponent("palace", isDirectory: true)
            try files.createDirectory(at: palace, withIntermediateDirectories: false)
            try Self.writeSQLite(at: palace.appendingPathComponent("chroma.sqlite3"), schema: """
                CREATE TABLE collections (id TEXT PRIMARY KEY, name TEXT);
                CREATE TABLE segments (id TEXT PRIMARY KEY, collection TEXT, scope TEXT);
                """)
            if let schema = fixture.schema {
                let kg = root.appendingPathComponent("knowledge_graph.sqlite3")
                if schema.isEmpty {
                    try Data().write(to: kg)
                } else {
                    try Self.writeSQLite(at: kg, schema: schema)
                }
            }

            do {
                let notes = try MemPalaceChromaAdapter().toIR(vaultURL: root)
                if let prefix = fixture.prefix {
                    Issue.record("\(fixture.name) must fail with adapterError prefix \(prefix)")
                } else {
                    #expect(notes.isEmpty, "No KG file and empty Chroma collections give no notes")
                }
            } catch let error as VaultKitError {
                guard let prefix = fixture.prefix, case .adapterError(let message) = error else {
                    Issue.record("Unexpected refusal for \(fixture.name): \(error)")
                    continue
                }
                #expect(message.hasPrefix(prefix), "\(fixture.name): \(message)")
            } catch {
                Issue.record("Expected VaultKitError.adapterError for \(fixture.name), not \(error)")
            }
        }
    }

    private static func writeSQLite(at url: URL, schema: String) throws {
        var db: OpaquePointer?
        let result = try SQLiteOpen.sqliteOpenV2(
            url.path, &db, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
        defer {
            if let db {
                #expect(sqlite3_close(db) == SQLITE_OK, "Close the disposable SQLite fixture")
            }
        }
        try #require(result == SQLITE_OK, "Create the disposable SQLite fixture")
        let handle = try #require(db)
        try #require(sqlite3_exec(handle, schema, nil, nil, nil) == SQLITE_OK,
            "Create the fixture tables")
    }
}
