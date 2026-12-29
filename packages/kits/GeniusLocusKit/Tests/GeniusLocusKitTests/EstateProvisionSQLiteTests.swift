// EstateProvisionSQLiteTests.swift
//
// T13 of EstateProvisionLifecycleTests.swift: provision on a fresh SQLite file
// (the durable-path regression guard).

import Testing
import Foundation
import LocusKit
import CorpusKit
import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

// MARK: - T13: provision(.glk) on SQLite file backend (regression guard)

/// SQLite-file provision tests.
///
/// `Corpus.init` calls `storage.migrate(to: BundleStore.schemaDeclaration)` and
/// then reads `chunks`, so `SQLiteStorage.migrate(to:)` must create the tables the
/// schema declares, not only run pending SQL migration steps; otherwise
/// `provision(kind: .glk)` fails with "no such table: chunks". InMemory-backed
/// provision tests cannot catch this because `InMemoryStorage.migrate(to:)` always
/// creates tables.
///
/// These tests exercise the durable path and act as a regression guard.
@Suite("EstateProvision — SQLite file backend (regression guard)", .scratchDirectory)
struct EstateProvisionSQLiteTests {

    /// Create a SQLite-backed storage at a unique temp path, with the token the
    /// classifier read from the path before the storage was built.
    /// The file is created fresh; the caller is responsible for cleanup.
    private func makeSQLiteStorage() throws -> (SQLiteStorage, URL, NewEstateDatabase) {
        let url = TestScratch.directory
            .appendingPathComponent("glk-sqlite-provision-\(UUID().uuidString).sqlite")
        let newDatabase = try newEstateDatabase(at: url)
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: url)
        ))
        return (storage, url, newDatabase)
    }

    /// provision(.glk) on a fresh SQLite file must succeed and the estate must be usable.
    ///
    /// Regression guard: if migrate(to:) does not create tables, this test throws
    ///   "no such table: chunks"
    /// during Corpus.init's allChunks() call.
    @Test
    func provisionGLKOnSQLiteSucceedsAndEstateIsUsable() async throws {
        let (storage, url, newDatabase) = try makeSQLiteStorage()
        defer { removeSQLiteFiles(at: url) }

        let kit = GeniusLocusKit()
        let params = EstateProvisionParams(
            estateName: "SQLiteGLKEstate",
            kind: .glk,
            zoomWindowLow: 0,
            zoomWindowHigh: 10,
            frameworkProfile: "KnowledgeWork",
            syncMode: .none,
            // Ephemeral: the Ed25519 identity key stays in process memory, so this
            // file-backed estate leaves zero Keychain residue when its file is
            // deleted (test-loop key-residue fix). Only the identity key store
            // changes; the SQLite file backend still exercises the regression path.
            lifetime: .ephemeral
        )
        let owner = OwnerCredentials(ownerIdentifier: "sqlite-provision-test")

        // Must not throw "no such table: chunks".
        let handle = try await kit.provision(
            newDatabase: newDatabase,
            storage: storage,
            owner: owner,
            params: params, now: fixedReferenceTime
        )

        // Estate is mounted and both sub-stores are wired.
        let mountState = await kit.mountState(for: handle)
        #expect(mountState == .mounted)

        let corpus = await kit.corpusKits[handle]
        let vs = await kit.vectorStores[handle]
        #expect(corpus != nil, "provision(.glk) on SQLite must wire a Corpus")
        #expect(vs != nil, "provision(.glk) on SQLite must wire a VectorStore")

        // Capture a drawer so the estate has real content, using the GLK verb surface.
        let frame = CaptureFrame(
            content: "SQLite durable provision round-trip test content.",
            channel: .typed,
            room: "sqlite-provision-tests",
            latticeAnchor: .udc("000"),
            addedBy: "sqlite-provision-test",
            embeddingModelID: "test-model-v1"
        )
        let drawer = try await kit.capture(handle, frame, now: EstateProvisionGLKTests.captureNow)
        #expect(!drawer.id.isEmpty, "captured drawer must have a non-empty id")

        // allDrawers on the underlying estate must include the captured row.
        let estate = try await kit.estate(for: handle)
        let drawers = try await estate.allDrawers()
        #expect(!drawers.isEmpty, "captured drawer must be retrievable after SQLite provision")

        // Lifecycle: quiesce then destroy must succeed cleanly.
        try await kit.quiesce(handle)
        let quiescedState = await kit.mountState(for: handle)
        #expect(quiescedState == .quiesced)

        try await kit.destroy(storage: storage, handle: handle)
        let afterDestroyCount = await kit.openEstateCount
        #expect(afterDestroyCount == 0, "destroy must remove SQLite-backed estate from registry")
    }

    /// provision(.corpusOnly) on a fresh SQLite file must also succeed.
    ///
    /// corpusOnly uses the same Corpus.init → migrate(to:) path as .glk; verifying
    /// this kind ensures the fix covers all corpus-bearing kinds.
    @Test
    func provisionCorpusOnlyOnSQLiteSucceeds() async throws {
        let (storage, url, newDatabase) = try makeSQLiteStorage()
        defer { removeSQLiteFiles(at: url) }

        let kit = GeniusLocusKit()
        let params = EstateProvisionParams(
            estateName: "SQLiteCorpusOnlyEstate",
            kind: .corpusOnly,
            zoomWindowLow: 0,
            zoomWindowHigh: 5,
            frameworkProfile: "CorpusTest",
            syncMode: .none,
            // Ephemeral identity key: no Keychain write for this file-backed
            // estate (test-loop key-residue fix). SQLite backend path unchanged.
            lifetime: .ephemeral
        )
        let owner = OwnerCredentials(ownerIdentifier: "sqlite-provision-test")

        // Must not throw.
        let handle = try await kit.provision(
            newDatabase: newDatabase,
            storage: storage,
            owner: owner,
            params: params, now: fixedReferenceTime
        )

        let corpus = await kit.corpusKits[handle]
        let vs = await kit.vectorStores[handle]
        #expect(corpus != nil, "corpusOnly provision on SQLite must wire a Corpus")
        #expect(vs == nil, "corpusOnly provision on SQLite must NOT wire a standalone VectorStore")

        try await kit.destroy(storage: storage, handle: handle)
        let sqliteCount = await kit.openEstateCount
        #expect(sqliteCount == 0)
    }
}
