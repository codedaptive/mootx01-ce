// P05ArcticCentroidTests+CommitsAndRaces.swift
// P05ArcticCentroidTests: commits per fold and span batch, moved drawers and lost centroid races (suite declared in P05ArcticCentroidTests.swift).

import CorpusKit
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SQLite3
import QueueKit
import SubstrateTypes
@testable import SynapseKit
import Testing
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

extension P05ArcticCentroidTests {
    @Test("a fold commits its container vectors in two transactions, however many containers it touches")
    func foldCommitsAreFixedPerBatch() async throws {
        let storage = CommitCountingStorage(InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)))
        let env = try await p05Environment(storage: storage)
        for room in 0..<6 {
            let seed = try await addEncodedDrawers(env, room: "commit-\(room)", count: 3, tag: "c\(room)")
            try await env.kit.foldContainerCentroidSources(env.handle, sourceIDs: seed, freshlyEncoded: true, now: env.now)
        }
        // One new drawer in one room, then one in each of six rooms: every
        // touched room and the wing republish and retire their old vector.
        var commits: [Int] = []
        for rooms in [1, 6] {
            var batch: [String] = []
            for room in 0..<rooms { batch += try await addEncodedDrawers(env, room: "commit-\(room)", count: 1, tag: "n\(rooms)-\(room)") }
            let before = storage.counter.count
            try await env.kit.foldContainerCentroidSources(env.handle, sourceIDs: batch, freshlyEncoded: true, now: env.now)
            commits.append(storage.counter.count - before)
        }
        print("COMMITS per fold (vector store), 1 room / 6 rooms: \(commits)")
        // One transaction of upserts before the checkpoint commit, one of
        // deletes after it.
        #expect(commits == [2, 2], "vector-store commits per fold: \(commits)")
    }

    @Test("a span batch writes its drawers' span rows one transaction per chunk of 8")
    func spanBatchCommitsAreFixed() async throws {
        let env = try await p05Environment()
        // A vector store of its own over a commit-counting storage, so every
        // commit counted is the batch's vector store work: span rows, the
        // centroid fold's container vectors, the fact batch.
        let storage = CommitCountingStorage(InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)))
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let store = VectorStore(storage: storage)
        await env.kit.registerVectorStore(store, for: env.handle)
        for room in 0..<3 {
            for i in 0..<5 {
                _ = try await env.kit.capture(env.handle, CaptureFrame(
                    content: "span commit drawer \(i) of room \(room) with enough words to be a source",
                    channel: .typed, room: "span-\(room)", latticeAnchor: .udc("000"), addedBy: "p05-tests",
                    embeddingModelID: "p05-fixed", sensitivity: .normal, wing: "engineering"), now: env.now.addingTimeInterval(TimeInterval(room * 5 + i)))
            }
        }
        let owed = try await env.locus.countSpanIndexDebt()
        let before = storage.counter.count
        let paid = try await env.kit.runSpanEncodeBatch(handle: env.handle, encoder: P05FixedEncoder(),
                                                        store: store, limit: 64, now: env.now)
        let commits = storage.counter.count - before
        print("COMMITS per span batch (vector store): \(commits) for \(paid) drawers")
        #expect(paid == owed && paid >= 15)
        #expect(commits == (paid + 7) / 8 + 2, "vector-store commits for a batch of \(paid) drawers: \(commits)")
        #expect(try await env.locus.countSpanIndexDebt() == 0)
    }

    @Test("a moved drawer is re-placed by the membership fold: its old room loses it, its new room gains it")
    func movedDrawerFoldMatchesRebuild() async throws {
        let env = try await p05Environment()
        var base: [String] = []
        for room in 0..<4 { base += try await addEncodedDrawers(env, room: "move-\(room)", count: 3, tag: "m\(room)") }
        try await env.kit.foldContainerCentroidSources(env.handle, sourceIDs: base, freshlyEncoded: true, now: env.now)
        let mover = base[0]
        try await env.kit.reanchor(env.handle, ReanchorFrame(rowID: mover, toRoom: "move-3", toWing: "engineering"), now: env.now)
        let incremental = try await membership(env, of: base)
        #expect(incremental.values.filter { $0.contains(mover) }.count == 2, "the mover sits in its new room and the wing only")
        _ = try await env.kit.rebuildAllContainerCentroidLanes(env.handle, now: env.now)
        #expect(try await membership(env, of: base) == incremental, "the incremental fold of a move equals a from-scratch rebuild")
    }

    /// Phase one forces `derivedCentroidFoldAttempts - 1` lost commits: the
    /// capture returns its drawer, the drawer recalls through the corpus lane,
    /// and a following fold of it commits, which holds only if the capture's
    /// retries consumed every forced loss (with no retry one loss is left and
    /// that fold throws). Each lost attempt marks the estate owed, so the debt
    /// is checked only after settling. Phase two forces every attempt to lose:
    /// the capture still returns, the estate is owed a rebuild, and the next
    /// fold plus a settle clears it.
    /// Rust twin: `impatient_capture_survives_lost_centroid_races`.
    @Test("an impatient capture survives lost centroid races and leaves repair debt when retries are exhausted")
    func impatientCaptureSurvivesLostCentroidRaces() async throws {
        let env = try await p05Environment()
        _ = try await env.kit.settleContainerCentroids(env.handle, now: env.now)
        #expect(!(try await env.kit.containerCentroidsOwed(env.handle)))

        let firstText = "kingfisher heron osprey wading bird estuary content"
        await env.kit.forceCentroidCommitLossesForTests(GeniusLocusKit.derivedCentroidFoldAttempts - 1)
        let drawer = try await env.kit.capture(env.handle, CaptureFrame(
            content: firstText, channel: .typed, room: "race-room",
            latticeAnchor: .udc("000"), addedBy: "p05-tests",
            embeddingModelID: "p05-fixed", sensitivity: .normal, wing: "engineering"),
            mode: .impatient, now: env.now)
        #expect(drawer.content == firstText)
        let recalled = try await env.kit.recall(env.handle, GLKRecallRequest(
            frame: RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured, ordering: .byEventTimeDesc),
            mode: .hybrid, scoring: .raw, limit: 50, fallback: .failClosed,
            queryText: "heron wading bird", origin: .internal), now: env.now)
        let hit = try #require(recalled.hits.first { $0.drawer?.id == drawer.id },
            "the drawer captured after lost races must recall")
        #expect(hit.sources.contains(.corpusBM25), "it recalls through the corpus lane; got \(hit.sources)")
        try await env.kit.foldContainerCentroidSources(env.handle, sourceIDs: [drawer.id], now: env.now)
        _ = try await env.kit.settleContainerCentroids(env.handle, now: env.now)
        #expect(!(try await env.kit.containerCentroidsOwed(env.handle)))

        let secondText = "quartz feldspar mica granite mountain content"
        await env.kit.forceCentroidCommitLossesForTests(GeniusLocusKit.derivedCentroidFoldAttempts)
        var secondDrawer: Drawer?
        do {
            secondDrawer = try await env.kit.capture(env.handle, CaptureFrame(
                content: secondText, channel: .typed, room: "race-room",
                latticeAnchor: .udc("000"), addedBy: "p05-tests",
                embeddingModelID: "p05-fixed", sensitivity: .normal, wing: "engineering"),
                mode: .impatient, now: env.now.addingTimeInterval(1))
            #expect(secondDrawer?.content == secondText)
        } catch {
            #expect(Bool(false), "exhausted centroid races must not fail capture: \(error)")
        }
        #expect(try await env.kit.containerCentroidsOwed(env.handle), "the estate owes a centroid rebuild")
        if let secondDrawer {
            try await env.kit.foldContainerCentroidSources(env.handle, sourceIDs: [secondDrawer.id], now: env.now)
            _ = try await env.kit.settleContainerCentroids(env.handle, now: env.now)
            #expect(!(try await env.kit.containerCentroidsOwed(env.handle)), "settling clears the debt")
        }
    }

    @Test("a committed mutation succeeds when its centroid fold loses races, and the estate is owed a fold")
    func committedMutationSurvivesLostCentroidRaces() async throws {
        // A committed mutation never reports failure because its post-commit
        // centroid fold lost a race to a concurrent fold (a span-encode drain
        // folding a sibling drawer). Rust twin:
        // `committed_mutation_survives_lost_centroid_races`.
        let env = try await p05Environment()
        let ids = try await addEncodedDrawers(env, room: "race-room", count: 3, tag: "r")
        try await env.kit.foldContainerCentroidSources(env.handle, sourceIDs: ids, freshlyEncoded: true, now: env.now)
        _ = try await env.kit.settleContainerCentroids(env.handle, now: env.now)
        #expect(!(try await env.kit.containerCentroidsOwed(env.handle)))
        func row() async throws -> Drawer { try #require(try await env.locus.getDrawers(ids: [ids[0]]).first) }

        // One lost race: the retry re-reads and folds, and the contest reports success.
        await env.kit.forceCentroidCommitLossesForTests(1)
        try await env.kit.mutate(env.handle, MutateFrame(rowID: ids[0], kind: .contest), now: env.now)
        #expect(try await row().state == .contested)
        _ = try await env.kit.settleContainerCentroids(env.handle, now: env.now)
        #expect(!(try await env.kit.containerCentroidsOwed(env.handle)))

        // Every attempt loses: the resolve still reports success, the state
        // changed, and the durable repair marker leaves the estate owed a rebuild.
        await env.kit.forceCentroidCommitLossesForTests(GeniusLocusKit.derivedCentroidFoldAttempts)
        try await env.kit.mutate(env.handle, MutateFrame(rowID: ids[0], kind: .resolve), now: env.now)
        #expect(try await row().state == .active)
        #expect(try await env.kit.containerCentroidsOwed(env.handle), "the drawer is owed a fold")
        // Exactly derivedCentroidFoldAttempts attempts consumed the forced losses: the next fold commits.
        try await env.kit.foldContainerCentroidSources(env.handle, sourceIDs: [ids[0]], now: env.now)
        _ = try await env.kit.settleContainerCentroids(env.handle, now: env.now)
        #expect(!(try await env.kit.containerCentroidsOwed(env.handle)), "the rebuild settles the debt")
    }
}
