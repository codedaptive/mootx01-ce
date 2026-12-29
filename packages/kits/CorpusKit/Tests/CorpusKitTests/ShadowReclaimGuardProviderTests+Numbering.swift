// ShadowReclaimGuardProviderTests: numbering tests. The suite and its traits are declared in ShadowReclaimGuardProviderTests.swift.
// Past 150 lines: the lsa-v1 numbering and reclaim cases T15 to T19, one test per case.

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
@testable import SynapseKit
import CorpusKitProviders
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

extension ShadowReclaimGuardProviderTests {
    // MARK: T15
    /// Every lsa-v1 number issued before a reclaim, and the reclaim's own published
    /// generation, stays issued after a reopen: the reclaim keeps the registry row, so
    /// the next begin numbers its shadow above all of them (SYNAPSEKIT_SPEC B-16d, S-288).
    @Test("T15 after reclaimEstateLSA and a reopen, a begin issues above every earlier lsa-v1 number")
    func t15ReclaimThenBeginIssuesAboveEveryEarlierNumber() async throws {
        let estate = ShadowGuardEstate(name: "t15")
        let model = "lsa-v1"

        // Process 1: issue numbers by a publish and a begin + abandon, then reclaim.
        let storage = try await shadowGuardOpenProviderEstate(estate)
        let vectors = VectorStore(storage: storage)
        var issued: [Int64] = [try await shadowGuardPublishEmpty(vectors, modelID: model)]
        let abandoned = try await vectors.beginShadowGeneration(modelIDs: [model])
        issued.append(try #require(abandoned[model]))
        _ = try await vectors.abandonShadowGeneration(modelIDs: [model])
        try await BasisStore(storage: storage).upsert(.init(
            modelID: model, modelVersion: "1.1.0", basis: Data("lsa-v1-seed".utf8),
            trainedAt: Self.providerNow, trainedChunkCount: 3))

        try await ScopedLSAIndex(storage: storage, vectorStore: vectors).reclaimEstateLSA()
        let published = try await vectors.servingGeneration(for: model)
        issued.append(published)
        let highest = try #require(issued.max())
        #expect(published == highest,
                "precondition: the reclaim publishes a new number above \(issued.dropLast()); got \(published)")
        await storage.close()

        // Process 2: reopen on a fresh store and begin.
        let reopened = try await shadowGuardOpenProviderEstate(estate)
        let registryServing = try await shadowGuardServing(reopened, modelID: model)
        #expect(registryServing == published,
                "S-288: the reclaim keeps the lsa-v1 registry row at serving \(published); registry serving = \(registryServing)")
        let allocated = try await VectorStore(storage: reopened).beginShadowGeneration(modelIDs: [model])
        let begun = try #require(allocated[model])
        #expect(begun > highest,
                "S-288: no lsa-v1 number is reissued; begin returned \(begun), numbers issued before = \(issued)")
        await reopened.close()
    }

    // MARK: T16
    /// A reclaim on an estate a completed reclaim already emptied finds nothing to do
    /// and issues no number, so the next begin is exactly one above the generation the
    /// first reclaim published.
    @Test("T16 a repeat reclaimEstateLSA issues no number: the next begin is P + 1")
    func t16RepeatReclaimIssuesNoNumber() async throws {
        let estate = ShadowGuardEstate(name: "t16")
        let model = "lsa-v1"
        _ = try await stageEstateLSAOrphan(estate, model: model)

        // Process 2: the first reclaim completes and publishes P.
        let first = try await shadowGuardOpenProviderEstate(estate)
        let firstVectors = VectorStore(storage: first)
        try await ScopedLSAIndex(storage: first, vectorStore: firstVectors).reclaimEstateLSA()
        let published = try await firstVectors.servingGeneration(for: model)
        await first.close()

        // Process 3: the repeat reclaim, then a begin on the same store.
        let second = try await shadowGuardOpenProviderEstate(estate)
        let secondVectors = VectorStore(storage: second)
        try await ScopedLSAIndex(storage: second, vectorStore: secondVectors).reclaimEstateLSA()

        let building = try await shadowGuardBuilding(second)
        #expect(building[model] == nil,
                "B-30: a repeat reclaim leaves no lsa-v1 shadow building; building = \(building)")
        let allocated = try await secondVectors.beginShadowGeneration(modelIDs: [model])
        let begun = try #require(allocated[model])
        #expect(begun == published + 1,
                "S-288: a repeat reclaim issues no number, so the next begin is \(published + 1); got \(begun)")
        await second.close()
    }

    // MARK: T17
    /// A leftover lsa-v1 coverage row is something to reclaim on its own, with no basis
    /// row and no registry row: the reclaim deletes it.
    @Test("T17 a leftover lsa-v1 coverage row with no basis or registry row is reclaimed")
    func t17LeftoverProviderRowIsReclaimed() async throws {
        let estate = ShadowGuardEstate(name: "t17")
        let model = "lsa-v1"
        let storage = try await shadowGuardOpenProviderEstate(estate)
        let vectors = VectorStore(storage: storage)
        let coverage = CorpusProviderCoverageStore(storage: storage)
        try await coverage.markCovered(
            [(contentID: "leftover-doc", modelID: model, basisDigest: "leftover-digest")], now: Self.providerNow)
        let seeded = try await coverage.coveredCount(modelID: model, basisDigest: "leftover-digest")
        #expect(seeded == 1, "precondition: one lsa-v1 coverage row is seeded; got \(seeded)")

        try await ScopedLSAIndex(storage: storage, vectorStore: vectors).reclaimEstateLSA()

        let remaining = try await coverage.coveredCount(modelID: model, basisDigest: "leftover-digest")
        #expect(remaining == 0,
                "the reclaim deletes a leftover lsa-v1 coverage row; \(remaining) row(s) remain")
        await storage.close()
    }

    // MARK: T18
    /// An lsa-v1 orphan is something to reclaim with no provider rows at all: the reclaim
    /// resumes it and publishes its generation G, and nothing is left building.
    @Test("T18 an lsa-v1 orphan with no provider rows is ended: serving becomes G")
    func t18OrphanWithNoProviderRowsIsEnded() async throws {
        let estate = ShadowGuardEstate(name: "t18")
        let model = "lsa-v1"
        let orphan = try await stageOrphan(estate, model: model)

        let storage = try await shadowGuardOpenProviderEstate(estate)
        let vectors = VectorStore(storage: storage)
        let listed = try await vectors.buildingShadowGenerations()
        #expect(listed[model] == orphan, "precondition: the lsa-v1 orphan survives the reopen; building = \(listed)")

        try await ScopedLSAIndex(storage: storage, vectorStore: vectors).reclaimEstateLSA()

        let building = try await vectors.buildingShadowGenerations()
        #expect(building[model] == nil,
                "B-30: the reclaim ends an lsa-v1 orphan with no provider rows; building = \(building)")
        let published = try await vectors.servingGeneration(for: model)
        #expect(published == orphan,
                "B-30: the reclaim publishes the orphan's G=\(orphan); published generation is \(published)")
        await storage.close()
    }

    // MARK: T19
    /// lsa-v1 vectors served at S are something to reclaim with no provider rows: the
    /// reclaim publishes an emptied generation above S, so no lsa-v1 vector row is left
    /// at the serving generation.
    @Test("T19 lsa-v1 vectors at the serving generation with no provider rows are reclaimed")
    func t19ServingVectorsWithNoProviderRowAreReclaimed() async throws {
        let estate = ShadowGuardEstate(name: "t19")
        let model = "lsa-v1"

        // Process 1: write one lsa-v1 row into a shadow and publish it as S.
        let seed = try await shadowGuardOpenProviderEstate(estate)
        let seedVectors = VectorStore(storage: seed)
        let staged = try await shadowGuardLeaveOrphan(
            seedVectors, modelID: model, ghostItemID: "legacy-doc", now: Self.providerNow)
        try await seedVectors.publishShadowGeneration(modelIDs: [model])
        let served = try await shadowGuardVectorItemIDs(seed, modelID: model, generation: staged)
        #expect(served == ["legacy-doc"], "precondition: one lsa-v1 row is served at S=\(staged); got \(served)")
        await seed.close()

        // Process 2: reopen and reclaim.
        let storage = try await shadowGuardOpenProviderEstate(estate)
        let vectors = VectorStore(storage: storage)
        try await ScopedLSAIndex(storage: storage, vectorStore: vectors).reclaimEstateLSA()

        let serving = try await vectors.servingGeneration(for: model)
        #expect(serving > staged,
                "the reclaim publishes a generation above S=\(staged); serving generation is \(serving)")
        let left = try await shadowGuardVectorItemIDs(storage, modelID: model, generation: serving)
        #expect(left.isEmpty,
                "no lsa-v1 vector row is left at serving generation \(serving); got \(left)")
        await storage.close()
    }
}
