import AriaMCPTestSupport
import Foundation
import Testing
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP

@Suite struct ReadSnapshotBytesVectorTests {
    @Test func adminEstatesBytesMatchTheSharedVector() async throws {
        let vector = try ReadSnapshotVector.load().adminEstates
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "snapshot-vector-tests")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let state = try await EstateDatabaseClassifier.classify(storage: storage)
        guard case .new(let newDatabase) = state else { throw SnapshotNotANewEstateDatabase(state: state) }
        let params = EstateProvisionParams(
            estateName: vector.estateName, kind: .glk, zoomWindowLow: 1, zoomWindowHigh: 10,
            frameworkProfile: "KnowledgeWork", syncMode: .none, lifetime: .ephemeral)
        let handle = try await kit.provision(
            newDatabase: newDatabase, storage: storage, owner: owner, params: params, embeddingModels: [.deterministic], now: pinnedCaptureInstant)
        let snapshot = await HTTPServer.adminEstatesSnapshot(
            kit: kit, defaultEstate: handle, registeredEstates: [], estateHosts: [])
        #expect(snapshot.status == 200)
        let expected = vector.body.replacingOccurrences(of: vector.estateUUIDPlaceholder, with: handle.estateUUID.uuidString)
        #expect(snapshot.body == Data(expected.utf8))
        try await kit.close(handle)
    }

    @Test func latticeBytesMatchTheSharedVector() async throws {
        let vector = try ReadSnapshotVector.load().lattice
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "snapshot-vector-tests")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_700_000_000))
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Date(timeIntervalSince1970: 1_700_000_000))
        for (index, code) in vector.udcCodes.enumerated() {
            let frame = CaptureFrame(content: "vector drawer \(index)", channel: .typed, room: "snapshot-vector",
                latticeAnchor: LatticeAnchor(udcCode: code), addedBy: "test", embeddingModelID: "test-model-v1")
            _ = try await kit.capture(handle, frame, now: Date(timeIntervalSince1970: 1_700_000_000))
        }
        let snapshot = await HTTPServer.latticeSnapshot(kit: kit, estate: handle)
        #expect(snapshot.status == 200)
        #expect(snapshot.body == Data(vector.body.utf8))
        try await kit.close(handle)
    }
}
