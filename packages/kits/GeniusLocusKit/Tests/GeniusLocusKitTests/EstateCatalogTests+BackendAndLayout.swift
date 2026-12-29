import Foundation
#if GLK_MIGRATION_FLAT_LAYOUT_TO_CATALOG
import GeniusLocusKitSchemaMigrations
#endif
import MootProductIdentity
import Testing
@testable import GeniusLocusKit
@_spi(Testing) import GeniusLocusKit

extension EstateCatalogTests {
    @Test func backendRoundTripsAndDefaultsToSQLite() throws {
        try withConfiguration { data in
            var catalog = try EstateCatalog.create()
            #expect(catalog.active.backend == .sqlite)
            let connection = "postgresql://moot@db.example/estates"
            try catalog.register(name: "pg", directory: data.appendingPathComponent("databases/pg"),
                                 backend: .postgresql(connectionString: connection))
            // The file spells the backend only when it is not SQLite; the default record has no field.
            let entries = try fileEntries(data)
            #expect(entries[0].backend == nil)
            #expect(entries[1].backend == .postgresql(connectionString: connection))
            let text = try String(contentsOf: EstateCatalog.catalogURL, encoding: .utf8)
            #expect(text.contains(#""kind" : "postgresql""#))
            #expect(text.contains(#""connectionString" : "postgresql:\/\/moot@db.example\/estates""#))   // JSONEncoder escapes "/"
            // Reload, rename and relocate keep the backend.
            var loaded = try EstateCatalog.load()
            #expect(loaded.record(named: "pg")?.backend == .postgresql(connectionString: connection))
            try loaded.rename("pg", to: "warehouse")
            try loaded.relocate(name: "warehouse", to: data.appendingPathComponent("elsewhere/warehouse"))
            #expect(try EstateCatalog.load().record(named: "warehouse")?.backend == .postgresql(connectionString: connection))
            // A transient attach is always SQLite.
            let dir = try scratch()
            defer { try? FileManager.default.removeItem(at: dir) }
            #expect(try EstateCatalog.open(selecting: dir.path).active.backend == .sqlite)
        }
    }

    @Test func loadRefusesAMalformedBackendEntry() throws {
        try withConfiguration { data in
            let url = EstateCatalog.catalogURL
            for entry in [
                #"{"name": "default", "path": "/x", "backend": {"kind": "postgresql"}}"#,
                #"{"name": "default", "path": "/x", "backend": {"kind": "postgresql", "connectionString": ""}}"#,
                #"{"name": "default", "path": "/x", "backend": {"kind": "sqlite", "connectionString": "postgresql://h/d"}}"#,
                #"{"name": "default", "path": "/x", "backend": {"kind": "oracle"}}"#,
            ] {
                try #"{"version": 1, "defaultLocation": "/d", "estates": [\#(entry)]}"#.write(to: url, atomically: true, encoding: .utf8)
                var thrown: EstateCatalogError?
                do { _ = try EstateCatalog.load() } catch let e as EstateCatalogError { thrown = e }
                guard case .unreadableCatalog? = thrown else { Issue.record("\(entry): \(String(describing: thrown))"); return }
            }
            // The explicit SQLite spelling is accepted.
            try #"{"version": 1, "defaultLocation": "/d", "estates": [{"name": "default", "path": "/x", "backend": {"kind": "sqlite"}}]}"#.write(to: url, atomically: true, encoding: .utf8)
            #expect(try EstateCatalog.load().active.backend == .sqlite)
        }
    }

    @Test func theRegistryOperationsNeverTouchEstateFiles() throws {
        try withConfiguration { data in
            var catalog = try EstateCatalog.create()
            try catalog.register(name: "r", directory: data.appendingPathComponent("databases/r"))
            try catalog.relocate(name: "r", to: data.appendingPathComponent("elsewhere/r"))
            try catalog.activate(name: "r")
            try catalog.remove(name: "default")
            // Only estatecatalog.json exists under the configuration directory: no databases/, no elsewhere/.
            let contents = try FileManager.default.contentsOfDirectory(atPath: data.path)
            #expect(contents == [EstateCatalog.fileName])
        }
    }

    @Test func renameRewritesAPostgreSQLManifestName() throws {
        try withConfiguration { data in
            var catalog = try catalogRegistering(
                "pg", in: data, backend: .postgresql(connectionString: "postgresql://moot@db.example/estates"))
            let record = try #require(catalog.record(named: "pg"))
            try EstateCatalog.writeManifest(sampleManifest("pg"), to: record)

            try catalog.rename("pg", to: "warehouse")

            #expect(try EstateCatalog.load().records.map(\.name) == ["default", "warehouse"])
            let warehouse = try #require(catalog.record(named: "warehouse"))
            #expect(try EstateCatalog.readManifest(of: warehouse) == sampleManifest("warehouse"))
        }
    }

    #if GLK_MIGRATION_FLAT_LAYOUT_TO_CATALOG
    @Test func openRefusesFlatLayoutAlongsideCatalogDatabaseWithoutWriting() throws {
        try withConfiguration { data in
            let record = try EstateCatalog.create().active
            try FileManager.default.createDirectory(at: record.directory, withIntermediateDirectories: true)
            try Data("catalog".utf8).write(to: record.databaseURL)
            let flat = data.appendingPathComponent(EstateCatalogNames.database, isDirectory: false)
            try Data("flat".utf8).write(to: flat)
            try Data("v".utf8).write(to: data.appendingPathComponent(EstateCatalogNames.vectors, isDirectory: false))

            #expect(throws: EstateCatalogError.migrationRequired(flat: flat)) {
                try EstateCatalog.open()
            }
            #expect(try Data(contentsOf: flat) == Data("flat".utf8))
            #expect(try Data(contentsOf: record.databaseURL) == Data("catalog".utf8))
            #expect(FileManager.default.fileExists(atPath: data.appendingPathComponent(EstateCatalogNames.vectors).path))
            #expect(!FileManager.default.fileExists(atPath: record.vectorsURL.path))
            #expect(FlatLayoutMigration.pending(configurationDirectory: data), "still the operator's to resolve")
        }
    }

    /// The frozen opens leave a pre-catalog flat estate where it is: no
    /// adoption, no catalog file, no `databases/`, every flat file with its
    /// bytes, and nothing thrown for the flat layout.
    @Test func openFrozenOnAFlatLayoutMovesNothingAndWritesNothing() throws {
        try withConfiguration { data in
            let names = [EstateCatalogNames.database, EstateCatalogNames.databaseWAL, EstateCatalogNames.vectors]
            for name in names {
                try Data(name.utf8).write(to: data.appendingPathComponent(name, isDirectory: false))
            }
            let before = try listing(data)

            let frozen = try EstateCatalog.openFrozen()
            #expect(frozen.active.name == EstateCatalog.defaultName)
            #expect(try EstateCatalog.openFrozen(selecting: EstateCatalog.defaultName).active == frozen.active)

            #expect(try listing(data) == before, "the frozen opens wrote into the configuration directory")
            for name in names {
                #expect(try Data(contentsOf: data.appendingPathComponent(name, isDirectory: false)) == Data(name.utf8))
            }
            #expect(!FileManager.default.fileExists(atPath: frozen.active.directory.path))
            #expect(FlatLayoutMigration.pending(configurationDirectory: data))
        }
    }
    #endif
}
