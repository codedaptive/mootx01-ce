// LocusRecallInternalReadDegradationTests.swift
// Degradation §11: a LocusKit recall internal-read failure surfaces as a locus.* stage.

import Testing
import Foundation
import LocusKit
@testable import LocusKit
import CorpusKit
@testable import CorpusKit
@testable import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
import IntellectusLib
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

// MARK: - §11 LocusKit recall internal-read failures (P0-5 sites 1-5)

/// These prove the GLK RecallDirector SURFACES a LocusKit recall internal-read
/// failure (liveRows / room-fingerprints / room-drawer / bitmap-eval) as a
/// named `locus.*` degraded stage in EVERY locus-draining lane — so a FAILED
/// locus recall is distinguishable from a GENUINE-EMPTY estate. The fault is
/// injected on the underlying `LocusKit.Estate` via its single-use seam.
@Suite("§11 Degradation — LocusKit recall internal-read failure", .serialized)
struct LocusRecallInternalReadDegradationTests {

    /// Arm the LocusKit estate's single-use internal-read fault seam through the
    /// GLK kit's estate resolver.
    private func armLocusFault(
        _ kit: GeniusLocusKit, _ handle: EstateHandle,
        _ read: LocusKit.Estate.RecallInternalRead
    ) async throws {
        let estate = try await kit.estate(for: handle)
        await estate._setTestForceInternalReadError(read)
    }

    /// locusOnly request with an empty filter chain → non-pruning scan path
    /// (the `liveRows` bounded-scan read), so the `.liveRows` fault targets it.
    private func locusOnlyRequest() -> GLKRecallRequest {
        GLKRecallRequest(
            frame: RecallFrame(filterChain: [], hydrationLevel: .structured,
                               ordering: .byEventTimeDesc),
            mode: .locusOnly, scoring: .raw, limit: 5,
            fallback: .failClosed, queryText: nil, origin: .internal)
    }

    @Test("locusOnly: failed liveRows surfaces locus.liveRows.readFailed (failed ≠ empty)")
    func locusOnlyLiveRowsFailed() async throws {
        let (kit, handle, _) = try await openFullyWiredEstate(ownerSuffix: "li-lo")
        try await armLocusFault(kit, handle, .liveRows)
        let result = try await kit.recall(handle, locusOnlyRequest(), now: testSupportEstateInstant)
        #expect(result.degradedStages.contains("locus.liveRows.readFailed"),
            "a failed locus read must surface its stage; got \(result.degradedStages)")
        #expect(result.hits.isEmpty,
            "the failed read yields no hits — but the stage proves this is FAILED, not empty")
    }

    @Test("locusOnly: bitmap-eval failure surfaces locus.bitmapEval.failed")
    func locusOnlyBitmapEvalFailed() async throws {
        let (kit, handle, _) = try await openFullyWiredEstate(ownerSuffix: "li-be")
        try await armLocusFault(kit, handle, .bitmapEval)
        let result = try await kit.recall(handle, locusOnlyRequest(), now: testSupportEstateInstant)
        #expect(result.degradedStages.contains("locus.bitmapEval.failed"),
            "got \(result.degradedStages)")
    }

    @Test("hybrid: failed liveRows surfaces locus.liveRows.readFailed, query degrades")
    func hybridLiveRowsFailed() async throws {
        let (kit, handle, _) = try await openFullyWiredEstate(ownerSuffix: "li-hy")
        try await armLocusFault(kit, handle, .liveRows)
        let result = try await kit.recall(handle, hybridRequest(), now: testSupportEstateInstant)
        #expect(result.degradedStages.contains("locus.liveRows.readFailed"),
            "hybrid must surface the locus read failure; got \(result.degradedStages)")
    }

    /// The union-best locus lane reads the frame when it browses (no
    /// question): a failed read there surfaces its stage. Twin of Rust
    /// `f4_union_best_live_rows_failure_surfaces_stage`.
    @Test("unionBest: failed liveRows surfaces locus.liveRows.readFailed")
    func unionBestLiveRowsFailed() async throws {
        let (kit, handle, _) = try await openFullyWiredEstate(ownerSuffix: "li-ub")
        try await armLocusFault(kit, handle, .liveRows)
        let result = try await kit.recall(handle, unionBestRequest(queryText: nil), now: testSupportEstateInstant)
        #expect(result.degradedStages.contains("locus.liveRows.readFailed"),
            "unionBest must surface the locus read failure; got \(result.degradedStages)")
    }

    /// Under a question the union-best lane reads no frame scan: an armed
    /// scan fault fires nothing there and is still armed for the next browse, which surfaces it.
    @Test("unionBest under a question reads no frame scan: an armed locus fault waits for the next browse")
    func unionBestQuestionReadsNoFrameScan() async throws {
        let (kit, handle, _) = try await openFullyWiredEstate(ownerSuffix: "li-ub-q")
        try await armLocusFault(kit, handle, .liveRows)
        let question = try await kit.recall(handle, unionBestRequest(), now: testSupportEstateInstant)
        #expect(!question.degradedStages.contains { $0.hasPrefix("locus.") },
            "a question reads no frame scan; got \(question.degradedStages)")
        #expect(!question.hits.isEmpty, "the question is answered by its own lanes")
        let browse = try await kit.recall(handle, unionBestRequest(queryText: nil), now: testSupportEstateInstant)
        #expect(browse.degradedStages.contains("locus.liveRows.readFailed"),
            "the fault was not consumed by the question; got \(browse.degradedStages)")
    }

    @Test("GENUINE-EMPTY: healthy locus recall on empty result records NO locus.* stage")
    func genuineEmptyNoLocusStage() async throws {
        // Fully-wired estate, no fault armed. A query that matches nothing in the
        // locus lane must NOT record any locus.* stage — empty is not failure.
        let (kit, handle, _) = try await openFullyWiredEstate(ownerSuffix: "li-empty")
        let result = try await kit.recall(handle, locusOnlyRequest(), now: testSupportEstateInstant)
        let locusStages = result.degradedStages.filter { $0.hasPrefix("locus.") }
        #expect(locusStages.isEmpty,
            "a genuine recall (empty or not) must record no locus.* failure stage; got \(result.degradedStages)")
    }
}
