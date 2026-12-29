import CorpusKitProviders
import CorpusKitTestSupport
import CorpusKitWholeRecordDense
import Foundation
import PersistenceKit
@testable import SynapseKit
import Testing
@testable import CorpusKit

private actor KilledRetrainSource: CorpusContentSource {
    private var records: [String: CorpusContentRecord] = [:]

    func put(id: String, text: String) {
        records[id] = CorpusContentRecord(
            id: id, revision: 1, digest: CorpusContentDigest.digest(text), text: text,
            filedAt: Date(timeIntervalSince1970: 1_000))
    }

    func record(for id: CorpusContentID) async throws -> CorpusContentRecord? { records[id] }
    func activeContentIDs() async throws -> [CorpusContentID] { records.keys.sorted() }
    func changes(since cursor: String?, limit: Int) async throws -> CorpusContentChangeBatch { .empty }
}

private let killedRetrainModel = "random-indexing-v1"
private let killedRetrainQuery = "harbor lantern"
private let killedRetrainNow = Date(timeIntervalSince1970: 1_700_000_000)

private func killedRetrainEngine(
    storage: any Storage, source: KilledRetrainSource
) async throws -> CorpusContentEngine {
    let configuration = try CorpusContentConfiguration(mode: .attached, indexUnit: .wholeContent)
    return try await CorpusContentEngine(
        storage: storage, configuration: configuration, source: source,
        models: [.randomIndexing(provider: RandomIndexingProvider())])
}

private func seedRetrainCorpus(_ source: KilledRetrainSource) async {
    // Fifty records keep the basis out of the young-basis post-ingest settle path.
    for index in 0..<50 {
        let text = index.isMultiple(of: 2)
            ? "harbor river lantern cargo term\(index)"
            : "meadow orchard garden forest term\(index)"
        await source.put(id: "doc-\(index)", text: text)
    }
}

private func interruptRetrain(
    storage: any Storage, source: KilledRetrainSource
) async throws -> (old: [Float], new: [Float], basis: Data, generation: Int64) {
    await seedRetrainCorpus(source)
    let engine = try await killedRetrainEngine(storage: storage, source: source)
    try await engine.reindex(now: killedRetrainNow)
    let vectors = await engine.vectorStore
    let generation = try await vectors.servingGeneration(for: killedRetrainModel)
    try #require(generation == 1)
    let old = try #require(await engine.embedQueryPerSignal(killedRetrainQuery)[killedRetrainModel])
    let basis = try #require(try await BasisStore(storage: storage)
        .load(modelID: killedRetrainModel, modelVersion: "1.1.0")?.basis)

    await source.put(id: "extra", text: "harbor galaxy telescope orbit satellite")
    try await engine.indexContent(id: "extra", now: killedRetrainNow)
    await engine._armReindexKillBeforePublish()
    await #expect(throws: Never.self, "the killed reindex returns before publish without throwing") {
        try await engine.reindex(now: killedRetrainNow)
    }
    try #require(try await vectors.buildingShadowGenerations()[killedRetrainModel] != nil)
    let new = try #require(await engine.embedQueryPerSignal(killedRetrainQuery)[killedRetrainModel])
    try #require(new != old, "precondition: retraining must change the query vector")
    return (old, new, basis, generation)
}

private struct PublicationFixture {
    let storage: any Storage
    let source: KilledRetrainSource
    let engine: CorpusContentEngine
    let old: [Float]
    let basis: Data
    let generation: Int64
}

private func publicationFixture() async throws -> PublicationFixture {
    let storage = try await runBlockingTestWork { try makeScratchStorage() }
    let source = KilledRetrainSource()
    await seedRetrainCorpus(source)
    let engine = try await killedRetrainEngine(storage: storage, source: source)
    try await engine.reindex(now: killedRetrainNow)
    let generation = try await engine.vectorStore.servingGeneration(for: killedRetrainModel)
    try #require(generation == 1)
    let old = try #require(await engine.embedQueryPerSignal(killedRetrainQuery)[killedRetrainModel])
    let basis = try #require(try await BasisStore(storage: storage)
        .load(modelID: killedRetrainModel, modelVersion: "1.1.0")?.basis)
    return PublicationFixture(storage: storage, source: source, engine: engine,
                              old: old, basis: basis, generation: generation)
}

private func admitRetrainDocument(_ fixture: PublicationFixture) async throws {
    await fixture.source.put(id: "extra", text: "harbor galaxy telescope orbit satellite")
    try await fixture.engine.indexContent(id: "extra", now: killedRetrainNow)
}

