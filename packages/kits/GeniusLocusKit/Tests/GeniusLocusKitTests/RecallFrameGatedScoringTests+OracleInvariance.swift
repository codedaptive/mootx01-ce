// RecallFrameGatedScoringTests+OracleInvariance.swift
// RecallFrameGatedScoringTests: tests C, D and E, decoy-content invariance, the frame override and the MMR path (suite declared in RecallFrameGatedScoringTests.swift).

import Testing
import Foundation
import GeniusLocusKit
import GeniusLocusKitTestSupport
import LocusKit
import CorpusKit
import SynapseKit
import PersistenceKit
import PersistenceKitInMemory

extension RecallFrameGatedScoringTests {
    // MARK: - C. Content-oracle invariance (RD-01 §F1+§F2): mutating a restricted
    //          drawer's content must not change admissible recall ordering or count.

    /// Two estates with identical admissible drawers but different restricted
    /// decoy content. Both recall runs must return the same hit content in the
    /// same order. Any difference proves a frame-excluded drawer's content
    /// leaked into scoring/MMR.
    @Test func restrictedDecoyContentDoesNotInfluenceAdmissibleOrdering() async throws {
        // The shared admissible corpus — identical across both estates.
        let admissibleContents = [
            "oracle canary alpha fact",
            "oracle canary beta fact",
            "oracle canary gamma fact",
        ]

        // --- Estate A: restricted decoy content identical to the first admissible
        // drawer ("oracle canary alpha fact"). In the BUGGY corpusOnly code (pre-Fix 5),
        // this decoy entered corpusContentByID via the unframed getDrawers call,
        // giving da and the decoy the same content tiebreak key. The stable sort then
        // placed them by UUID order rather than content order, potentially altering
        // admissible BM25 ranks before RRF fusion (content-sort oracle, §F2). ---
        let (kitA, handleA) = try await provision(ownerSuffix: "oracle-a")
        defer { Task { try? await kitA.close(handleA) } }

        var admissibleIDsA: [String] = []
        for c in admissibleContents {
            let d = try await kitA.capture(handleA, admissibleFrame(content: c), mode: .impatient, now: Self.writeInstant)
            admissibleIDsA.append(d.id)
        }
        // Decoy A: identical to the first admissible drawer — maximum shingle overlap.
        _ = try await kitA.capture(
            handleA, restrictedFrame(content: "oracle canary alpha fact"),
            mode: .impatient, now: Self.writeInstant)

        let resultA = try await kitA.recall(handleA, recallRequest(query: "oracle canary", limit: 3), now: Self.writeInstant)
        let contentsA = resultA.hits.compactMap { $0.drawer?.content }

        // --- Estate B: restricted decoy with completely different content that
        // contributes zero shingle similarity to any admissible drawer. ---
        let (kitB, handleB) = try await provision(ownerSuffix: "oracle-b")
        defer { Task { try? await kitB.close(handleB) } }

        for c in admissibleContents {
            _ = try await kitB.capture(handleB, admissibleFrame(content: c), mode: .impatient, now: Self.writeInstant)
        }
        // Decoy B: unrelated content — no shingle overlap with admissible drawers.
        _ = try await kitB.capture(
            handleB, restrictedFrame(content: "zeta quantum unrelated decoy"),
            mode: .impatient, now: Self.writeInstant)

        let resultB = try await kitB.recall(handleB, recallRequest(query: "oracle canary", limit: 3), now: Self.writeInstant)
        let contentsB = resultB.hits.compactMap { $0.drawer?.content }

        // Same count: the restricted decoy must not steal a slot from an admissible
        // drawer in either estate. Both returns must have 3 admissible hits.
        #expect(contentsA.count == 3,
            "all 3 admissible drawers must be present; got: \(contentsA)")
        #expect(contentsA.count == contentsB.count,
            "count must be invariant to restricted decoy content; A=\(contentsA.count), B=\(contentsB.count)")

        // Same content in same order: changing the restricted decoy's content must
        // not alter which admissible drawers are returned or their ordering.
        #expect(contentsA == contentsB,
            "admissible hit order must be invariant to restricted decoy content; A=\(contentsA), B=\(contentsB)")
    }

    // MARK: - D. Frame override proves the sensitivity ceiling is not a hardcode

    /// A recall with `.sensitivityAtMost(.restricted)` added to the frame MUST
    /// surface the restricted drawer — proving the exclusion is frame-driven,
    /// not a hardcoded sensitivity constant.
    @Test func sensitivityFrameOverrideSurfacesRestrictedDrawer() async throws {
        let (kit, handle) = try await provision(ownerSuffix: "override-d")
        defer { Task { try? await kit.close(handle) } }

        let restricted = try await kit.capture(
            handle, restrictedFrame(content: "oracle probe canary restricted override"),
            mode: .impatient, now: Self.writeInstant)

        let defaultResult = try await kit.recall(handle, recallRequest(query: "oracle probe canary"), now: Self.writeInstant)
        #expect(!defaultResult.hits.contains { $0.id == restricted.id },
            "restricted drawer must be absent under default frame")

        // Override: explicitly include up to .restricted sensitivity.
        let overrideRequest = GLKRecallRequest(
            frame: RecallFrame(
                filterChain: [.unconfirmed, .sensitivityAtMost(.restricted)],
                hydrationLevel: .structured,
                ordering: .byEventTimeDesc),
            mode: .corpusOnly,
            scoring: .rrf,
            limit: 20,
            fallback: .failClosed,
            queryText: "oracle probe canary",
            origin: .internal)

        let overrideResult = try await kit.recall(handle, overrideRequest, now: Self.writeInstant)
        #expect(overrideResult.hits.contains { $0.id == restricted.id },
            "restricted drawer MUST surface when frame ceiling includes .restricted (proves frame-driven, not hardcoded)")
    }

    // MARK: - E. MMR code-path regression: unionBest with restricted decoy
    //          (BRR Symbols 2+3 — Swift Fixes 3+4)

    /// Two estates with identical admissible drawers but different restricted decoy
    /// content, recalled via `.unionBest` mode with `.full` hydration. Both runs must
    /// return the same count and content in the same order.
    ///
    /// This test exercises the `recallUnionBest` code path (BRR Symbols 2+3):
    /// - Symbol 2 (Fix 3): only frame-admissible IDs enter `mmrContentByID` via
    ///   `estate.hydrateBodies(ids: Array(drawerIndex.keys))`.
    /// - Symbol 3 (Fix 4): only frame-admissible indices enter `unselected`, so the
    ///   MMR loop cannot select a restricted decoy and update `maxSim` for admissible
    ///   drawers with identical content.
    ///
    /// The oracle fires when the decoy's RRF score is competitive enough to enter MMR
    /// selection before all admissible items. In this fixture, admissible items have a
    /// locus-window advantage (locus + BM25 + vector) while the decoy has no locus
    /// contribution. The test documents the invariant and guarantees no regression if
    /// scoring conditions change in the future.
    @Test func unionBestRestrictedDecoyContentDoesNotInfluenceMMR() async throws {
        let admissibleContents = [
            "mmr oracle canary alpha item",
            "mmr oracle canary beta item",
            "mmr oracle canary gamma item",
            "mmr oracle canary delta item",
        ]

        // --- Estate A: restricted decoy content identical to the first admissible
        // drawer. If Fix 3 is absent, the decoy's content enters mmrContentByID via
        // the unframed hydrateBodies call. If Fix 4 is also absent, the decoy can be
        // selected by the MMR loop and update maxSim("mmr oracle canary alpha item")
        // to 1.0, penalising it out of the top results. ---
        let (kitA, handleA) = try await provision(ownerSuffix: "mmr-e-a")
        defer { Task { try? await kitA.close(handleA) } }

        for c in admissibleContents {
            _ = try await kitA.capture(handleA, admissibleFrame(content: c), mode: .impatient, now: Self.writeInstant)
        }
        _ = try await kitA.capture(
            handleA, restrictedFrame(content: "mmr oracle canary alpha item"),
            mode: .impatient, now: Self.writeInstant)

        let mmrRequestA = GLKRecallRequest(
            frame: RecallFrame(
                filterChain: [.unconfirmed],
                hydrationLevel: .full,
                ordering: .byEventTimeDesc),
            mode: .unionBest,
            scoring: .rrf,
            limit: 3,
            fallback: .failClosed,
            queryText: "mmr oracle canary",
            origin: .internal)

        let resultA = try await kitA.recall(handleA, mmrRequestA, now: Self.writeInstant)
        let contentsA = resultA.hits.compactMap { $0.drawer?.content }

        // --- Estate B: restricted decoy with unrelated content — no shingle overlap
        // with any admissible drawer, so its selection by MMR would not penalise any
        // specific admissible item. Both estates must return the same top-3. ---
        let (kitB, handleB) = try await provision(ownerSuffix: "mmr-e-b")
        defer { Task { try? await kitB.close(handleB) } }

        for c in admissibleContents {
            _ = try await kitB.capture(handleB, admissibleFrame(content: c), mode: .impatient, now: Self.writeInstant)
        }
        _ = try await kitB.capture(
            handleB, restrictedFrame(content: "zeta quantum unrelated mmr decoy"),
            mode: .impatient, now: Self.writeInstant)

        let mmrRequestB = GLKRecallRequest(
            frame: RecallFrame(
                filterChain: [.unconfirmed],
                hydrationLevel: .full,
                ordering: .byEventTimeDesc),
            mode: .unionBest,
            scoring: .rrf,
            limit: 3,
            fallback: .failClosed,
            queryText: "mmr oracle canary",
            origin: .internal)

        let resultB = try await kitB.recall(handleB, mmrRequestB, now: Self.writeInstant)
        let contentsB = resultB.hits.compactMap { $0.drawer?.content }

        // Restricted decoy must never appear in either result.
        #expect(!contentsA.contains("zeta quantum unrelated mmr decoy"),
            "restricted decoy must not appear in estate A unionBest results")
        #expect(!contentsB.contains("zeta quantum unrelated mmr decoy"),
            "restricted decoy must not appear in estate B unionBest results")

        // Exact count (DECISION_SCORE_TRANSPARENT_ORDERING ruling 1): the four
        // admissible drawers tie on score, the tie group straddles the limit-3
        // boundary, and honest expansion returns the WHOLE group — exactly the
        // admissible pool, deterministically. An exact assertion also catches
        // over-expansion regressions a floor check would let through.
        // Count must also be invariant to the restricted decoy's presence.
        #expect(contentsA.count == admissibleContents.count,
            "estate A must return exactly the \(admissibleContents.count) admissible drawers; got: \(contentsA)")
        #expect(contentsA.count == contentsB.count,
            "count must be invariant to restricted decoy content; A=\(contentsA.count), B=\(contentsB.count)")

        // Same content in same order: the restricted decoy must not influence which
        // admissible drawers are selected or their ordering.
        #expect(contentsA == contentsB,
            "admissible hit order must be invariant to restricted decoy content; A=\(contentsA), B=\(contentsB)")
    }
}
