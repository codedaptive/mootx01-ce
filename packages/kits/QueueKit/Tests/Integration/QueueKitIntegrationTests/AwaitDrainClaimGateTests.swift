import Foundation
import QueueKit
import SubstrateTypes
import Testing
import QueueKitSharedTestSupport

private actor AwaitDrainClaimGate: QueueClaimGate {
    private var open = false

    func mayClaim() async -> Bool { open }
    func allow() { open = true }
}

private actor AwaitDrainCompletion {
    private(set) var finished = false
    func finish() { finished = true }
}

@Suite struct AwaitDrainClaimGateTests {
    @Test func closedGateKeepsAwaitDrainWaitingUntilJobIsReplied() async throws {
        let root = try makeQueueRoot()
        defer { try? FileManager.default.removeItem(at: root) }
        let gate = AwaitDrainClaimGate()
        let queue = try QueueKit(root: root, hlcGenerator: HLCGenerator(nodeID: 1), claimGate: gate)
        try await queue.send(job("job1", streamA, stamp(1, 0, 1)))

        #expect(try await queue.drain(limit: 1).isEmpty)
        let completion = AwaitDrainCompletion()
        let waiter = Task {
            do {
                try await queue.awaitDrain(pollInterval: .milliseconds(20), timeout: .seconds(60))
                await completion.finish()
            } catch {
                await completion.finish()
                throw error
            }
        }
        defer { waiter.cancel() }
        for _ in 0..<10 {
            try await Task.sleep(for: .milliseconds(20))
            #expect(await completion.finished == false)
        }

        await gate.allow()
        let claimed = try await queue.drain(limit: 1)
        try #require(claimed.count == 1)
        #expect(claimed[0].job.id == JobID(rawValue: "job1"))
        try await queue.reply(to: claimed[0].job.id, status: .done, artifacts: [])
        try await waiter.value
    }
}
