import CorpusKit
import CorpusKitSchemaMigrations
import CorpusKitTestSupport
import PersistenceKit
import SQLite3
import Testing
@testable import PersistenceKitSQLite

extension UpgradeCorpusSchemaTests {
#if CORPUSKIT_STANDALONE_PASSAGES
    @Test(arguments: [
        (CorpusIndexUnitPolicy.tokenWindows(windowTokens: 64, overlapTokens: 8), true),
        (.wholeContent, false),
    ])
    func standaloneUpgradeRespectsTheBoundPassagePolicy(
        _ policy: CorpusIndexUnitPolicy, _ passages: Bool
    ) async throws {
        let storage = try makeScratchStorage()
        let declaration = CorpusSchemaLegacyProfiles.standalone(passageIndexing: false)
        try await storage.migrate(to: SchemaDeclaration(
            kitID: "CorpusKitStandalone", version: 20, tables: declaration.tables,
            indices: declaration.indices.filter { $0.name != "idx_corpus_index_state_shared_rows_retained" }))
        try await CorpusIndexConfigurationStore(storage: storage).bind(policy)
        #expect(try await storage.currentSchemaVersion(for: "CorpusKitStandalone") == 20)
        #expect(try await !storage.tableExists("corpus_passages"))
        let configuration = storage.configuration
        await storage.close()

        let reopened = try SQLiteStorage(configuration: configuration)
        try await upgrade(reopened)
        #expect(try await reopened.currentSchemaVersion(for: "CorpusKitStandalone") == 21)
        #expect(try await reopened.tableExists("corpus_passages") == passages)
        try await reopened.openExisting(schema: CorpusSchemaProfile.standaloneDeclaration())
        await reopened.close()
    }
#endif

#if CORPUSKIT_STANDALONE_PASSAGES
    @Test(arguments: [(19, 21, false), (19, 21, true)])
#else
    @Test(arguments: [(18, 20, false)])
#endif
    func standaloneStampUpgrade(_ start: Int, _ expected: Int, _ dropIndexConfiguration: Bool) async throws {
        let initial = try makeScratchStorage()
        try await SchemaOpener.standaloneEngine.open(initial)
        let configuration = initial.configuration
        guard case let .sqlite(url, _) = configuration.backend else {
            throw SchemaProbeError(message: "Expected SQLite storage")
        }
        await initial.close()

        #expect(try bundleSQL(initial, """
            UPDATE _storagekit_migrations SET version = \(start)
            WHERE kit_id = 'CorpusKitStandalone' RETURNING kit_id
            """, flags: SQLITE_OPEN_READWRITE) == [["CorpusKitStandalone"]])
        if dropIndexConfiguration {
            #expect(try bundleSQL(initial, "DROP TABLE corpus_index_configuration", flags: SQLITE_OPEN_READWRITE).isEmpty)
        }
        let tablesBefore = Set(try bundleSQL(initial,
            "SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name").compactMap(\.first))
        try #require(tablesBefore.contains("corpus_sync_engine_state"))
#if CORPUSKIT_STANDALONE_PASSAGES
        try #require(tablesBefore.contains("corpus_index_configuration") != dropIndexConfiguration)
#endif
        let storage = try SQLiteStorage(configuration: configuration)
        try #require(try await storage.currentSchemaVersion(for: "CorpusKitStandalone") == start)
        try await upgrade(storage)
        #expect(try await storage.currentSchemaVersion(for: "CorpusKitStandalone") == expected)
        let tablesAfter = Set(try bundleSQL(storage,
            "SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name").compactMap(\.first))
        #expect(tablesAfter == (dropIndexConfiguration
            ? tablesBefore.union(["corpus_index_configuration"]) : tablesBefore))
        await storage.close()

        let probe = try OpenWritesNothingTests.DataVersionProbe(url)
        let beforeOpen = try probe.version()
        let recorder = MigrateRecordingStorage(inner: try SQLiteStorage(configuration: configuration))
        try await SchemaOpener.standaloneEngine.open(recorder)
        #expect(recorder.migratedKitIDs.isEmpty)
        if !dropIndexConfiguration {
            #expect(try probe.version() == beforeOpen)
        }
        await recorder.close()
    }
}
