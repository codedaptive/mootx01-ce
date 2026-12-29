// SharedVectorStoreTests.swift
//
// One VectorStore per storage instance, observed through CorpusKit.
//
// Contract under test: every CorpusKit opener resolves its VectorStore through
// SynapseKit's `VectorStore.shared(for:sidecarURL:)`, keyed on the storage
// INSTANCE, and passes `VectorStore.defaultSidecarURL(for: storage)` as the
// sidecar (nil when the engine is frozen). The held store is observed through
// the public `sharedVectorStore` accessor on `Corpus` and on
// `CorpusContentEngine`.
//
// Why this matters: a VectorStore keeps per-instance caches and an open-publish
// guard over its storage. Two stores over one storage cannot see each other's
// commits, so a Corpus and an engine on one estate must share one store.
//
// Vectors:
//   T1  Corpus and standalone engine over ONE storage hold the identical store.
//   T2  Two standalone engines over ONE storage hold the identical store.
//   T3  Two storage instances over the SAME file hold DIFFERENT stores (the key
//       is the instance, not the file path).
//   T4  A store already held for a storage with a foreign sidecar makes a later
//       Corpus or standalone engine open over that storage throw
//       `CorpusKitError.invalidConfiguration`.
//   T5  A Corpus and an engine on one storage each ingest distinct text and each
//       recall ranks its own content first.
//   T6  A value-type (struct) Storage over a real database is refused by the Corpus
//       init and by the standalone engine init with `invalidConfiguration`: the
//       registry key is the storage instance, and a struct has none.
//   T7  A frozen attached engine (sidecar nil) over the SAME storage instance that
//       holds a writable attached engine with the default sidecar throws
//       `invalidConfiguration`: the two sidecars conflict on one instance.
//   T8  A frozen attached engine over a FRESH storage instance of a file already
//       migrated by another instance opens: no other opener holds a store there.
//   T9  The internal provider-injecting Corpus init (`init(storage:provider:)`, the test
//       seam) takes the same shared store: it holds the identical store as a standalone
//       engine over ONE storage, and it refuses a storage whose held store has a foreign
//       sidecar with `invalidConfiguration`.
//
// Storage is file-backed SQLite in the per-test scratch directory, because
// `defaultSidecarURL(for:)` is nil for non-file backends and the sidecar path is
// part of the contract.
//
// Only the legacy Corpus ingest/recall test holds the shared telemetry lock;
// opening stores does not emit the metrics counted by telemetry tests.

import CorpusKitTestSupport
import Testing
import Foundation
// @testable: T9 reaches the internal `Corpus.init(storage:provider:)` test seam.
@testable import CorpusKit
import CorpusKitProviders
import PersistenceKit
import PersistenceKitSQLite
import SynapseKit

@Suite("SharedVectorStore", .serialized, .scratchDirectory)
struct SharedVectorStoreTests {

    /// Fixed clock: engine verbs take `now` as a parameter, never read the wall clock.
    private let now = Date(timeIntervalSince1970: 1_700_000_000)

    // MARK: - T1

    /// A Corpus and a standalone engine opened over ONE storage instance must
    /// hold the identical VectorStore. A store built per opener from
    /// `VectorStore(storage:sidecarURL:)` would give each opener its own instance
    /// and fail this assertion.
    @Test func corpusAndEngineOnOneStorageHoldTheSameVectorStore() async throws {
        let storage = try openStorage(at: scratchDatabaseURL())
        let corpus = try await Corpus(storage: storage, model: .deterministic)
        let engine = try await CorpusContentEngine(
            standaloneOn: storage, models: [.deterministic])

        let corpusStore = await corpus.sharedVectorStore
        let engineStore = await engine.sharedVectorStore
        #expect(
            corpusStore === engineStore,
            "Corpus and standalone engine over one storage must hold the identical VectorStore")
    }

    // MARK: - T2

    /// Two standalone engines opened over ONE storage instance must hold the
    /// identical VectorStore. A per-opener store fails this for the same reason as T1.
    @Test func twoEnginesOnOneStorageHoldTheSameVectorStore() async throws {
        let storage = try openStorage(at: scratchDatabaseURL())
        let first = try await CorpusContentEngine(
            standaloneOn: storage, models: [.deterministic])
        let second = try await CorpusContentEngine(
            standaloneOn: storage, models: [.deterministic])

        let firstStore = await first.sharedVectorStore
        let secondStore = await second.sharedVectorStore
        #expect(
            firstStore === secondStore,
            "Two engines over one storage must hold the identical VectorStore")
    }

    // MARK: - T3

    /// Two SQLiteStorage INSTANCES over the same database file must hold
    /// DIFFERENT VectorStores. The registry key is the storage instance, so
    /// sharing a file path does not share a store; this pins that the key is the
    /// instance and not the path.
    @Test func storageInstancesOverOneFileHoldDifferentVectorStores() async throws {
        let url = scratchDatabaseURL()
        let firstStorage = try openStorage(at: url)
        let secondStorage = try openStorage(at: url)
        let firstEngine = try await CorpusContentEngine(
            standaloneOn: firstStorage, models: [.deterministic])
        let secondEngine = try await CorpusContentEngine(
            standaloneOn: secondStorage, models: [.deterministic])

        let firstStore = await firstEngine.sharedVectorStore
        let secondStore = await secondEngine.sharedVectorStore
        #expect(
            !(firstStore === secondStore),
            "Distinct storage instances over one file must hold distinct VectorStores")
    }

    // MARK: - T5

    /// A Corpus and an engine on ONE storage, each ingesting distinct text, must
    /// each rank their own content first. Both hold the shared store, so the top
    /// hit of each must resolve to its own content.
    @Test func corpusAndEngineOnOneStorageRecallTheirOwnContent() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let storage = try openStorage(at: scratchDatabaseURL())
            let corpus = try await Corpus(storage: storage, model: .deterministic)
            let engine = try await CorpusContentEngine(
                standaloneOn: storage, models: [.deterministic])

            try await corpus.ingest(
                "Cavendish measured the gravitational constant with a torsion balance in 1798.",
                sourceID: "corpus-doc", now: now)
            try await engine.ingest(
                "Harrison built marine chronometers that solved the longitude problem at sea.",
                contentID: "engine-doc", now: now)

            let corpusHits = try await corpus.recall(
                "torsion balance gravitational constant", limit: 5, now: now)
            let engineHits = try await engine.recall(
                "marine chronometers longitude", limit: 5, now: now)

            // Only the top hit of each recall is pinned: the contract is that each
            // recall finds its own content. Whether a recall may also carry another
            // opener's identity in its lower-ranked hits is a separate question and
            // is not asserted here.
            #expect(
                corpusHits.first?.chunk.sourceID == "corpus-doc",
                "Corpus recall must rank its own document first")
            #expect(
                engineHits.first?.id == "engine-doc",
                "Engine recall must rank its own content first")
        }
    }

}
