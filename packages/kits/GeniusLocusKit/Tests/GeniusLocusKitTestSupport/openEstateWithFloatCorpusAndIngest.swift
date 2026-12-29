import CorpusKit
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory

/// Open an estate, capture a drawer, register a float-capable corpus with
/// that drawer indexed. This is the happy path where the dense lane fires.
public func openEstateWithFloatCorpusAndIngest() async throws
    -> (kit: GeniusLocusKit, handle: EstateHandle, drawer: LocusKit.Drawer) {
    let kit = GeniusLocusKit()
    let owner = OwnerCredentials(ownerIdentifier: "dense-lane-float-owner")
    let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
    let storage = InMemoryStorage(configuration: config)
    _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: testSupportEstateInstant)
    let handle = try await kit.open(storage: storage, owner: owner, now: testSupportEstateInstant)

    let frame = CaptureFrame(
        content: "dense float lane test content for embedding recall",
        channel: .typed,
        room: "dense-lane-tests",
        latticeAnchor: .udc("000"),
        addedBy: "dense-lane-tests",
        embeddingModelID: "test-model-v1"
    )
    let drawer = try await kit.capture(handle, frame, now: testSupportEstateInstant)

    let corpus = try await attachedCorpus(
        kit, handle, models: [.lsa(provider: HashFloatProvider(modelID: "test-miniLM-v1"))])
    try await corpus.indexContent(id: drawer.id, now: testSupportEstateInstant)
    try await kit.registerCorpus(corpus, for: handle)

    return (kit: kit, handle: handle, drawer: drawer)
}
