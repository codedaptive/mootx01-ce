import Foundation
import LocusKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory

enum PalaceLegacyShapeSupport {
    static func openEstate() async throws -> (GeniusLocusKit, EstateHandle, InMemoryStorage) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "legacy-triple-id-reimport-tests")
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_767_225_600))
        let handle = try await kit.open(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_767_225_600))
        return (kit, handle, storage)
    }

    static func updateFact(
        storage: InMemoryStorage, id: String, values: [String: TypedValue]
    ) async throws {
        _ = try await storage.rowStore.update(
            table: "kg_facts", values: values,
            where: .eq(Column(table: "kg_facts", name: "id"), .text(id)))
    }

    static func reshapeToPreKH(
        kit: GeniusLocusKit, handle: EstateHandle, storage: InMemoryStorage
    ) async throws {
        for fact in try await kit.recallKGFacts(handle) {
            let anchor = fact.foreignSourceKey.isEmpty ? fact.foreignRecordID : fact.foreignSourceKey
            if anchor.isEmpty { continue }
            try await updateFact(storage: storage, id: fact.id, values: [
                "sourceDrawerID": .text(anchor),
                "foreignSourceKey": .text(""),
                "foreignRecordID": .text(""),
            ])
        }
    }
}
