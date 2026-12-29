import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
@testable import QueueKit
import QueueKitSharedTestSupport

private func makeReleaseKit() async throws -> QueueKit {
    let kit = QueueKit(backend: try await makeInMemoryPersistenceKitBackend())
    try await kit.send(gateJob("j1", releaseStream, 100))
    try await kit.send(gateJob("j2", releaseStream, 200))
    try await kit.send(gateJob("j3", releaseStream, 300))
    return kit
}

enum ReleaseRefusal: String, CaseIterable, Sendable {
    case wrongSession, neverClaimed, unknownID
}

@Suite("QueueKit.release (QUEUEKIT_SPEC B-12)")
struct ReleaseTests {

    @Test("PK: the holder's release returns the job to new, re-claimed in its original order")
    func persistenceKitReleaseReturnsJobToNew() async throws {
        let kit = try await makeReleaseKit()
        let held = try #require(try await kit.drain(limit: 1).first)
        #expect(held.job.id.rawValue == "j1")

        try await kit.release(held.job.id, session: held.sessionID)

        #expect(try await kit.backend.pendingCount() == 3)
        #expect(try await kit.backend.inFlight().isEmpty)
        let again = try await kit.drain(limit: 10)
        #expect(again.map { $0.job.id.rawValue } == ["j1", "j2", "j3"])
        #expect(again.first?.job.streamID == releaseStream)
        #expect(again.first?.job.submittedAt == HLC(physicalTime: 100, logicalCount: 0, nodeID: 1))
        #expect(try await kit.backend.completed(streamID: nil).isEmpty)
    }

    @Test("PK: a release by a non-holder is refused and changes nothing", arguments: ReleaseRefusal.allCases)
    func persistenceKitReleaseRefused(refusal: ReleaseRefusal) async throws {
        let kit = try await makeReleaseKit()
        _ = try await kit.drain(limit: 1)
        let (id, session): (String, SessionID) = switch refusal {
        case .wrongSession: ("j1", SessionID.mint())
        case .neverClaimed: ("j2", SessionID.mint())
        case .unknownID: ("nope", SessionID.mint())
        }

        let error = await #expect(throws: QueueError.self) {
            try await kit.release(JobID(rawValue: id), session: session)
        }
        #expect(error.map { isJobNotFound($0, id) } == true)

        #expect(try await kit.backend.inFlight().map(\.id.rawValue) == ["j1"])
        #expect(try await kit.backend.pendingCount() == 2)
    }

    @Test("PK: a checkpoint committed before release is read back after the re-claim")
    func releaseAndResumeReadsCheckpoint() async throws {
        let kit = try await makeReleaseKit()
        let store = try QueueCheckpointStore(queue: kit)
        let held = try #require(try await kit.drain(limit: 1).first)
        let progress = Data([0x00, 0x7F, 0xFF, 0x2A])

        #expect(try await store.commit(
            [QueueCheckpointWrite(id: held.job.id, stream: releaseStream, payload: progress)],
            stamp: HLC(physicalTime: 150, logicalCount: 0, nodeID: 1)))
        try await kit.release(held.job.id, session: held.sessionID)

        let again = try #require(try await kit.drain(limit: 1).first)
        #expect(again.job.id.rawValue == "j1")
        #expect(try await store.read(id: again.job.id, stream: releaseStream) == progress)
    }
}
