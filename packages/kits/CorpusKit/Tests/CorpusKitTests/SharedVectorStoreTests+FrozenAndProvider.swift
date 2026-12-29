// SharedVectorStoreTests: frozen and provider tests. The suite and its traits are declared in SharedVectorStoreTests.swift.

import CorpusKitTestSupport
import Testing
import Foundation
@testable import CorpusKit
import CorpusKitProviders
import PersistenceKit
import PersistenceKitSQLite
import SynapseKit

extension SharedVectorStoreTests {
    // MARK: - T7
    /// A writable attached engine holds the default sidecar on one storage instance. A
    /// frozen attached engine over that same instance asks for no sidecar (nil), which
    /// conflicts with the held store, so the frozen open throws `invalidConfiguration`.
    /// The writer is kept alive across the frozen open: the registry holds stores weakly.
    @Test func frozenAttachedEngineRefusesStorageHoldingDefaultSidecarStore() async throws {
        let storage = try openStorage(at: scratchDatabaseURL())
        let writer = try await CorpusContentEngine(
            storage: storage, configuration: try attachedConfiguration(),
            source: EmptyContentSource(), models: [.deterministic])

        let caught = await errorThrown {
            _ = try await CorpusContentEngine(
                storage: storage, configuration: try attachedConfiguration(),
                source: EmptyContentSource(), models: [.deterministic], frozen: true)
        }
        expectInvalidConfiguration(caught, opener: "frozen attached engine init")
        withExtendedLifetime(writer) {}
    }

    // MARK: - T8
    /// A frozen attached engine opens on a fresh storage instance of a file that another
    /// instance has already migrated. The earlier instance is released before the frozen
    /// open, so the fresh instance holds no other opener and the frozen open must succeed.
    @Test func frozenAttachedEngineOpensOnAFreshInstanceOfAMigratedFile() async throws {
        let url = scratchDatabaseURL()
        do {
            let migrating = try openStorage(at: url)
            _ = try await CorpusContentEngine(
                storage: migrating, configuration: try attachedConfiguration(),
                source: EmptyContentSource(), models: [.deterministic])
        }

        let fresh = try openStorage(at: url)
        _ = try await CorpusContentEngine(
            storage: fresh, configuration: try attachedConfiguration(),
            source: EmptyContentSource(), models: [.deterministic], frozen: true)
    }

    // MARK: - T9
    /// The provider-injecting Corpus init over ONE storage instance must hold the
    /// identical VectorStore as a standalone engine on that storage. Fails if that
    /// init builds its own store with `VectorStore(storage:sidecarURL:)`.
    @Test func providerCorpusAndEngineOnOneStorageHoldTheSameVectorStore() async throws {
        let storage = try openStorage(at: scratchDatabaseURL())
        let engine = try await CorpusContentEngine(
            standaloneOn: storage, models: [.deterministic])
        let corpus = try await Corpus(storage: storage, provider: RandomIndexingProvider())

        let engineStore = await engine.sharedVectorStore
        let corpusStore = await corpus.sharedVectorStore
        #expect(
            corpusStore === engineStore,
            "Provider-injected Corpus and standalone engine over one storage must hold the identical VectorStore")
    }

    /// The provider-injecting Corpus init must refuse a storage whose held VectorStore
    /// was opened with a foreign sidecar, throwing `invalidConfiguration` before the
    /// Corpus is returned. Fails if that init builds its own store: nothing consults
    /// the registry, so nothing throws.
    @Test func providerCorpusOpenRefusesStorageHoldingForeignSidecarStore() async throws {
        let storage = try openStorage(at: scratchDatabaseURL())
        let squatter = try holdForeignSidecarStore(on: storage)

        let caught = await errorThrown {
            _ = try await Corpus(storage: storage, provider: RandomIndexingProvider())
        }
        expectInvalidConfiguration(caught, opener: "Corpus init(storage:provider:)")
        withExtendedLifetime(squatter) {}
    }
}