@Suite(.scratchDirectory)
struct KilledRetrainBasisTests {
    @Test func killedRetrainLeavesResumedShadowBuilding() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let fixture = try await publicationFixture()
            let vectors = await fixture.engine.vectorStore
            let begun = try await vectors.beginShadowGeneration(modelIDs: [killedRetrainModel])
            let shadow = try #require(begun[killedRetrainModel])
            try #require(try await vectors.buildingShadowGenerations()[killedRetrainModel] == shadow)
            try await admitRetrainDocument(fixture)
            await fixture.engine._armReindexKillBeforePublish()
            try await fixture.engine.reindex(now: killedRetrainNow)
            #expect(try await vectors.buildingShadowGenerations()[killedRetrainModel] == shadow,
                    "the resumed shadow remains building at its original generation")
            #expect(try await vectors.servingGeneration(for: killedRetrainModel) == fixture.generation)
            let basis = try #require(try await BasisStore(storage: fixture.storage)
                .load(modelID: killedRetrainModel, modelVersion: "1.1.0")?.basis)
            #expect(basis.elementsEqual(fixture.basis), "the serving basis remains persisted")
            await fixture.storage.close()
        }
    }

    @Test func abortedReindexRestoresServingBasis() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let fixture = try await publicationFixture()
            try await admitRetrainDocument(fixture)
            await fixture.engine._armTrainFault(afterModelID: killedRetrainModel)
            let error = await #expect(throws: CorpusKitError.self) {
                try await fixture.engine.reindex(now: killedRetrainNow)
            }
            guard case .invalidConfiguration(let message)? = error else {
                Issue.record("expected the injected training fault, got \(String(describing: error))")
                return
            }
            #expect(message.contains("injected training fault after commit"))
            let actual = try #require(await fixture.engine.embedQueryPerSignal(killedRetrainQuery)[killedRetrainModel])
            #expect(actual.elementsEqual(fixture.old), "aborted reindex must restore the in-process basis")
            let basis = try #require(try await BasisStore(storage: fixture.storage)
                .load(modelID: killedRetrainModel, modelVersion: "1.1.0")?.basis)
            #expect(basis.elementsEqual(fixture.basis), "aborted reindex must leave the old basis persisted")
            let reopened = try await killedRetrainEngine(storage: fixture.storage, source: fixture.source)
            let afterOpen = try #require(await reopened.embedQueryPerSignal(killedRetrainQuery)[killedRetrainModel])
            #expect(afterOpen.elementsEqual(fixture.old), "reopened engine must use the old basis")
            await fixture.storage.close()
        }
    }

    @Test func publishRefusesWhenShadowNoLongerBuilding() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let fixture = try await publicationFixture()
            try await admitRetrainDocument(fixture)
            let otherVectors = VectorStore(storage: fixture.storage)
            await fixture.engine._setBeforeReindexPublish {
                _ = try await otherVectors.abandonShadowGeneration(modelIDs: [killedRetrainModel])
            }
            let error = await #expect(throws: CorpusKitError.self) {
                try await fixture.engine.reindex(now: killedRetrainNow)
            }
            guard case .storeUnavailable(let message)? = error else {
                Issue.record("expected the publish refusal, got \(String(describing: error))")
                return
            }
            #expect(message == "reindex publish refused: random-indexing-v1 no longer holds its building shadow")
            let basis = try #require(try await BasisStore(storage: fixture.storage)
                .load(modelID: killedRetrainModel, modelVersion: "1.1.0")?.basis)
            #expect(basis.elementsEqual(fixture.basis), "a lost shadow must not publish the basis")
            let current = try #require(await fixture.engine.embedQueryPerSignal(killedRetrainQuery)[killedRetrainModel])
            #expect(current.elementsEqual(fixture.old), "a refused publish must restore the old provider")
            #expect(try await fixture.engine.vectorStore.servingGeneration(for: killedRetrainModel) == fixture.generation)
            await fixture.storage.close()
        }
    }

    @Test func completedReindexPublishesBasisWithGeneration() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let fixture = try await publicationFixture()
            try await admitRetrainDocument(fixture)
            try await fixture.engine.reindex(now: killedRetrainNow)
            let generation = try await fixture.engine.vectorStore.servingGeneration(for: killedRetrainModel)
            #expect(generation == fixture.generation + 1)
            let current = try #require(await fixture.engine.embedQueryPerSignal(killedRetrainQuery)[killedRetrainModel])
            try #require(!current.elementsEqual(fixture.old), "retraining must change the query embedding")
            let digest = try #require(await fixture.engine.providerGenerations()
                .first { $0.modelID == killedRetrainModel }?.basisDigest)
            let basis = try #require(try await BasisStore(storage: fixture.storage)
                .load(modelID: killedRetrainModel, modelVersion: "1.1.0")?.basis)
            #expect(CorpusContentDigest.digest(basis) == digest)
            let reopened = try await killedRetrainEngine(storage: fixture.storage, source: fixture.source)
            let afterOpen = try #require(await reopened.embedQueryPerSignal(killedRetrainQuery)[killedRetrainModel])
            #expect(afterOpen.elementsEqual(current), "published basis must survive reopen")
            await fixture.storage.close()
        }
    }

    @Test(arguments: ["train fault after the training commit", "kill before publish"])
    func killedSettleKeepsOldBasisServing(fault: String) async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let storage = try makeScratchStorage()
            let source = KilledRetrainSource()
            for index in 0..<3 {
                let text = index.isMultiple(of: 2)
                    ? "harbor river lantern cargo term\(index)"
                    : "meadow orchard garden forest term\(index)"
                await source.put(id: "doc-\(index)", text: text)
            }
            let engine = try await killedRetrainEngine(storage: storage, source: source)
            try await engine.reindex(now: killedRetrainNow)
            try #require(try await engine.vectorStore.servingGeneration(for: killedRetrainModel) == 1)
            let old = try #require(await engine.embedQueryPerSignal(killedRetrainQuery)[killedRetrainModel])
            let basisStore = BasisStore(storage: storage)
            let oldBasis = try #require(try await basisStore.load(modelID: killedRetrainModel, modelVersion: "1.1.0"))
            await source.put(id: "extra", text: "harbor lantern galaxy telescope orbit satellite")
            let indexedCount = try await engine.indexedContentIDs().count
            try #require(oldBasis.trainedChunkCount < 50 && indexedCount + 1 > oldBasis.trainedChunkCount)

            if fault == "train fault after the training commit" {
                await engine._armTrainFault(afterModelID: killedRetrainModel)
                let error = await #expect(throws: CorpusKitError.self) {
                    try await engine.indexContent(id: "extra", now: killedRetrainNow)
                }
                if case .invalidConfiguration(let message)? = error {
                    #expect(message.contains("injected training fault after commit"))
                } else {
                    Issue.record("expected the injected training fault, got \(String(describing: error))")
                }
            } else {
                await engine._armReindexKillBeforePublish()
                try await engine.indexContent(id: "extra", now: killedRetrainNow)
                try #require(try await engine.vectorStore.buildingShadowGenerations()[killedRetrainModel] != nil)
                let new = try #require(await engine.embedQueryPerSignal(killedRetrainQuery)[killedRetrainModel])
                try #require(new != old, "precondition: retraining must change the query vector")
            }

            let reopened = try await killedRetrainEngine(storage: storage, source: source)
            let persisted = try #require(try await basisStore.load(modelID: killedRetrainModel, modelVersion: "1.1.0")?.basis)
            #expect(persisted == oldBasis.basis, "settle must leave the serving basis persisted")
            #expect(try await reopened.vectorStore.servingGeneration(for: killedRetrainModel) == 1)
            let actual = try #require(await reopened.embedQueryPerSignal(killedRetrainQuery)[killedRetrainModel])
            #expect(actual == old, "reopened query must use the old serving basis")
            await storage.close()
        }
    }

    @Test func killedRetrainKeepsOldBasisServing() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let storage = try makeScratchStorage()
            let source = KilledRetrainSource()
            let interrupted = try await interruptRetrain(storage: storage, source: source)
            let reopened = try await killedRetrainEngine(storage: storage, source: source)
            let generation = try await reopened.vectorStore.servingGeneration(for: killedRetrainModel)
            #expect(generation == interrupted.generation, "the old generation still serves")
            let actual = try #require(await reopened.embedQueryPerSignal(killedRetrainQuery)[killedRetrainModel])
            #expect(actual.elementsEqual(interrupted.old),
                "reopened query must use the old serving basis; old prefix \(Array(interrupted.old.prefix(8))), new prefix \(Array(interrupted.new.prefix(8)))")
            let basis = try #require(try await BasisStore(storage: storage)
                .load(modelID: killedRetrainModel, modelVersion: "1.1.0")?.basis)
            #expect(basis.elementsEqual(interrupted.basis), "interrupted reindex must leave the old basis persisted")
            await storage.close()
        }
    }
}
