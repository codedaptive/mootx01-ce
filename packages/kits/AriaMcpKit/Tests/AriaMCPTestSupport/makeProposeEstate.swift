import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
@testable import SynapseKit

// Pin fixture filing independently of wall-clock dispatch and trace reads.
private let fixtureCaptureInstant = Date(timeIntervalSince1970: 1_700_000_000)

/// A three-memory estate. The contents are "Harbor office opening time is
/// 08:00.", "...09:00." and "...10:00.": each pair disagrees on one value, so the
/// hunt finds one value-divergence candidate per pair. The three share one engram,
/// which makes every pair proximate. The vector-store wiring is the one that
/// `huntIncludesOlderEvidence` uses in AriaV2ContradictionsTests.
package func makeProposeEstate(owner ownerID: String) async throws -> (GeniusLocusKit, EstateHandle) {
    let kit = GeniusLocusKit()
    let owner = OwnerCredentials(ownerIdentifier: ownerID)
    let storage = InMemoryStorage(configuration: EstateConfiguration(
        estateID: UUID(), backend: .inMemory))
    _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixtureCaptureInstant)
    let handle = try await kit.open(
        storage: storage, owner: owner,
        identityKeyStore: InMemoryEstateIdentityKeyStore(), now: fixtureCaptureInstant)
    let vectorStorage = InMemoryStorage(configuration: EstateConfiguration(
        estateID: UUID(), backend: .inMemory))
    try await vectorStorage.open(schema: VectorStore.schemaDeclaration)
    let vectors = VectorStore(storage: vectorStorage)
    await kit.registerVectorStore(vectors, for: handle)
    let shared = Fingerprint256(block0: 0, block1: 0, block2: 0, block3: 0)
    for hour in ["08", "09", "10"] {
        let drawer = try await kit.capture(handle, CaptureFrame(
            content: "Harbor office opening time is \(hour):00.",
            channel: .typed,
            room: "Qualification",
            latticeAnchor: LatticeAnchor(udcCode: "004"),
            addedBy: "propose-tests",
            embeddingModelID: "minilm-v6"), now: fixtureCaptureInstant)
        try await vectors.addVector(
            itemID: drawer.id, engram: shared,
            modelID: "minilm-v6", modelVersion: "1.0",
            filedAt: Date(timeIntervalSince1970: 1_700_000_000))
    }
    return (kit, handle)
}
