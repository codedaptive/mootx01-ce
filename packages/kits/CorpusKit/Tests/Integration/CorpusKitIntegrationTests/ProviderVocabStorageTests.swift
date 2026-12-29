// ProviderVocabStorageTests.swift
//
// Term-keyed provider vocabulary storage.
//
// Every test here starts from a POPULATED OLDER LAYOUT, never a fresh
// database. A fresh estate gets the current schema by construction, so no
// upgrade path runs, and a migration that cannot work on a fielded estate would
// still pass a full green suite.

import Testing
import Foundation
import CorpusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitSQLite
import SynapseKit
import CorpusKitTestSupport

@Suite("ProviderVocabStorage", .serialized, .scratchDirectory)
struct ProviderVocabStorageTests {

    let modelID = "random-indexing-v1"
    let modelVersion = "1.1.0"
    let now = Date(timeIntervalSince1970: 1_750_000_000)

    /// Two provider keys do not see each other's vocabulary.
    @Test("vocabulary is scoped per provider key")
    func vocabIsScopedPerProvider() async throws {
        let storage = try scratch()
        try await storage.migrate(to: legacySchemaV2)
        try await migrateSchema(of: storage, to: CorpusProviderCountsStore.schemaDeclaration, admission: mintSchemaUpgradeAdmission())
        let store = CorpusProviderCountsStore(storage: storage)

        try await store.replaceVocab(
            modelID: "ppmi-v1", modelVersion: modelVersion,
            terms: [(term: "shared-term", vector: vector(seed: 9))],
            into: storage.rowStore)
        try await store.replaceVocab(
            modelID: modelID, modelVersion: modelVersion,
            terms: [(term: "shared-term", vector: vector(seed: 1))],
            into: storage.rowStore)

        let ri = try await store.loadVocab(modelID: modelID, modelVersion: modelVersion)
        let ppmi = try await store.loadVocab(modelID: "ppmi-v1", modelVersion: modelVersion)
        #expect(ri.count == 1 && ppmi.count == 1)
        #expect(ri[0].vector != ppmi[0].vector,
                "the same term under two providers must hold two distinct vectors")
        await storage.close()
    }

    /// A wholesale clear must not leave a previous generation's terms behind.
    @Test("deleteAll clears the term table too")
    func deleteAllClearsVocab() async throws {
        let storage = try scratch()
        try await storage.migrate(to: legacySchemaV2)
        try await migrateSchema(of: storage, to: CorpusProviderCountsStore.schemaDeclaration, admission: mintSchemaUpgradeAdmission())
        let store = CorpusProviderCountsStore(storage: storage)

        try await store.replaceVocab(
            modelID: modelID, modelVersion: modelVersion,
            terms: [(term: "doomed", vector: vector(seed: 4))],
            into: storage.rowStore)
        try await store.deleteAll()

        let loaded = try await store.loadVocab(modelID: modelID, modelVersion: modelVersion)
        #expect(loaded.isEmpty,
                "stale terms would outlive the counts row they belong to")
        await storage.close()
    }

}

// MARK: - Provider decomposition round-trip

import CorpusKitProviders
