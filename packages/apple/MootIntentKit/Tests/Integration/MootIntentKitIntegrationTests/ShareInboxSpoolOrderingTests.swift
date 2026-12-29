import Testing
import Foundation
@testable import MootIntentCore
import SubstrateTypes
import QueueKit

// MARK: - ShareInboxSpool ordering tests
//
// The stamps enqueue gives shares, read back through a real QueueKit maildir
// in a temp directory: ordering within one millisecond, across a reopen with
// the clock stepped back, and a seed read that fails.

@Suite("ShareInboxSpool — enqueue stamps order shares in a real maildir")
struct ShareInboxSpoolOrderingTests {

    private func makeTempSpool() throws -> ShareInboxSpool {
        let dir = FileManager.default.temporaryDirectory
            .appendingPathComponent("spool-tests-\(UUID().uuidString)", isDirectory: true)
        return try ShareInboxSpool(directory: dir)
    }

    @Test("shares enqueued in the same millisecond have increasing stamps in enqueue order")
    func sameMillisecondEnqueuesAreOrdered() async throws {
        let spool = try makeTempSpool()
        try await spool.enqueue(.init(text: "first"), now: 1_000)
        try await spool.enqueue(.init(text: "second"), now: 1_000)

        let backend = try FilesystemBackend(root: spool.directory, hlcGenerator: HLCGenerator(nodeID: 0))
        let claimed = try await backend.drainAvailable(limit: 10)
        try #require(claimed.count == 2)
        let first = claimed[0].job
        let second = claimed[1].job
        #expect(first.submittedAt == HLC(physicalTime: 1_000, logicalCount: 0, nodeID: 0))
        #expect(first.submittedAt != second.submittedAt)
        #expect(first.submittedAt < second.submittedAt)
        #expect(second.submittedAt.physicalTime == 1_000)
        #expect(try JSONDecoder().decode(CaptureSink.SharedItem.self, from: first.payload).text == "first")
        #expect(try JSONDecoder().decode(CaptureSink.SharedItem.self, from: second.payload).text == "second")
    }

    @Test("a reopened spool orders a share after pending shares when the clock steps back")
    func reopenedSpoolOrdersAfterClockStepBack() async throws {
        let firstSpool = try makeTempSpool()
        try await firstSpool.enqueue(.init(text: "before reopen"), now: 5_000)
        let reopened = try ShareInboxSpool(directory: firstSpool.directory)
        try await reopened.enqueue(.init(text: "after reopen"), now: 1_000)

        let backend = try FilesystemBackend(root: reopened.directory, hlcGenerator: HLCGenerator(nodeID: 0))
        let claimed = try await backend.drainAvailable(limit: 10)
        try #require(claimed.count == 2)
        #expect(claimed[0].job.submittedAt == HLC(physicalTime: 5_000, logicalCount: 0, nodeID: 0))
        #expect(claimed[1].job.submittedAt > HLC(physicalTime: 5_000, logicalCount: 0, nodeID: 0))
        #expect(try JSONDecoder().decode(CaptureSink.SharedItem.self, from: claimed[0].job.payload).text == "before reopen")
        #expect(try JSONDecoder().decode(CaptureSink.SharedItem.self, from: claimed[1].job.payload).text == "after reopen")
    }

    @Test("a failed seed read leaves the spool and clock unchanged")
    func seedReadFailureDoesNotSpoolOrAdvanceClock() async throws {
        let spool = try makeTempSpool()
        let before = spool.clock.current
        let newDirectory = spool.directory.appendingPathComponent("new", isDirectory: true)
        defer {
            try? FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: newDirectory.path)
        }
        try FileManager.default.setAttributes([.posixPermissions: 0o300], ofItemAtPath: newDirectory.path)

        do {
            try await spool.enqueue(.init(text: "unreadable seed"), now: 1_000)
            Issue.record("Expected the seed read to fail")
        } catch QueueError.backendUnavailable {
        } catch {
            Issue.record("Unexpected error: \(error)")
        }
        #expect(spool.clock.current == before)
        try FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: newDirectory.path)
        let backend = try FilesystemBackend(root: spool.directory, hlcGenerator: HLCGenerator(nodeID: 0))
        #expect(try await backend.drainAvailable(limit: 10).isEmpty, "the refused share is not spooled")
    }
}
