// openFullyWiredEstate.swift
//
// Shared by the degradation suites: RecallDirectorDegradationTests.swift,
// PoolGetDrawersDegradationTests.swift, MMRHydrationDegradationTests.swift,
// ReturnHydrationDegradationTests.swift, HybridGetDrawersDegradationTests.swift,
// CorpusOnlyGetDrawersDegradationTests.swift,
// DegradedStagesHappyPathTests.swift, ScoringFallbackDispositionTests.swift and
// LocusRecallInternalReadDegradationTests.swift (unit), and
// DegradationCounterGateTests.swift (integration).

import Foundation
import LocusKit
import CorpusKit
import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
import GeniusLocusKit

/// Open an estate seeded with one drawer, registered with a corpus (a deterministic
/// `HashFloatProvider(modelID: "test-miniLM-v1")`, no model asset) and a
/// VectorStore that holds an engram for the drawer. Suitable for any lane that
/// needs all three signals active (locus, BM25, vector Hamming).
public func openFullyWiredEstate(
    content: String = "degradation test recall probe cosmos galaxy",
    ownerSuffix: String = "default"
) async throws -> (kit: GeniusLocusKit, handle: EstateHandle, drawer: LocusKit.Drawer) {
    let kit = GeniusLocusKit()
    let owner = OwnerCredentials(ownerIdentifier: "degrad-owner-\(ownerSuffix)")
    let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
    let storage = InMemoryStorage(configuration: config)
    _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: testSupportEstateInstant)
    let handle = try await kit.open(storage: storage, owner: owner, now: testSupportEstateInstant)

    let frame = CaptureFrame(
        content: content,
        channel: .typed,
        room: "degradation-tests",
        latticeAnchor: .udc("000"),
        addedBy: "degradation-tests",
        embeddingModelID: "test-model-v1"
    )
    let drawer = try await kit.capture(handle, frame, now: testSupportEstateInstant)

    // Use a deterministic provider so tests are bit-identical across runs and
    // do not depend on a model asset.
    let corpus = try await attachedCorpus(
        kit, handle,
        models: [.lsa(provider: HashFloatProvider(modelID: "test-miniLM-v1"))]
    )
    try await corpus.indexContent(id: drawer.id, now: testSupportEstateInstant)
    try await kit.registerCorpus(corpus, for: handle)

    // VectorStore: separate InMemory storage, engram keyed by drawer.id directly.
    // Registering the VectorStore ensures vectorStores[handle] is non-nil, so the
    // if-let guard in the RecallDirector reaches the findNearest call site where
    // the test seam is checked. Without a registered store the seam is never hit.
    let vsStorage = InMemoryStorage(configuration: EstateConfiguration(
        estateID: UUID(), backend: .inMemory))
    try await vsStorage.migrate(to: VectorStore.schemaDeclaration)
    let vectorStore = try VectorStore.shared(for: vsStorage)
    let engram = try await corpus.embed(content)
    let modelID = await corpus.modelID
    try await vectorStore.addVector(
        itemID: drawer.id,
        engram: engram,
        modelID: modelID,
        modelVersion: "1.0",
        filedAt: testSupportEstateInstant
    )
    await kit.registerVectorStore(vectorStore, for: handle)

    return (kit: kit, handle: handle, drawer: drawer)
}
