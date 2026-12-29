// DreamingQueueTests.swift
//
// Tests enqueue-on-recall and frozen reads. A non-frozen external scored recall
// can enqueue a DreamingItem when ≥ 2 distinct drawers are surfaced; a frozen
// recall writes no traces and enqueues no dreaming work.
//
// The production path is `recall(_ handle:, _ request: GLKRecallRequest)` with
// `origin: .external` — this is what the ARIA v2 memory operations
// (moot_memory_search, moot_recall_precise, moot_recall_shaped) call. The legacy shim
// `recall(_ handle:, _ frame: RecallFrame)` always uses `.internal` origin and
// must NEVER enqueue dreaming items (B-10a anti-regression).
//
// Contract verified here:
//   1. Non-frozen external-origin scored recall surfacing ≥ 2 drawers enqueues exactly one
//      dreaming job on stream = "dreaming" with the surfaced drawer ids.
//   2. Internal-origin scored recall surfacing ≥ 2 drawers enqueues nothing (B-10a).
//      Also: the legacy shim `recall(_:_:frame:)` surfacing ≥ 2 drawers enqueues
//      nothing — it routes through origin: .internal (B-10a anti-regression test).
//   3. External-origin recall surfacing < 2 drawers enqueues nothing (guard fires).
//   4. Stream isolation: a dreaming job is NOT claimed by an encode or signals
//      drainer (the job is only consumable by a "dreaming" stream drainer).
//   5. Payload round-trip: the enqueued DreamingItem contains the surfaced
//      drawer ids (recallEventId is non-empty, drawerIds ≥ 2).
//   6. InMemory estate: the dreaming queue backend degrades gracefully —
//      the job is still enqueued into the transient in-memory backend.
//
// Cases 1-3 live in this file; cases 4-6 and the HLC order case in
// DreamingQueueTests+StreamAndPayload.swift; the frozen-handle cases in
// DreamingQueueTests+Frozen.swift. The shared fixtures (captureDrawers,
// externalRecallRequest, openDreamingQueue, dreamingCaptureNow) have their own
// files in this test module.

import Testing
import QueueKit
@testable import GeniusLocusKit

/// Build a GLKRecallRequest with internal origin (system processes: dreaming, signals,
/// recipes). Must NEVER enqueue dreaming items (B-10a).
private func internalRecallRequest(limit: Int = 50) -> GLKRecallRequest {
    GLKRecallRequest(
        frame: RecallFrame(
            filterChain: [.unconfirmed],
            hydrationLevel: .structured,
            limit: limit,
            ordering: .byEventTimeDesc
        ),
        mode: .locusOnly,
        scoring: .raw,
        limit: limit,
        fallback: .failClosed,
        origin: .internal
    )
}

/// A RecallFrame for the legacy shim (always internal-origin per B-10a).
private func legacyShimFrame(limit: Int = 50) -> RecallFrame {
    RecallFrame(
        filterChain: [.unconfirmed],
        hydrationLevel: .structured,
        limit: limit,
        ordering: .byEventTimeDesc
    )
}

// MARK: - Suite

@Suite(" — dreaming queue enqueue-on-recall")
struct DreamingQueueTests {

    // MARK: - 1. External-origin recall surfacing ≥ 2 drawers enqueues exactly one job

    @Test
    func externalOriginRecallSurfacingTwoOrMoreDrawersEnqueuesOneDreamingJob() async throws {
        let dir = tempEstateDir(prefix: "glk-dreaming")
        defer { cleanup(dir: dir) }

        let (kit, handle, storage) = try await openSQLiteEstate(at: dir, ownerIdentifier: "dreaming-queue-test-owner")

        // Capture 3 drawers so recall has content to surface.
        _ = try await captureDrawers(count: 3, kit: kit, handle: handle)

        let result = try await kit.recall(handle, externalRecallRequest(), now: dreamingCaptureNow.addingTimeInterval(3_600))
        #expect(result.drawers.count >= 2,
            "recall must surface ≥ 2 drawers for the dreaming guard to pass")

