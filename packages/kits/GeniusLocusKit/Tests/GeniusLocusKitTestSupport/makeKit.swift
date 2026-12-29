import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SynapseKit
import GeniusLocusKit

public func makeKit(owner: String) async throws -> (GeniusLocusKit, EstateHandle, LocusKit.Estate, VectorStore) {
    let kit = GeniusLocusKit()
    let credentials = OwnerCredentials(ownerIdentifier: owner)
    let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    _ = try await LocusKit.Estate.create(storage: storage, owner: credentials, now: testSupportEstateInstant)
    let handle = try await kit.open(storage: storage, owner: credentials, now: testSupportEstateInstant)
    let estate = try await kit.estate(for: handle)
    let vectorStorage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    try await vectorStorage.open(schema: VectorStore.schemaDeclaration)
    let vectorStore = try VectorStore.shared(for: vectorStorage)
    await kit.registerVectorStore(vectorStore, for: handle)
    return (kit, handle, estate, vectorStore)
}
