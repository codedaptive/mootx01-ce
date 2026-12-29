// GroundedSynthesisTests.swift
//
// The GroundedSynthesis recipe's own steps: the cue-term lane frame, the
// provenance gate, the cue-first partition, the cap
// after the hybrid order and the cap guards. The recipe's NeuronKit hybrid
// recall is its `hybridRecallHook`, set to `fakeHybridRecall` over the drawers
// a test files (RecallHitFixtures.swift), so no estate is opened; the kit is
// an unopened GeniusLocusKit that no verb reaches. NeuronKit's
// ContextSynthesizer runs unchanged on the recipe's pool.
// The provenance-gate and cap-guard tests are in GroundedSynthesisTests+Provenance.swift
// and GroundedSynthesisTests+CapValidation.swift.
//
// ISOLATION: tests that reach the recipe's recall hold the shared mode
// of cognitionTestMutex (cognitionTestMutexInstance.swift). Recipe-run
// metrics go through the process-wide Intellectus singleton. Emitters may run together,
// but not beside a telemetry test that holds the exclusive mode while
// changing the singleton or counting emissions.
//
// Tests that emit nothing do not need the lock: the metadata tests, and the
// cap-guard tests, whose guard throws before the recipe-run start event.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
@testable import CognitionKit
import CognitionKitTestSupport

@Suite("GroundedSynthesisTests")
struct GroundedSynthesisTests {

    /// Fixed recipe clock and capture-order anchor. One-second capture offsets
    /// keep cue-relevant early rows older without random UUID tie-breaks.
    let now = Date(timeIntervalSince1970: 1_700_000_000)

    /// The drawers `capture` files for `contents` into one room, the i-th one
    /// `i` seconds after `now`, so the last is the newest. `provenance[i]`,
    /// when given, is the i-th drawer's provenance bitmap.
    func lab(_ contents: [String], provenance: [Int64] = []) -> [LocusKit.Drawer] {
        contents.enumerated().map { index, text in
            makeTestDrawer(content: text, parentNodeId: "lab-node",
                           filedAt: now.addingTimeInterval(Double(index)),
                           provenance: index < provenance.count ? provenance[index] : 0)
        }
    }

    /// Runs the recipe with its hybrid recall standing for NeuronKit's over an
    /// in-memory estate holding `rows`, which has no scoring provider, so the
    /// scored lane adds nothing. The kit is unopened: no verb reaches it.
    func run(
        _ input: GroundedSynthesis.Input, over rows: [LocusKit.Drawer]
    ) async throws -> GroundedSynthesis.Output {
        var recipe = GroundedSynthesis()
        recipe.hybridRecallHook = fakeHybridRecall(rows)
        return try await recipe.run(input: input, estate: makeTestHandle(), kit: GeniusLocusKit())
    }

    @Test("synthesizes over recalled drawers")
    func synthesizesOverRecalledDrawers() async throws {
        // Hold the process-wide lock in shared mode: GroundedSynthesis.run
        // emits cognitionkit.recipe.run to Intellectus. An exclusive telemetry
        // capture must not count this test's emissions. See file-level comment.
        try await withSharedCognitionLock {
            let rows = lab([
                "the organic chemistry of carbon compounds",
                "carbon based life and biochemistry",
                "introduction to quantum mechanics",
            ])

            // Recall the freshly-captured (unconfirmed) drawers. The recall
            // evaluator defaults the confirmation axis to userConfirmed when
            // unconstrained, so .unconfirmed is required to see them.
            let input = GroundedSynthesis.Input(
                frame: LocusKit.RecallFrame(filterChain: [.unconfirmed]),
                now: now)
            let out = try await run(input, over: rows)

            #expect(out.drawerCount == 3)
            #expect(!out.context.summary.isEmpty,
                    "summary should be populated for a non-empty recall")
            // The summary names the dominant parentNodeId.
            #expect(out.context.summary.contains("dominant node"),
                    "summary should reference the dominant node")
            // "carbon" appears in two drawers → a dominant pattern.
            #expect(out.context.patterns.contains("carbon"),
                    "repeated token should surface as a pattern")
        }
    }

    @Test("empty recall yields empty context")
    func emptyRecallYieldsEmptyContext() async throws {
        // Acquire the lock: GroundedSynthesis.run emits to Intellectus.
        // See file-level comment.
        try await withSharedCognitionLock {
            let input = GroundedSynthesis.Input(
                frame: LocusKit.RecallFrame(filterChain: [.unconfirmed]),
                now: now)
            let out = try await run(input, over: [])

            #expect(out.drawerCount == 0)
            #expect(out.context.summary.isEmpty)
            #expect(out.context.patterns.isEmpty)
        }
    }

    @Test("capability metadata is declared")
    func capabilityMetadataIsDeclared() {
        let recipe = GroundedSynthesis()
        #expect(recipe.name == "grounded_synthesis")
        #expect(Set(recipe.requiredCapabilities) == [.hybridRecall, .synthesize])
    }

    /// Cap truncates post-rank: the reranker runs first, then cap keeps only
    /// the top-N scored drawers. The cue-relevant drawer is deliberately the
    /// oldest, so recency-only ordering would evict it. With cap=1 it
    /// must still be the sole survivor: with a cue present the recipe's
    /// lane weighting is lexical-dominant, recency strictly a tie-break.
    /// Twin of Rust `gs4_cap_truncates_after_rerank` (identical fixture).
    @Test("cap truncates after rerank — most relevant survives not most recent")
    func capTruncatesAfterRerank() async throws {
        try await withSharedCognitionLock {
            // d1 (filed FIRST, oldest): matches all three cue terms.
            // d2, d3 (newer): match none. Recency alone would pick d3.
            let rows = lab([
                "daguerreotype vintage cameras photography collection",  // index 0 — oldest, 3 distinct matches
                "modern digital exhibition display",                     // index 1 — newer, 0 matches
                "contemporary art installation space",                   // index 2 — newest, 0 matches
            ])

            let input = GroundedSynthesis.Input(
                frame: LocusKit.RecallFrame(filterChain: [.unconfirmed]),
                now: now,
                cueTerms: ["daguerreotype", "vintage", "cameras"],
                cap: 1
            )
            let out = try await run(input, over: rows)

            // cap: 1 → exactly one drawer feeds synthesis.
            #expect(out.drawerCount == 1,
                    "cap 1 must truncate the ranked result to exactly 1 drawer")
            // That one drawer is the cue-matched one; its content appears in
            // keyInsights (makeKeyInsights picks the first row in stream order).
            #expect(out.context.keyInsights.first?.contains("daguerreotype") == true,
                    "the cue-relevant drawer must be the one that survives the cap")
        }
    }
}
