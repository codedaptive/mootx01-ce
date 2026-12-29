import Foundation
import Testing
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

// Shared setup for the SubjectBackfillWaitTests suite: the counting producer, the sweep instant, the
// estate opener and the one-row debt seeder.

actor CountingSubjectProducer: SubjectProducer {
    nonisolated let pipelineVersion = "wait-v1"
    private var calls = 0
    private let answer: Result<String, SubjectProducerError>

    init(_ answer: Result<String, SubjectProducerError>) {
        self.answer = answer
    }

    func subject(forContent content: String) async throws -> String {
        calls += 1
        return try answer.get()
    }

    func callCount() -> Int { calls }
}

extension SubjectBackfillWaitTests {
    static let now = Date(timeIntervalSince1970: 1_700_000_001)

    func openEstate() async throws -> (GeniusLocusKit, EstateHandle, LocusKit.Estate, InMemoryStorage, OwnerCredentials) {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let creds = OwnerCredentials(ownerIdentifier: "backfill-wait")
        _ = try await LocusKit.Estate.create(storage: storage, owner: creds, now: Self.now)
        let handle = try await kit.open(storage: storage, owner: creds, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Self.now.addingTimeInterval(-1))
        return (kit, handle, try await kit.estate(for: handle), storage, creds)
    }

    func seedDebt(_ kit: GeniusLocusKit, _ handle: EstateHandle) async throws {
        let frame = CaptureFrame(
            content: "A debt row awaiting a subject.", channel: .typed,
            room: "backfill-tests", latticeAnchor: LatticeAnchor(udcCode: "000"),
            addedBy: "subject-backfill-tests", embeddingModelID: "test-model-v1")
        _ = try await kit.capture(handle, frame, now: Self.now.addingTimeInterval(-1))
    }
}
