// RecallPerfCorrectnessTests+DeterministicTieBreak.swift
//
// The tie-break part of RecallPerfCorrectnessTests: tied event times sort the same way every time.

import Testing
import Foundation
@testable import LocusKit

extension RecallPerfCorrectnessTests {

    // MARK: - Deterministic tie-break tests
    //
    // These tests verify that the (eventTime DESC, content DESC, id DESC)
    // compound sort key produces a stable total order even when drawers share
    // an eventTime. Two consecutive bounded recall scans over a dataset that
    // may hold tied timestamps must return identical ordering, and the
    // newest-first recall must be the exact reverse of the ASC corpus scan.
    // A sort on the timestamp alone leaves tied rows in whatever order storage
    // returns them; content and then id break the tie. id is the declared TEXT
    // primary key, so the tie-break is the same on SQLite, PostgreSQL and
    // InMemory (a SQLite rowid would not exist on PostgreSQL).
    //
    // The drawers share a fixed capture instant and are read through
    // Estate.recall, exercising the storage sort path with guaranteed ties.

    /// Two bounded newest-first scans over drawers with tied eventTime must
    /// return the same content order both times.
    @Test("bounded-DESC over tied eventTime returns same order on repeated scans (determinism)")
    func boundedDescDeterministic() async throws {
        let (estate, url) = try await makeSQLiteEstate(owner: "det-owner")

        // A shared caller instant forces all timestamps to tie, so content
        // and id must decide the order through the real storage sort path.
        let contents = ["alpha", "beta", "gamma", "delta", "epsilon"]
        for c in contents {
            let frame = CaptureFrame(
                content: c, channel: .typed, room: "det-room",
                latticeAnchor: LatticeAnchor(udcCode: "004"),
                addedBy: "agent", embeddingModelID: "test-v1"
            )
            _ = try await estate.capture(frame, now: Date(timeIntervalSince1970: 1_700_000_000))
        }

        let recall: () async throws -> [String] = {
            let frame = RecallFrame(
                filterChain: [.inRoom("det-room"), .currentlyBelieve, .unconfirmed],
                hydrationLevel: .full,
                limit: 10
            )
            let stream = await estate.recall(frame, now: TestInstant.now)
            var rows: [Drawer] = []
            for await page in stream { rows.append(contentsOf: page.rows) }
            return rows.map(\.content)
        }

        let firstPass = try await recall()
        let secondPass = try await recall()
        let detComment = Comment(rawValue:
            "Two consecutive bounded recall scans must return identical order; "
            + "first=\(firstPass) second=\(secondPass)")
        #expect(firstPass == secondPass, detComment)
        #expect(firstPass.count == 5)
    }

    /// The DESC result of `allDrawers(hydrationLevel:limit:direction:)` must be
    /// the exact reverse of the ASC result for any fixed dataset. This is the
    /// fundamental invariant of the (eventTime, content, id) compound key: DESC == reverse(ASC).
    @Test("allDrawers DESC == reverse(ASC) for any fixed dataset")
    func allDrawersDescIsReverseOfAsc() async throws {
        let (estate, url) = try await makeSQLiteEstate(owner: "rev-owner")

        // Capture 5 drawers. The content strings are unique so we can verify
        // the exact ordering, not just the count.
        let contents = ["r1", "r2", "r3", "r4", "r5"]
        for c in contents {
            let frame = CaptureFrame(
                content: c, channel: .typed, room: "rev-room",
                latticeAnchor: LatticeAnchor(udcCode: "004"),
                addedBy: "agent", embeddingModelID: "test-v1"
            )
            _ = try await estate.capture(frame, now: Date(timeIntervalSince1970: 1_700_000_000))
        }

        // Use Estate.allDrawers() for the ASC corpus scan (eventTime, content,
        // id ascending). For DESC, use Estate.recall with no prunable filter so
        // the bounded newest-first scan (eventTime DESC, content DESC, id DESC)
        // is exercised.
        let ascRows: [Drawer] = try await estate.allDrawers()
        let frame = RecallFrame(
            filterChain: [.inRoom("rev-room"), .currentlyBelieve, .unconfirmed],
            hydrationLevel: .full,
            limit: 100
        )
        let stream = await estate.recall(frame, now: TestInstant.now)
        var descRecall: [Drawer] = []
        for await page in stream { descRecall.append(contentsOf: page.rows) }

        // The DESC recall result must be the reverse of the ASC allDrawers() result.
        // Drop tombstoned rows from the ASC scan so both sets cover the same live drawers.
        let ascContents: [String] = ascRows
            .filter { $0.tombstonedAt == nil }
            .map { $0.content }
        let descContents: [String] = descRecall.map { $0.content }
        let comment = Comment(rawValue:
            "DESC recall must be reverse of ASC n(); asc=\(ascContents) desc=\(descContents)")
        #expect(descContents == ascContents.reversed(), comment)
    }
}
