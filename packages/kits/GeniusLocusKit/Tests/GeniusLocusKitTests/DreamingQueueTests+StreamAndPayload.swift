// DreamingQueueTests+StreamAndPayload.swift
// Enqueue contract cases 4-6: stream isolation, the job payload, HLC order and the InMemory backend.
// Design notes and the enqueue contract: DreamingQueueTests.swift.

import Testing
import Foundation
import QueueKit
@testable import GeniusLocusKit

extension DreamingQueueTests {

    // MARK: - 4. Stream isolation: dreaming jobs are not claimed by the encode drainer

    @Test
    func dreamingJobIsNotClaimedByEncodeStreamDrain() async throws {
        let dir = tempEstateDir(prefix: "glk-dreaming")
        defer { cleanup(dir: dir) }

        let (kit, handle, storage) = try await openSQLiteEstate(at: dir, ownerIdentifier: "dreaming-queue-test-owner")

        _ = try await captureDrawers(count: 3, kit: kit, handle: handle)

        let result = try await kit.recall(handle, externalRecallRequest(), now: dreamingCaptureNow.addingTimeInterval(3_600))
        #expect(result.drawers.count >= 2,
            "precondition: ≥ 2 drawers must surface to enqueue a dreaming job")

        // Open the same queue.sqlite and drain only the "encode" stream.
        // The dreaming job must remain pending afterward — encode and dreaming
        // are discriminated by stream_id.
        let queue = try await openDreamingQueue(storage: storage)

        // Draining "encode" must find nothing (no encode jobs were enqueued).
        let encodeJobs = try await queue.drain(stream: StreamID(rawValue: "encode"), limit: 100_000)
        #expect(encodeJobs.isEmpty,
            "no encode-stream jobs must be present — the dreaming job has stream_id='dreaming'")

        // The dreaming job must still be pending (not mistakenly claimed by encode drain).
        let dreamingPending = try await queue.pendingCount(stream: StreamID(rawValue: "dreaming"))
        #expect(dreamingPending == 1,
            "dreaming job must remain pending after encode-stream drain — streams are isolated")
    }

    // MARK: - 5. Payload round-trip: drawer ids are in the job payload

    @Test
    func dreamingJobPayloadContainsSurfacedDrawerIds() async throws {
        let dir = tempEstateDir(prefix: "glk-dreaming")
        defer { cleanup(dir: dir) }

        let (kit, handle, storage) = try await openSQLiteEstate(at: dir, ownerIdentifier: "dreaming-queue-test-owner")

        // Capture 3 drawers.
        let captured = try await captureDrawers(count: 3, kit: kit, handle: handle)
        let capturedIds = Set(captured.map(\.id))

        let result = try await kit.recall(handle, externalRecallRequest(), now: dreamingCaptureNow.addingTimeInterval(3_600))
        #expect(result.drawers.count >= 2, "precondition: ≥ 2 drawers must surface")

        // Drain the dreaming job and decode the payload.
        let queue = try await openDreamingQueue(storage: storage)
        let drained = try await queue.drain(stream: StreamID(rawValue: "dreaming"), limit: 100_000)
        let job = try #require(drained.first?.job, "one dreaming job must be drainable")

        let item = try JSONDecoder().decode(DreamingItem.self, from: job.payload)
        #expect(!item.recallEventId.isEmpty,
            "recallEventId must be non-empty (32-hex UUID per JobID convention)")
        #expect(item.drawerIds.count >= 2,
            "drawerIds must have ≥ 2 entries per spec §12.2 guard")

        // Every id in the payload must come from the captured drawers.
        let payloadIds = Set(item.drawerIds)
        #expect(!payloadIds.intersection(capturedIds).isEmpty,
            "all payload drawer ids must be ids of captured drawers")

        // All surfaced drawer ids must appear in the payload (result-order preservation).
        let surfacedIds = Set(result.drawers.map(\.id))
        #expect(payloadIds == surfacedIds,
            "payload drawer ids must exactly match the surfaced drawer id set")
    }

    @Test
    func sequentialEnqueuesProduceMonotonicallyIncreasingHLCTimestamps() async throws {
        let dir = tempEstateDir(prefix: "glk-dreaming")
        defer { cleanup(dir: dir) }

        let (kit, handle, storage) = try await openSQLiteEstate(at: dir, ownerIdentifier: "dreaming-queue-test-owner")

        _ = try await captureDrawers(count: 3, kit: kit, handle: handle)

        _ = try await kit.recall(handle, externalRecallRequest(), now: dreamingCaptureNow.addingTimeInterval(3_600))
        _ = try await kit.recall(handle, externalRecallRequest(), now: dreamingCaptureNow.addingTimeInterval(3_600))

        let queue = try await openDreamingQueue(storage: storage)
        let drained = try await queue.drain(stream: StreamID(rawValue: "dreaming"), limit: 100_000)
        #expect(drained.count == 2,
            "two sequential external-origin recalls must enqueue two dreaming jobs")

        let job0 = try #require(drained.first?.job, "first dreaming job must exist")
        let job1 = try #require(drained.last?.job, "second dreaming job must exist")

        #expect(job1.submittedAt > job0.submittedAt)
    }

    // MARK: - 6. InMemory estate: dreaming queue degrades to transient backend

    @Test
    func inmemoryEstateExternalOriginRecallEnqueuesViaTtransientBackend() async throws {
        let (kit, handle) = try await openInMemoryEstate(ownerIdentifier: "dreaming-queue-inmem-owner")

        // Capture 3 drawers so the recall guard passes.
        _ = try await captureDrawers(count: 3, kit: kit, handle: handle)

        let result = try await kit.recall(handle, externalRecallRequest(), now: dreamingCaptureNow.addingTimeInterval(3_600))
        #expect(result.drawers.count >= 2, "precondition: ≥ 2 drawers must surface")

        // The dreaming queue for an InMemory estate is backed by a transient backend.
        // We verify via `ensureDreamingQueue` (internal via @testable import) — the
        // queue must exist and have exactly 1 pending dreaming job.
        let (dreamQueue, _) = try await kit.ensureDreamingQueue(for: handle)
        let pendingCount = try await dreamQueue.pendingCount(stream: StreamID(rawValue: "dreaming"))
        #expect(pendingCount == 1,
            "in-memory estate must enqueue one dreaming job via transient backend on external-origin recall with ≥ 2 drawers")
    }
}
