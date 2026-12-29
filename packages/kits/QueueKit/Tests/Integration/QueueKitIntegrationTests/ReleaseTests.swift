import Testing
import Foundation
import SubstrateTypes
import QueueKit
import QueueKitSharedTestSupport

@Suite("QueueKit.release (QUEUEKIT_SPEC B-12)")
struct ReleaseTests {

    @Test("Release refuses jobs already released or completed", arguments: ["filesystem", "persistence"], ["released", "done"])
    func releaseRefusesReleasedOrCompleted(backend: String, state: String) async throws {
        let root = try makeQueueRoot()
        defer { try? FileManager.default.removeItem(at: root) }
        let kit: QueueKit
        if backend == "filesystem" {
            kit = try QueueKit(root: root, hlcGenerator: HLCGenerator(nodeID: 1))
        } else {
            kit = QueueKit(backend: try await makeInMemoryPersistenceKitBackend())
        }
        try await kit.send(gateJob("j1", releaseStream, 100))
        try await kit.send(gateJob("j2", releaseStream, 200))
        let held = try #require(try await kit.drain(limit: 1).first)
        if state == "released" {
            try await kit.release(held.job.id, session: held.sessionID)
        } else {
            try await kit.backend.complete(held.job.id, status: .done, artifacts: [])
        }
        let expectedPending = state == "released" ? 2 : 1
        let expectedCompleted = state == "released" ? [String]() : ["j1"]
        #expect(try await kit.pendingCount() == expectedPending)
        #expect(try await kit.inFlight().isEmpty)
        #expect(try await kit.backend.completed(streamID: nil).map(\.id.rawValue) == expectedCompleted)

        let error = await #expect(throws: QueueError.self) {
            try await kit.release(held.job.id, session: held.sessionID)
        }
        #expect(error.map { isJobNotFound($0, "j1") } == true)
        #expect(try await kit.pendingCount() == expectedPending)
        #expect(try await kit.inFlight().isEmpty)
        #expect(try await kit.backend.completed(streamID: nil).map(\.id.rawValue) == expectedCompleted)
    }

    @Test("FS: release moves the claimed file back to new/ without a signal")
    func filesystemReleaseReturnsJobToNew() async throws {
        let root = try makeQueueRoot()
        defer { try? FileManager.default.removeItem(at: root) }
        let kit = try QueueKit(root: root, hlcGenerator: HLCGenerator(nodeID: 1))
        try await kit.send(gateJob("j1", releaseStream, 100))
        try await kit.send(gateJob("j2", releaseStream, 200))
        let held = try #require(try await kit.drain(limit: 1).first)

        try await kit.release(held.job.id, session: held.sessionID)

        #expect(try await kit.backend.pendingCount() == 2)
        #expect(try await kit.backend.inFlight().isEmpty)
        let done = try FileManager.default.contentsOfDirectory(
            atPath: root.appendingPathComponent("done").path)
        #expect(!done.contains { $0.hasSuffix(".signal") })
        #expect(try await kit.drain(limit: 10).map { $0.job.id.rawValue } == ["j1", "j2"])
    }

    @Test("FS: releasing an id with no claimed file is jobNotFound")
    func filesystemReleaseUnclaimedID() async throws {
        let root = try makeQueueRoot()
        defer { try? FileManager.default.removeItem(at: root) }
        let kit = try QueueKit(root: root, hlcGenerator: HLCGenerator(nodeID: 1))
        try await kit.send(gateJob("j1", releaseStream, 100))

        let error = await #expect(throws: QueueError.self) {
            try await kit.release(JobID(rawValue: "j1"), session: SessionID.mint())
        }
        #expect(error.map { isJobNotFound($0, "j1") } == true)
        #expect(try await kit.backend.pendingCount() == 1)
    }
}
