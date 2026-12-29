import CorpusKitSchemaMigrations
import CorpusKitTestSupport
import PersistenceKit
import SQLite3
import Testing
@testable import CorpusKit

extension UpgradeCorpusSchemaTests {
    @Test(arguments: ["all", "none", "some"])
    func preSplitStampChecksComponentTables(_ layout: String) async throws {
        let storage = try makeScratchStorage()
        try await storage.migrate(to: CorpusSchemaLegacyProfiles.attached)
        if layout == "none" {
            #expect(try bundleSQL(storage, "DROP TABLE corpus_provider_coverage", flags: SQLITE_OPEN_READWRITE).isEmpty)
        } else if layout == "some" {
            #expect(try bundleSQL(storage, "DROP TABLE corpus_bitmap_generation", flags: SQLITE_OPEN_READWRITE).isEmpty)
        }
        let ledger = try bundleSQL(storage, "SELECT * FROM _storagekit_migrations ORDER BY kit_id")
        if layout == "some" {
            await #expect(throws: CorpusKitError.migrationRequired(stored: 0, required: 5)) {
                try await upgrade(storage)
            }
            #expect(try bundleSQL(storage, "SELECT * FROM _storagekit_migrations ORDER BY kit_id") == ledger)
            #expect(try await storage.tableExists("corpus_index_state"))
            #expect(try await !storage.tableExists("corpus_bitmap_generation"))
        } else {
            try await upgrade(storage)
            #expect(try await storage.currentSchemaVersion(for: "CorpusKitProviderCoverage") == 1)
            #expect(try await storage.tableExists("corpus_provider_coverage"))
            #expect(try await storage.currentSchemaVersion(for: "CorpusKitIndexState") == 5)
            #expect(try await storage.tableExists("corpus_index_state"))
            #expect(try await storage.tableExists("corpus_bitmap_generation"))
        }
        await storage.close()
    }

    @Test(arguments: [(false, false), (false, true), (true, false), (true, true)])
    func preSplitProfilesUpgradeComponents(_ standalone: Bool, _ older: Bool) async throws {
        let storage = try makeScratchStorage()
        let fresh = try makeScratchStorage()
        let legacy = standalone
            ? CorpusSchemaLegacyProfiles.standalone(passageIndexing: false)
            : CorpusSchemaLegacyProfiles.attached
#if CORPUSKIT_STANDALONE_PASSAGES
        let profileVersion = standalone ? 21 : 17
#else
        let profileVersion = standalone ? 20 : 17
#endif
        let start = older ? profileVersion - 1 : profileVersion
        try await storage.migrate(to: SchemaDeclaration(
            kitID: legacy.kitID, version: start,
            tables: legacy.tables.filter { !older || $0.name != "corpus_provider_basis_meta" },
            indices: legacy.indices))
        if standalone {
            try await migrateStandaloneProfile(fresh)
        } else {
            try await migrateAttachedProfile(fresh)
        }
        let components = standalone ? CorpusSchemaProfile.standaloneComponentDeclarations
            : CorpusSchemaProfile.attachedComponentDeclarations
        let names = Set((legacy.tables + components.flatMap(\.tables)).map(\.name))
        let tableNames = names.sorted().map { "'\($0)'" }.joined(separator: ",")
        let schemaSQL = "SELECT type, name, tbl_name FROM sqlite_master "
            + "WHERE type IN ('table', 'index') AND tbl_name IN (\(tableNames)) ORDER BY type, name"
        let freshSchema = try bundleSQL(fresh, schemaSQL)
        for component in components {
            #expect(try await storage.currentSchemaVersion(for: component.kitID) == 0)
        }
        try await upgrade(storage)
        let expected: [(String, Int)] = components.map { ($0.kitID, $0.version) }
            + [(legacy.kitID, components.reduce(0) { $0 + $1.version })]
        for (kitID, version) in expected {
            #expect(try await storage.currentSchemaVersion(for: kitID) == version, "\(kitID)")
        }
        #expect(try bundleSQL(storage, schemaSQL) == freshSchema)
        let before = try await OpenSnapshot.snapshot(storage)
        let catalogue = try bundleSQL(storage,
            "SELECT type, name, tbl_name, coalesce(sql, '') FROM sqlite_master ORDER BY type, name")
        try await upgrade(storage)
        #expect(try await OpenSnapshot.snapshot(storage) == before)
        for (kitID, version) in expected {
            #expect(try await storage.currentSchemaVersion(for: kitID) == version, "\(kitID)")
        }
        #expect(try bundleSQL(storage,
            "SELECT type, name, tbl_name, coalesce(sql, '') FROM sqlite_master ORDER BY type, name") == catalogue)
        _ = try await Corpus(storage: storage, models: [.deterministic])
        let index = try await InvertedIndexStore.openForStorage(storage: storage)
        try await index.open()
        try await (standalone ? SchemaOpener.standaloneEngine : .attachedEngine).open(storage)
        await storage.close()
        await fresh.close()
    }
}
