// ConcurrentClaimFilesystemTests.swift
//
// Conformance C-4 (QUEUEKIT_SPEC § 7): concurrent drains never claim a job twice.

import Foundation
import QueueKit
import SubstrateTypes
import Testing
import QueueKitSharedTestSupport

@Suite("Concurrent claim (QUEUEKIT_SPEC C-4)")
final class ConcurrentClaimFilesystemTests {
    let root: URL

    init() throws {
        root = try makeQueueRoot()
    }

    deinit {
        try? FileManager.default.removeItem(at: root)
    }

    // MARK: - C-4 (blocking): Concurrent claim

    @Test func area4ConcurrentClaimFilesystem() async throws {
        let kit = try QueueKit(
            root: root,
            hlcGenerator: HLCGenerator(nodeID: 1))
        for i in 0..<100 {
            let job = Job(
                id: JobID(rawValue:
                    String(format: "%032x", i)),
                streamID: StreamID(rawValue: "c"),
                submittedAt: HLC(
                    physicalTime: Int64(i),
                    logicalCount: 0, nodeID: 1),
                priority: 50, payload: Data(),
                extensions: [:])
            try await kit.send(job)
        }

        // 10 concurrent drainers
        let drainerCount = 10
        let collected = AtomicArray<JobID>()
        await withTaskGroup(of: Void.self) { group in
            for _ in 0..<drainerCount {
                group.addTask {
                    do {
                        let claimed = try await kit.drain(limit: 100_000)
                        for c in claimed {
                            await collected.append(c.job.id)
                        }
                    } catch {
                        Issue.record("drain failed: \(error)")
                    }
                }
            }
            await group.waitForAll()
        }
        let all = await collected.snapshot()
        #expect(all.count == 100,
            "expected 100 claimed, got \(all.count)")
        #expect(Set(all).count == all.count,
            "C-4 BLOCKING: duplicate claim detected")
    }
}
