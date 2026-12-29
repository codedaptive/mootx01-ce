// CorpusContentBoundaryTests: schema profile tests. The suite and its traits are declared in CorpusContentBoundaryTests.swift.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
@testable import CorpusKit
import CorpusKitTestSupport

extension CorpusContentBoundaryTests {
    // MARK: Schema profiles
#if CORPUSKIT_STANDALONE_PASSAGES
    @Test(arguments: [(CorpusSchemaProfile.attachedDeclaration, 17),
                      (CorpusSchemaProfile.standaloneDeclaration(), 21)])
#else
    @Test(arguments: [(CorpusSchemaProfile.attachedDeclaration, 17),
                      (CorpusSchemaProfile.standaloneDeclaration(), 20)])
#endif
    func profilesAreVersionOnly(_ profile: SchemaDeclaration, _ version: Int) {
        #expect(profile.version == version)
        #expect(profile.tables.isEmpty)
        #expect(profile.indices.isEmpty)
        #expect(profile.migrations.isEmpty)
    }

    @Test func attachedProfileContainsNoCanonicalContentTable() {
        let names = Set(CorpusSchemaProfile.attachedComponentDeclarations.flatMap(\.tables).map(\.name))
        #expect(names.isDisjoint(with: CorpusSchemaProfile.attachedExcludedTables))
        // corpus_bitmap_generation is the global basis-generation singleton
        // added in CorpusIndexStateStore v2 (bitmap adoption).
        // corpus_provider_vocab is the term-keyed provider vocabulary added in
        // CorpusKitCounts v3 (MXE-RT), replacing a single blob whose size
        // scaled with vocabulary. Its `term TEXT` column is derived vocabulary,
        // not canonical content: iix_termfreqs already sits in this profile
        // keyed by (term TEXT, item_id) and maps each term to the document
        // containing it, which is strictly more revealing. The guard this
        // profile actually enforces is the "no column named text" check below —
        // no place a verbatim copy of canonical content could land — and a
        // per-term vector column does not offer one.
        // corpus_provider_term_dictionary / corpus_provider_term_payload are
        // the v4 integer-keyed pair (CORPUS-COUNTS-01). Same derived-vocabulary
        // reasoning as corpus_provider_vocab: `term TEXT` in the dictionary is
        // tokens, not canonical content, and the payload table carries only
        // integer keys and vector bytes.
        #expect(names == ["corpus_index_state", "corpus_bitmap_generation",
                          "corpus_provider_coverage",
                          "corpus_provider_configuration",
                          "iix_termfreqs", "iix_doclens",
                          "corpus_provider_basis", "corpus_provider_basis_meta", "corpus_provider_counts",
                          "corpus_provider_count_references",
                          "corpus_provider_vocab",
                          "corpus_provider_term_dictionary",
                          "corpus_provider_term_payload"])
        // No column named "text" anywhere in the attached profile — there
        // is no place a verbatim copy could land.
        for table in CorpusSchemaProfile.attachedComponentDeclarations.flatMap(\.tables) {
            #expect(!table.columns.contains { $0.name == "text" },
                    "attached table \(table.name) must not carry a text column")
        }
    }

    @Test func standaloneProfileGatesPassagesOnConfiguration() {
        let without = Set(CorpusSchemaProfile.standaloneComponentDeclarations.flatMap(\.tables).map(\.name))
        #expect(without.contains("corpus_sync_engine_state"))
        #expect(without.contains("corpus_documents"))
        #expect(without.contains("corpus_index_state"))
        #expect(!without.contains("corpus_passages"))
        // The standalone profile never carries the legacy copy lane.
        #expect(!without.contains("chunks"))
        #expect(!without.contains("corpus_metadata"))

#if CORPUSKIT_STANDALONE_PASSAGES
        #expect(without.contains("corpus_index_configuration"))
        let passages = CorpusPassagesStore.schemaDeclaration
        #expect(passages.tables.map(\.name) == ["corpus_passages"])
        let table = passages.tables[0]
        #expect(!table.columns.contains { $0.name == "text" })
        #expect(table.columns.contains { $0.name == "policy_fingerprint" })
#else
        // The default dependency profile used by GLK/MOOTx01 has neither the
        // policy authority nor passage ranges compiled into its schema.
        #expect(!without.contains("corpus_index_configuration"))
#endif
    }

    @Test func attachedProfileOpensWithoutCanonicalContentTables() async throws {
        let storage = try makeScratchStorage()
        try await migrateAttachedProfile(storage)

        // The derived lanes exist…
        #expect(try await storage.rowStore.count(table: "corpus_index_state", where: nil) == 0)
        #expect(try await storage.rowStore.count(table: "iix_termfreqs", where: nil) == 0)
        #expect(try await storage.rowStore.count(table: "corpus_provider_basis", where: nil) == 0)

        // …and no canonical content table was created. Absence is read from the
        // catalog: a row read on an undeclared table throws whether or not the
        // table exists, so it cannot prove absence.
        #expect(try await storage.tableExists("corpus_documents") == false)
        #expect(try await storage.tableExists("chunks") == false)
    }

    // MARK: Index-state checkpoint lane
    @Test func indexStateAdvanceReadClearRoundTrip() async throws {
        let storage = try makeScratchStorage()
        try await storage.migrate(to: CorpusIndexStateStore.schemaDeclaration)
        let store = CorpusIndexStateStore(storage: storage)

        let state = CorpusIndexState(
            contentID: "drawer-1", revision: 3, digest: CorpusContentDigest.digest("x"),
            indexVersion: 1, appliedCursor: "42", updatedAt: Self.harnessNow)
        try await store.advance(state)
        // Idempotent re-advance.
        try await store.advance(state)
        #expect(try await store.state(for: "drawer-1") == state)

        try await store.advance(CorpusIndexState(
            contentID: "drawer-2", revision: 1, digest: CorpusContentDigest.digest("y"),
            indexVersion: 1, appliedCursor: nil, updatedAt: Self.harnessNow))
        #expect(try await store.allStates().map(\.contentID) == ["drawer-1", "drawer-2"])

        try await store.clear(contentID: "drawer-1")
        #expect(try await store.state(for: "drawer-1") == nil)
        try await store.clearAll()
        #expect(try await store.allStates().isEmpty)
    }

    @Test func indexStateSurvivesReopenOnSQLite() async throws {
        let url = TestScratch.directory
            .appendingPathComponent("corpuskit-ixstate-\(UUID().uuidString).sqlite3")
        defer { try? FileManager.default.removeItem(at: url) }

        let first = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
        try await first.migrate(to: CorpusIndexStateStore.schemaDeclaration)
        let state = CorpusIndexState(
            contentID: "drawer-1", revision: 2, digest: CorpusContentDigest.digest("z"),
            indexVersion: 1, appliedCursor: nil, updatedAt: Self.harnessNow)
        try await CorpusIndexStateStore(storage: first).advance(state)

        // Reopen: the SQLite backend hands TIMESTAMP back as .text ISO8601;
        // the decode must tolerate it (primitive-tolerance discipline).
        let second = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
        try await second.migrate(to: CorpusIndexStateStore.schemaDeclaration)
        let reread = try await CorpusIndexStateStore(storage: second).state(for: "drawer-1")
        #expect(reread == state)
    }
}
