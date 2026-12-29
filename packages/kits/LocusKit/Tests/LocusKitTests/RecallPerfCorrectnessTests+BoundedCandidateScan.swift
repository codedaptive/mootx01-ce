// RecallPerfCorrectnessTests+BoundedCandidateScan.swift
//
// The candidate-cap part of RecallPerfCorrectnessTests: the bounded scan keeps the newest rows, does
// not under-produce, and honours an explicit limit.

import Testing
import Foundation
@testable import LocusKit

extension RecallPerfCorrectnessTests {

    // MARK: - Bounded candidate scan — NEWEST 256 IDs returned

    /// A recall on a >256-drawer SQLite estate must return the NEWEST
    /// `recallCandidateCap` (256) drawers, not the oldest.
    ///
    /// The bounded scan reads newest-first by (eventTime DESC, content DESC,
    /// id DESC), so a Director-style caller (limit = nil → scanBound = 256)
    /// always sees the most recent content. An oldest-first scan would leave
    /// every drawer after the 256th-oldest invisible to Director-path callers.
    ///
    /// The estate holds `cap + 1` drawers. The old drawers are filed in one
    /// batch with per-frame event times; the separately captured sentinel has
    /// a strictly later eventTime. It must be inside the 256-row window and
    /// the window must hold exactly `cap` rows.
    @Test("recall on >256-drawer estate returns NEWEST cap rows, not oldest")
    func boundedCandidateReturnsNewestDrawers() async throws {
        let (estate, url) = try await makeSQLiteEstate()

        let cap = Estate.recallCandidateCap

        // File `cap` old drawers in one batch with per-frame event times,
        // then capture the sentinel strictly after the batch's last event.
        // Content and id tie-breaks cannot change which drawer is newest.
        _ = try await captureBatchN(cap, into: estate, room: "old")
        let newSentinel = try await estate.capture(CaptureFrame(
            content: "sentinel-newest",
            channel: .typed,
            room: "new",
            latticeAnchor: LatticeAnchor(udcCode: "004"),
            addedBy: "agent",
            embeddingModelID: "minilm-v6"
        ), now: Date(timeIntervalSince1970: 1_700_000_000 + Double(cap)))

        // estate has cap+1 drawers; Director-path scan_bound = max(0, 256) = cap.
        // The DESC-ordered bounded scan must include the sentinel (newest) and
        // exclude at least one of the old batch.

        let frame = RecallFrame(
            filterChain: [.currentlyBelieve, .unconfirmed],
            hydrationLevel: .bitmapOnly,
            limit: nil
        )
        let stream = await estate.recall(frame, now: TestInstant.now)
        var recalledIds: [String] = []
        for await page in stream { recalledIds.append(contentsOf: page.rows.map(\.id)) }

        // Exactly cap rows returned (256 of 257 total).
        #expect(recalledIds.count == cap,
                "expected exactly cap=\(cap) rows from \(cap+1)-drawer estate; got \(recalledIds.count)")

        // The newest drawer (sentinel) must be in the result window.
        let recalledSet = Set(recalledIds)
        #expect(recalledSet.contains(newSentinel.id),
                "newest sentinel drawer must be within the \(cap)-row newest-first window")
    }

    // MARK: - Correctness: identical results for recalls within cap

    /// When the estate is smaller than the cap, recall must return all rows —
    /// the cap must not under-produce on small estates.
    @Test("recall on <256-drawer estate returns all rows (cap does not under-produce)")
    func capDoesNotUnderProduceOnSmallEstate() async throws {
        let (estate, url) = try await makeSQLiteEstate()

        let count = 10    // well below the cap
        _ = try await captureN(count, into: estate)

        let frame = RecallFrame(
            filterChain: [.currentlyBelieve, .unconfirmed],
            hydrationLevel: .bitmapOnly
        )
        let stream = await estate.recall(frame, now: TestInstant.now)
        var rows: [Drawer] = []
        for await page in stream { rows.append(contentsOf: page.rows) }

        #expect(rows.count == count,
                "small estate must return all \(count) rows; got \(rows.count)")
    }

    // MARK: - Cap honors explicit large limit (VaultBridge)

    /// A recall with limit 10_000_000 on a 300-drawer estate must return all
    /// 300 drawers. A cap of 256 would silently truncate drawer #257 onward, causing
    /// VaultBridge import classification to miss existing drawers.
    @Test("recall with limit 10_000_000 on 300-drawer estate returns all 300")
    func largeLimitReturnsAllDrawers() async throws {
        let (estate, url) = try await makeSQLiteEstate()

        let count = 300    // above Estate.recallCandidateCap (256)
        _ = try await captureBatchN(count, into: estate)

        // Full-estate scan intent — same limit as VaultBridge uses.
        let frame = RecallFrame(
            filterChain: [.currentlyBelieve, .unconfirmed],
            hydrationLevel: .structured,
            limit: 10_000_000
        )
        let stream = await estate.recall(frame, now: TestInstant.now)
        var rows: [Drawer] = []
        for await page in stream { rows.append(contentsOf: page.rows) }

        #expect(rows.count == count,
                "limit 10_000_000 must return all \(count) drawers; got \(rows.count)")
    }

    /// A recall with limit 20 on a 300-drawer estate returns at most the
    /// 256-row candidate cap. The limit does not lower the scan bound.
    @Test("recall with limit 20 on 300-drawer estate stays bounded")
    func smallLimitRemainsSmall() async throws {
        let (estate, url) = try await makeSQLiteEstate()

        let count = 300
        _ = try await captureBatchN(count, into: estate)

        let limit = 20
        let frame = RecallFrame(
            filterChain: [.currentlyBelieve, .unconfirmed],
            hydrationLevel: .structured,
            limit: limit
        )
        let stream = await estate.recall(frame, now: TestInstant.now)
        var rows: [Drawer] = []
        for await page in stream { rows.append(contentsOf: page.rows) }

        // Stream returns all candidates (up to scanBound = max(20, 256) = 256),
        // but the RecallStream page size limits page reads. Because the caller
        // iterates all pages, they receive all candidates up to scanBound = 256.
        // The key check: they do NOT get all 300.
        #expect(rows.count <= Estate.recallCandidateCap,
                "limit 20 on 300-drawer estate must not exceed cap \(Estate.recallCandidateCap); got \(rows.count)")
    }
}
