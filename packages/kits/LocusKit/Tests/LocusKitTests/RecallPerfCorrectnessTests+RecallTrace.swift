// RecallPerfCorrectnessTests+RecallTrace.swift
//
// The recall-trace part of RecallPerfCorrectnessTests: the trace bounds, the traceLimit opt-in and
// pruneRecallTraces. One behaviour (the recall trace), so the file stays whole past 150 lines.

import Testing
import Foundation
@testable import LocusKit

extension RecallPerfCorrectnessTests {

    // MARK: - Bounded trace (≤ cap rows per recall session)

    /// A recall over an N-drawer estate must write at most
    /// `recallCandidateCap` (256) trace rows for that session.
    /// Trace rows are written for the bounded result set, not for every row in the
    /// filtered set.
    ///
    /// The estate here has `Estate.recallCandidateCap` + 40 = 296 drawers
    /// (above the cap). The trace must not exceed the cap, so only the bounded
    /// result set is traced.
    @Test("recall over N>cap drawers writes ≤ cap trace rows (batched, bounded)")
    func boundedTraceUnderCap() async throws {
        let (estate, url) = try await makeSQLiteEstate()

        let cap = Estate.recallCandidateCap
        let estateSize = cap + 40     // 296 drawers — above the 256 cap

        _ = try await captureN(estateSize, into: estate)

        // Single recall with `.currentlyBelieve` and `.unconfirmed`; the latter
        // skips the confirmation gate.
        // traceLimit = cap: opt in to trace writes and verify the cap is honoured.
        let frame = RecallFrame(
            filterChain: [.currentlyBelieve, .unconfirmed],
            hydrationLevel: .bitmapOnly,   // no re-hydration needed for this test
            traceLimit: cap
        )
        let now = Date()
        let stream = await estate.recall(frame, now: now)
        // Drain the stream so all trace rows are written.
        for await _ in stream { }

        // Count trace rows filed in this session by querying store.recallTraceSince.
        // Use a timestamp just before the recall to scope to this session only.
        let traces = try await estate.store.recallTraceSince(
            now.addingTimeInterval(-1.0)
        )

        // The bounded scan produces at most `cap` rows; the trace must reflect that.
        #expect(traces.count <= cap,
                "trace row count \(traces.count) exceeds cap \(cap)")
        // Sanity: at least 1 trace row (the estate is non-empty).
        #expect(!traces.isEmpty, "expected at least one trace row for a non-empty recall")
    }

    // MARK: - Limit-bounded trace — trace only up to frame.limit rows

    /// When `frame.limit` is set, the recall trace is bounded to
    /// `frame.limit` rows rather than the full candidate cap (256). This
    /// eliminates over-recording for typical queries: a 20-result query over
    /// a 256-candidate scan should not write 256 trace rows.
    ///
    /// The reward sweep (NEURONKIT_SPEC § 9 C-15) cares about what is actually
    /// returned to the caller, not about the full candidate pool.
    @Test("recall with explicit limit traces only frame.limit rows (not full cap)")
    func limitBoundsTraceCount() async throws {
        let (estate, url) = try await makeSQLiteEstate()

        // Insert more drawers than the limit so the trace would over-write
        // if limit-bounding were not applied.
        let estateSize = 60   // well above the limit we'll set
        _ = try await captureN(estateSize, into: estate)

        let requestedLimit = 10
        // traceLimit = requestedLimit: opt in to trace writes bounded to the
        // caller's requested result count (the reward sweep cares about what
        // was returned, not the full candidate set).
        let frame = RecallFrame(
            filterChain: [.currentlyBelieve, .unconfirmed],
            hydrationLevel: .bitmapOnly,
            limit: requestedLimit,
            ordering: .byEventTimeAsc,
            traceLimit: requestedLimit
        )
        let now = Date()
        let stream = await estate.recall(frame, now: now)
        for await _ in stream { }   // drain

        let traces = try await estate.store.recallTraceSince(
            now.addingTimeInterval(-1.0)
        )

        // The trace must be bounded to the requested limit, not the cap (256)
        // or the estate size (60).
        #expect(traces.count <= requestedLimit,
                "trace count \(traces.count) must be ≤ frame.limit \(requestedLimit)")
        #expect(!traces.isEmpty, "expected at least one trace row")
    }

    // MARK: - traceLimit nil writes ZERO trace rows

    /// When traceLimit is nil (the default), recall must write NO trace rows.
    /// Internal scans, VaultBridge scans, and any recall outside the reward
    /// cycle must not silently accumulate trace rows.
    @Test("recall with traceLimit nil writes ZERO trace rows")
    func traceLimitNilWritesZeroRows() async throws {
        let (estate, url) = try await makeSQLiteEstate()

        _ = try await captureN(10, into: estate)

        // traceLimit is nil by default — no trace rows written.
        let frame = RecallFrame(
            filterChain: [.currentlyBelieve, .unconfirmed],
            hydrationLevel: .bitmapOnly
        )
        let now = Date()
        let stream = await estate.recall(frame, now: now)
        for await _ in stream { }   // drain fully

        let traces = try await estate.store.recallTraceSince(
            now.addingTimeInterval(-1.0)
        )
        #expect(traces.isEmpty, "traceLimit nil must write ZERO trace rows; got \(traces.count)")
    }

    // MARK: - traceLimit 5 writes ≤ 5 trace rows

    /// When traceLimit is 5, recall must write at most 5 trace rows even
    /// when more rows were surfaced.
    @Test("recall with traceLimit 5 writes ≤ 5 trace rows")
    func traceLimitFiveWritesAtMostFiveRows() async throws {
        let (estate, url) = try await makeSQLiteEstate()

        let estateSize = 20    // more than the traceLimit
        _ = try await captureN(estateSize, into: estate)

        let traceLimit = 5
        let frame = RecallFrame(
            filterChain: [.currentlyBelieve, .unconfirmed],
            hydrationLevel: .bitmapOnly,
            traceLimit: traceLimit
        )
        let now = Date()
        let stream = await estate.recall(frame, now: now)
        for await _ in stream { }   // drain fully

        let traces = try await estate.store.recallTraceSince(
            now.addingTimeInterval(-1.0)
        )
        #expect(traces.count <= traceLimit,
                "traceLimit 5: expected ≤ \(traceLimit) trace rows, got \(traces.count)")
        #expect(!traces.isEmpty, "expected at least 1 trace row with traceLimit 5")
    }

    // MARK: - pruneRecallTraces deletes old, keeps new

    /// pruneRecallTraces(olderThan:) must delete rows older than the cutoff
    /// and leave rows at or after the cutoff intact.
    @Test("pruneRecallTraces deletes old rows, keeps new rows")
    func pruneDeletesOldKeepsNew() async throws {
        let (estate, url) = try await makeSQLiteEstate()

        _ = try await captureN(10, into: estate)

        let pastNow = Date(timeIntervalSince1970: 1_000_000)   // a fixed "old" time
        // Insert two trace rows directly into the store: one before the cutoff, one after.
        let oldTrace = RecallTraceItem(
            target: "drawer-old",
            recalledAt: pastNow,
            score: nil,
            operationalBitmap: 0
        )
        let newTrace = RecallTraceItem(
            target: "drawer-new",
            recalledAt: pastNow.addingTimeInterval(200),
            score: nil,
            operationalBitmap: 0
        )
        try await estate.store.insertRecallTraces([oldTrace, newTrace], now: TestInstant.now)

        // Cutoff between the two rows.
        let cutoff = pastNow.addingTimeInterval(100)
        let deleted = try await estate.pruneRecallTraces(olderThan: cutoff)

        #expect(deleted == 1, "expected 1 row deleted (the old one), got \(deleted)")

        // Verify the new row survived.
        let remaining = try await estate.store.recallTraceSince(
            pastNow.addingTimeInterval(-1)
        )
        #expect(remaining.count == 1, "expected 1 trace row to survive prune")
        #expect(remaining.first?.target == "drawer-new",
                "the surviving row must be the new one")
    }
}
