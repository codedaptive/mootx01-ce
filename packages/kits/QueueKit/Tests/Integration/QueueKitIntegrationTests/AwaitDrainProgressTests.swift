import Testing
import Foundation
import SubstrateTypes
@testable import QueueKit
import QueueKitSharedTestSupport

@Suite("awaitDrain progress deadline")
final class AwaitDrainProgressTests {

    let root: URL

    init() throws {
        root = try makeQueueRoot()
    }

    deinit {
        try? FileManager.default.removeItem(at: root)
    }

    @Test func awaitDrainProgressResetsDeadline() async throws {
        let kit = try makeFilesystemKit(root: root)
        for tag in ["a", "b", "c", "d"] { try await kit.send(taggedJob(tag)) }

        let worker = Task {
            let batch = try await kit.drain(limit: 100_000)
            for pair in batch {
                try await Task.sleep(for: .milliseconds(600))
                try await kit.reply(
                    to: pair.job.id, status: .done, artifacts: [])
            }
        }

        try await kit.awaitDrain(
            pollInterval: .milliseconds(10), timeout: .seconds(2))
        try await worker.value
        #expect(try await kit.completed().count == 4)
    }
}
