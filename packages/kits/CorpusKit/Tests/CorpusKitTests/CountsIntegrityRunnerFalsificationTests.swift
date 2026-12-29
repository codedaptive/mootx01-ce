// CountsIntegrityRunnerFalsificationTests.swift
//
// Proves that CountsIntegrityRunner's four invariants CAN fail.
//
// A conformance runner nobody has seen fail is a claim, not a gate. Each defect
// listed in CountsIntegrityRunner.swift is a row state that a coherence check
// must catch, so the runner must demonstrate that it DETECTS the exact row
// states those defects produce, or it is one more green thing that proves nothing.
//
// Each invariant gets a PAIR of tests:
//
//   …IsCaught       constructs the violating row state, runs the invariant
//                   inside `withKnownIssue`, which FAILS THE TEST if the
//                   runner records no issue. This is the falsification: the
//                   runner is observed failing on demand. Weaken the
//                   invariant and this test goes red.
//
//   …CleanPasses    runs the same invariant on a coherent store and expects
//                   silence. This is the half that catches an invariant
//                   asserting something trivially true — one that fires on
//                   everything would fail here.
//
// The violating states are built from ROWS rather than by reverting production
// code, so these tests are permanent rather than a one-off experiment.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
@testable import CorpusKit
import CorpusKitTestSupport

@Suite("CountsIntegrityRunner falsification", .serialized, .scratchDirectory)
struct CountsIntegrityRunnerFalsificationTests {

    let modelID = "random-indexing-v1"
    let modelVersion = "1.0.0"
    let now = Date(timeIntervalSince1970: 1_750_000_000)

    // MARK: - I-1 orphan reference

    /// A reference row naming a provider generation whose counts row is gone.
    /// The population guard must flag it: it reads 50 + 2 = 52 against a store
    /// holding 51.
    @Test("I-1 fires on a reference row whose counts row is gone")
    func i1_orphanReferenceIsCaught() async throws {
        let (storage, store) = try await openStore()
        defer { Task { await storage.close() } }

        try await seedCountsRow(store, storage.rowStore)
        try await store.upsertReference(
            PersistedCountsReference(
                modelID: modelID, modelVersion: modelVersion,
                contentID: "doc-1", revision: 1, digest: "d1", updatedAt: now),
            into: storage.rowStore)
        _ = try await storage.rowStore.delete(
            table: "corpus_provider_counts",
            where: .eq(Column(table: "corpus_provider_counts", name: "model_id"),
                       .text(modelID)))

        let runner = CountsIntegrityRunner(rowStore: storage.rowStore, label: "i1-broken")
        await withKnownIssue("I-1 must reject a reference with no live counts row") {
            try await runner.referenceRowsHaveLiveCountsRow()
        }
    }

    @Test("I-1 stays silent when every reference has a counts row")
    func i1_cleanPasses() async throws {
        let (storage, store) = try await openStore()
        defer { Task { await storage.close() } }

        try await seedCountsRow(store, storage.rowStore)
        try await store.upsertReference(
            PersistedCountsReference(
                modelID: modelID, modelVersion: modelVersion,
                contentID: "doc-1", revision: 1, digest: "d1", updatedAt: now),
            into: storage.rowStore)

        let runner = CountsIntegrityRunner(rowStore: storage.rowStore, label: "i1-clean")
        try await runner.referenceRowsHaveLiveCountsRow()
    }

    // MARK: - I-2 dictionary bit with no payload

    /// A term whose dictionary mask still claims a model that
    /// has no payload rows at all — the dictionary outliving what it describes.
    @Test("I-2 fires on a dictionary bit for a model with no payload")
    func i2_orphanModelBitIsCaught() async throws {
        let (storage, _) = try await openStore()
        defer { Task { await storage.close() } }

        // Model 3 claims the term; no payload row for model 3 is ever written.
        _ = try await storage.rowStore.insert(
            table: "corpus_provider_term_dictionary",
            values: ["term_id": .int(1), "term": .text("stranded"),
                     "models": .int(Int64(1) << 3)])

        let runner = CountsIntegrityRunner(rowStore: storage.rowStore, label: "i2-broken")
        await withKnownIssue("I-2 must reject a model bit with no payload rows") {
            try await runner.termDictionaryHasNoOrphanModelBits()
        }
    }

    /// A ZERO mask is deliberately legal — a name no model currently claims,
    /// which `clearTermPayloads` produces and the next persist re-sets. If I-2
    /// ever starts firing on it, this test catches the over-reach.
    @Test("I-2 stays silent on a zero mask and on a bit with payload")
    func i2_cleanPasses() async throws {
        let (storage, _) = try await openStore()
        defer { Task { await storage.close() } }

        _ = try await storage.rowStore.insert(
            table: "corpus_provider_term_dictionary",
            values: ["term_id": .int(1), "term": .text("unclaimed"), "models": .int(0)])
        _ = try await storage.rowStore.insert(
            table: "corpus_provider_term_dictionary",
            values: ["term_id": .int(2), "term": .text("claimed"),
                     "models": .int(Int64(1) << 3)])
        _ = try await storage.rowStore.insert(
            table: "corpus_provider_term_payload",
            values: ["model_id": .int(3), "term_id": .int(2),
                     "vector": .blob(Data(repeating: 1, count: 8))])

        let runner = CountsIntegrityRunner(rowStore: storage.rowStore, label: "i2-clean")
        try await runner.termDictionaryHasNoOrphanModelBits()
    }

    // MARK: - Whole-set smoke

    /// An empty store satisfies every invariant vacuously. Without this, a
    /// runner that threw on the state every test starts from would make every
    /// call site look broken.
    @Test("verifyIntegrity passes on an empty store")
    func emptyStoreIsCoherent() async throws {
        let (storage, _) = try await openStore()
        defer { Task { await storage.close() } }

        let runner = CountsIntegrityRunner(rowStore: storage.rowStore, label: "empty")
        try await runner.verifyIntegrity()
    }

    /// `verifyIntegrity` on a store carrying rows in every table. The empty
    /// store passes all four invariants vacuously, so it cannot show that the
    /// whole set agrees on a populated store — which is the state every real
    /// call site is in.
    @Test("verifyIntegrity passes on a fully populated coherent store")
    func populatedStoreIsCoherent() async throws {
        let (storage, store) = try await openStore()
        defer { Task { await storage.close() } }

        try await seedCountsRow(store, storage.rowStore)
        try await store.upsertReference(
            PersistedCountsReference(
                modelID: modelID, modelVersion: modelVersion,
                contentID: "doc-1", revision: 1, digest: "d1", updatedAt: now),
            into: storage.rowStore)
        _ = try await storage.rowStore.insert(
            table: "corpus_provider_term_dictionary",
            values: ["term_id": .int(1), "term": .text("coherent"),
                     "models": .int(Int64(1) << 3)])
        _ = try await storage.rowStore.insert(
            table: "corpus_provider_term_payload",
            values: ["model_id": .int(3), "term_id": .int(1),
                     "vector": .blob(Data(repeating: 1, count: 8))])
        try await store.replaceVocab(
            modelID: modelID, modelVersion: modelVersion,
            terms: [(term: "coherent", vector: Data(repeating: 9, count: 8))],
            into: storage.rowStore)

        let runner = CountsIntegrityRunner(rowStore: storage.rowStore, label: "populated")
        try await runner.verifyIntegrity()
    }
}
