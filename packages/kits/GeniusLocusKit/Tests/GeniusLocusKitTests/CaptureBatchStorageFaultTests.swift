import Foundation
import Testing
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitTestSupport
@testable import GeniusLocusKit

@Suite("Batch capture storage failure")
struct CaptureBatchStorageFaultTests {
    @Test func captureBatchStorageFaultKeepsClass() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "batch-fault")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let cell = FaultCell(table: "nodes")
        let faulting = FaultingStorage(wrapping: storage, cell: cell)
        let handle = try await kit.open(storage: faulting, owner: owner, now: fixedReferenceTime)
        let frame = CaptureFrame(content: "batch fault", channel: .typed, room: "batch",
                                 latticeAnchor: .udc("000"), addedBy: "batch-fault", embeddingModelID: "test-model-v1")
        cell.arm(.transactionConflict(detail: "batch fault"))
        let error = await #expect(throws: VerbError.self) {
            try await kit.captureBatch(handle, [frame], now: fixedReferenceTime)
        }
        guard case let .underlyingStorageFailure(verb, errorClass, reason)? = error else {
            Issue.record("expected storage failure, got \(String(describing: error))")
            return
        }
        #expect(verb == "captureBatch")
        #expect(errorClass == .transactionConflict)
        #expect(reason == "transaction conflict: batch fault")
    }
}