        // Inspect the per-estate queue sibling: exactly one dreaming job must be present.
        let queue = try await openDreamingQueue(storage: storage)
        let pendingCount = try await queue.pendingCount(stream: StreamID(rawValue: "dreaming"))
        #expect(pendingCount == 1,
            "exactly one dreaming job must be enqueued after one external-origin recall with ≥ 2 drawers")
    }

    // MARK: - 2. Internal-origin recall and legacy shim must NOT enqueue (B-10a anti-regression)

    @Test
    func internalOriginRecallSurfacingTwoOrMoreDrawersEnqueuesNothing() async throws {
        let dir = tempEstateDir(prefix: "glk-dreaming")
        defer { cleanup(dir: dir) }

        let (kit, handle, storage) = try await openSQLiteEstate(at: dir, ownerIdentifier: "dreaming-queue-test-owner")

        // Capture 3 drawers.
        _ = try await captureDrawers(count: 3, kit: kit, handle: handle)

        let result = try await kit.recall(handle, internalRecallRequest(), now: dreamingCaptureNow.addingTimeInterval(3_600))
        #expect(result.drawers.count >= 2,
            "precondition: ≥ 2 drawers must surface to confirm the guard would fire")

        let queue = try await openDreamingQueue(storage: storage)
        let pendingCount = try await queue.pendingCount(stream: StreamID(rawValue: "dreaming"))
        #expect(pendingCount == 0,
            "internal-origin recall must NEVER enqueue dreaming items (B-10a)")
    }

    @Test
    func legacyShimRecallSurfacingTwoOrMoreDrawersEnqueuesNothing() async throws {
        // The legacy shim recall(_ handle:, _ frame: RecallFrame) always uses
        // origin: .internal. Even if ≥ 2 drawers surface, no dreaming job must
        // be enqueued. This is the B-10a anti-regression test: the shim is NOT
        // the external ARIA boundary; the scored recall with origin: .external is.
        let dir = tempEstateDir(prefix: "glk-dreaming")
        defer { cleanup(dir: dir) }

        let (kit, handle, storage) = try await openSQLiteEstate(at: dir, ownerIdentifier: "dreaming-queue-test-owner")

        _ = try await captureDrawers(count: 3, kit: kit, handle: handle)

        let drawers = try await kit.recall(handle, legacyShimFrame(), now: dreamingCaptureNow.addingTimeInterval(3_600))
        #expect(drawers.count >= 2,
            "precondition: ≥ 2 drawers must surface to confirm the guard would fire")

        let queue = try await openDreamingQueue(storage: storage)
        let pendingCount = try await queue.pendingCount(stream: StreamID(rawValue: "dreaming"))
        #expect(pendingCount == 0,
            "legacy shim (origin: .internal) must NEVER enqueue dreaming items (B-10a anti-regression)")
    }

    // MARK: - 3. External-origin recall surfacing < 2 drawers → no job enqueued

    @Test
    func externalOriginRecallSurfacingFewerThanTwoDrawersEnqueuesNothing() async throws {
        let dir = tempEstateDir(prefix: "glk-dreaming")
        defer { cleanup(dir: dir) }

        let (kit, handle, storage) = try await openSQLiteEstate(at: dir, ownerIdentifier: "dreaming-queue-test-owner")

        // Capture exactly 1 drawer — the guard requires ≥ 2 distinct ids.
        _ = try await captureDrawers(count: 1, kit: kit, handle: handle)

        let result = try await kit.recall(handle, externalRecallRequest(), now: dreamingCaptureNow.addingTimeInterval(3_600))
        // Estate has exactly 1 drawer, so recall surfaces ≤ 1 row.
        #expect(result.drawers.count <= 1,
            "this estate has only one drawer — recall must surface ≤ 1")

        let queue = try await openDreamingQueue(storage: storage)
        let pendingCount = try await queue.pendingCount(stream: StreamID(rawValue: "dreaming"))
        #expect(pendingCount == 0,
            "no dreaming job must be enqueued when fewer than 2 drawers surface (guard fires)")
    }
}
