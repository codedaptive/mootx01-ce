// ScoreOrderingTests+TieResolution.swift
// ScoreOrderingTests: gates 1a and 1b, the pool-exhaustion and non-determinate tie branches (suite declared in ScoreOrderingTests.swift).

import Testing
import Foundation
import GeniusLocusKit
import GeniusLocusKitTestSupport
import LocusKit
import CorpusKit
import SynapseKit
import PersistenceKit
import PersistenceKitInMemory

extension ScoreOrderingTests {
    // MARK: - 1a. Pool-exhaustion branch

    /// 10 identical-content drawers, limit 5 → ALL 10 returned.
    ///
    /// With a 10-item estate, frontierK caps at 64 > 10 so the candidate buffer
    /// holds all 10. Phase 1 runs to 2N = 10 and exhausts the pool immediately.
    /// The Phase 2 branch finds unselected.isEmpty → returns the whole pool (all 10).
    /// A revert to "return exactly limit" would return 5 and fail this gate.
    @Test
    func tieResolutionPoolExhaustionReturnsAllTen() async throws {
        let (kit, handle) = try await provision(ownerSuffix: "tie-pool-ten")
        defer { Task { try? await kit.close(handle) } }

        // 10 identical-content items so they all produce equal BM25 + vector scores.
        for i in 1...10 {
            _ = try await kit.capture(
                handle,
                frame(
                    content: "score-ordering-tie pool-ten identical content alpha",
                    subject: String(format: "item-%02d", i)),
                mode: .impatient, now: Self.writeInstant)
        }

        let result = try await kit.recall(
            handle,
            recallRequest(
                query: "score-ordering-tie pool-ten identical content",
                limit: 5), now: Self.writeInstant)

        // The pool (10 items) is smaller than 4N (20), so it is fully enumerated.
        // The contract returns the whole pool — no arbitrary truncation.
        #expect(
            result.hits.count == 10,
            "pool-exhaustion branch must return all 10 items, not just limit=5; got \(result.hits.count)")

        // Pool-exhaustion is not a degraded stage — it is a CONTRACT EXPANSION,
        // the honest answer when every candidate is known.
        #expect(
            !result.degradedStages.contains("tie.nonDeterminate"),
            "pool-exhaustion is not non-determinate; degradedStages=\(result.degradedStages)")
    }

    // MARK: - 1b. Non-determinate branch

    /// 25 identical-content drawers, limit 5 → 0 items returned + disclosure.
    ///
    /// With 25 items and frontierK=64, the candidate buffer holds all 25. Phase 1
    /// selects 10 (2N), Phase 2 selects 10 more (to 4N=20), but 5 items remain
    /// in unselected. No score break is found within the 4N window. The contract
    /// returns the determinate prefix (0 items, because all 20 in the window tie)
    /// and appends "tie.nonDeterminate" so the MCP layer can steer the AI toward a
    /// more discriminating query.
    ///
    /// A revert to "return exactly limit" would return 5 items and NOT set the
    /// degraded stage, failing both assertions.
    @Test
    func tieResolutionNonDeterminateReturnsDisclosure() async throws {
        let (kit, handle) = try await provision(ownerSuffix: "tie-nondeterminate")
        defer { Task { try? await kit.close(handle) } }

        // 25 identical-content items → all tied, pool exceeds the 4N window.
        for i in 1...25 {
            _ = try await kit.capture(
                handle,
                frame(
                    content: "score-ordering-tie twenty-five identical content beta",
                    subject: String(format: "item-%02d", i)),
                mode: .impatient, now: Self.writeInstant)
        }

        let result = try await kit.recall(
            handle,
            recallRequest(
                query: "score-ordering-tie twenty-five identical content",
                limit: 5), now: Self.writeInstant)

        // Determinate prefix is 0 items: no item in the 4N window has a score
        // below the tie group's score, and the pool has items beyond 4N.
        #expect(
            result.hits.count < 5,
            "non-determinate branch must return fewer than limit=5; got \(result.hits.count)")

        // The non-determinate sentinel surfaces through degradedStages so the MCP
        // layer can emit the steering message without a new struct field.
        #expect(
            result.degradedStages.contains("tie.nonDeterminate"),
            "non-determinate branch must append 'tie.nonDeterminate'; degradedStages=\(result.degradedStages)")
    }
}
