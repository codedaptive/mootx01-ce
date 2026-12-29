// RecordingPlan+PreciseEstate.swift
//
// RecordingPlan: the PreciseRecallTests estate GLKRecallRecorder records,
// seeded into GLK's corpus (BM25) and vector lanes. This is the plan's one
// file that needs SynapseKit (VectorStore); the rest of the plan is
// RecordingPlan.swift.

import Foundation
import CorpusKit
@testable import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
@testable import CognitionKit

extension RecordingPlan {
    /// The PreciseRecallTests estate: each content captured one second apart,
    /// and seeded into the corpus (BM25) and vector lanes.
    static func seedPreciseEstate(capturing contents: [String]) async throws
        -> (GeniusLocusKit, EstateHandle, [String])
    {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "precise-recall-test")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let estate = try await LocusKit.Estate.create(storage: storage, owner: owner, now: preciseNow)
        let handle = try await kit.open(storage: storage, owner: owner, now: preciseNow)
        let corpus = try await CorpusContentEngine(
            storage: storage,
            configuration: CorpusContentConfiguration(mode: .attached, indexUnit: .wholeContent),
            source: LocusDrawerCorpusContentSource(estate: estate), models: [.default])
        let vsStorage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await vsStorage.migrate(to: VectorStore.schemaDeclaration)
        let vectorStore = VectorStore(storage: vsStorage)
        let modelID = await corpus.modelID
        var ids: [String] = []
        for (index, content) in contents.enumerated() {
            let frame = CaptureFrame(
                content: content, channel: .typed, room: "ledger", latticeAnchor: .udc("000"),
                addedBy: "tester", embeddingModelID: "test-model-v1")
            let drawer = try await kit.capture(handle, frame, now: preciseNow.addingTimeInterval(Double(index)))
            ids.append(drawer.id)
            try await corpus.indexContent(id: drawer.id, now: preciseNow)
            let engram = try await corpus.embed(content)
            try await vectorStore.addVector(
                itemID: drawer.id, engram: engram, modelID: modelID, modelVersion: "1.0", filedAt: preciseNow)
        }
        try await kit.registerCorpus(corpus, for: handle)
        await kit.registerVectorStore(vectorStore, for: handle)
        return (kit, handle, ids)
    }
}
