import Foundation
import QueueKit
import QueueKitSharedTestSupport
import SubstrateTypes
import Testing

private actor TestClaimGate: QueueClaimGate {
    private var open = false
    private(set) var calls = 0

    func mayClaim() async -> Bool {
        calls += 1
        return open
    }

    func allow() { open = true }
}

private actor ReceivedJobs {
    private(set) var ids: [String] = []
    func append(_ id: String) { ids.append(id) }
}

enum BackendKind: String, CaseIterable {
    case filesystem, persistence
}

@Suite struct ClaimGateWatchTests {
    @Test(arguments: BackendKind.allCases)
    func watchRetriesRefusedClaimsWithoutStoreEvent(kind: BackendKind) async throws {
        let gate = TestClaimGate()
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent("queuekit-gate-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: root) }

        let backend: any QueueBackend
        switch kind {
        case .filesystem:
            backend = try FilesystemBackend(
                root: root, hlcGenerator: HLCGenerator(nodeID: 1), claimGate: gate)
        case .persistence:
            backend = try await makeInMemoryPersistenceKitBackend(claimGate: gate)
        }

        let expected = ["job1", "job2", "job3"]
        for (index, id) in expected.enumerated() {
            try await backend.write(job(id, streamA, stamp(Int64(index + 1), 0, 1)))
        }
        let received = ReceivedJobs()
        let watcher = Task {
            try await backend.watch { job, _ in await received.append(job.id.rawValue) }
        }
        defer { watcher.cancel() }

        let clock = ContinuousClock()
        let gateDeadline = clock.now + .seconds(5)
        while await gate.calls < 2 && clock.now < gateDeadline {
            try await Task.sleep(for: .milliseconds(20))
        }
        #expect(await gate.calls >= 2)
        #expect(await received.ids.isEmpty)
        #expect(try await backend.pendingCount() == 3)
        await gate.allow()
        let receiveDeadline = clock.now + .seconds(5)
        while await received.ids.count < 3 && clock.now < receiveDeadline {
            try await Task.sleep(for: .milliseconds(20))
        }
        #expect(await received.ids == expected)
    }
}
