// DistilledRecallTests.swift
//
// DistilledRecall rendering and compression tests use scripted recall hits.
// The token-count test (CK-DR-5) replays GLK's real recall output for its
// three captured bodies (Fixtures/glk_recall_recording.json, written by
// GLKRecallRecorder) through the read seam. Recall equivalence (CK-DR-2) keeps
// an in-memory estate: its point is that GLK ranks the distilled request and
// the exact-search request the same. A recording TokenScorer exercises the
// learned-compression seam.
//
// Inline rendering: distillation is computed at read time from the
// verbatim content column via ContextDistillLib. There is no sweep,
// no "not yet distilled" state, and no fallback path — every captured
// item renders on its first recall hit.
//
// Coverage:
//   CK-DR-1: hit hydrates the inline distilled rendering with a token count.
//   CK-DR-2: recall equivalence — ids and order identical to the
//            exact-search request for the same query.
//   CK-DR-4: empty estate → matches = [], no crash.
//   CK-DR-5: per-match tokenCount and originalTokenCount equal the estimator
//            over the distilled text and the captured body.
//   Learned entry point: the caller clock reaches the scorer deadline
//            (now plus 30 seconds) on two distinct clocks, the scorer is
//            invoked, and the fallback payload is the v23 rendering.
//
// Over 150 lines: the suite's helpers and its learned-fallback tests; CK-DR-1,
// -2, -4 and -5 and the learned entry point are the DistilledRecallTests+Hydration
// and +LearnedEntryPoint extensions.

import ContextDistillLib
import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import CognitionKit
import CognitionKitTestSupport

@Suite("DistilledRecallTests")
struct DistilledRecallTests {

    /// Deterministic seed time — never Date() in tests that assert ordering.
    /// GLKRecallRecorder captures and recalls at it too.
    let t0 = Date(timeIntervalSince1970: 1_750_000_000)

    /// Bounds the existing tests pass explicitly: the Swift default settings
    /// (8_388_608 bytes, ratio 64). v23 does not read the bounds, so the
    /// expectations below hold for any value.
    let limits = ReferenceExpansionLimits(maxBytes: 8_388_608, maxRatio: 64)

    // MARK: - Helpers

    /// Open an in-memory estate (locus recall lane; the exact-search
    /// request degrades gracefully with no corpus registered). Also the
    /// estate GLKRecallRecorder records CK-DR-5 from.
    func openEstate() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "distilled-recall-tests")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: t0)
        let handle = try await kit.open(storage: storage, owner: owner, now: t0)
        return (kit, handle)
    }

    /// Capture one ordinary drawer. Inline rendering requires no sweep step.
    @discardableResult
    func capture(
        _ content: String,
        kit: GeniusLocusKit,
        handle: EstateHandle
    ) async throws -> String {
        let frame = CaptureFrame(
            content: content,
            channel: .typed,
            room: "notes",
            latticeAnchor: .udc("0"),
            addedBy: "distilled-recall-tests",
            embeddingModelID: "test-v1")
        let drawer = try await kit.capture(handle, frame, now: t0)
        return drawer.id
    }

    /// The exact-search request DistilledRecall mirrors, run directly —
    /// the ranking-equivalence comparison arm.
    func exactSearchIDs(
        _ kit: GeniusLocusKit, _ handle: EstateHandle, query: String, limit: Int = 20
    ) async throws -> [String] {
        let request = GLKRecallRequest(
            frame: RecallFrame(
                filterChain: [.currentlyBelieve], hydrationLevel: .full, limit: limit),
            mode: .unionBest,
            scoring: .matrixAware,
            limit: limit,
            fallback: .allowDegraded,
            queryText: query,
            origin: .internal)
        let result = try await kit.recall(handle, request, now: t0)
        return result.hits.compactMap { $0.drawer?.id }
    }

    @Test("Learned preferred falls back to whole-document v23 when no provider is available")
    func learnedFallbackUsesV23() async throws {
        try await withSharedCognitionLock {
            let reads = RecipeEstateReadsFake()
            let handle = makeTestHandle()
            let body = "The reactor launch is approved only if the audit passes. "
                + "Sarah prefers the reactor upgrade in October, not September."
            let drawer = makeTestDrawer(content: body)
            let id = drawer.id
            await reads.scriptRecallRequest { _, request in
                guard request.queryText == "reactor" else { throw FakeUnscripted(verb: "recall(request)") }
                return makeRecallResult(request: request, hits: [makeRecallHit(drawer)])
            }
            let expected = ContextDistiller(referenceExpansionLimits: limits).distill(
                DistillationInput(original: body),
                converter: .intentSpanV23Attributed, boundedSelection: true).aiText
            let output = try await DistilledRecall().run(
                input: .init(query: "reactor", referenceExpansionLimits: limits, now: t0,
                             compressionStrategy: .learnedPreferred),
                estate: handle, reads: reads)
            #expect(output.matches.first { $0.id == id }?.text == expected)
            #expect(output.compressionResults.first?.strategyApplied == .deterministic)
            let plain = try await DistilledRecall().run(
                input: .init(query: "reactor", referenceExpansionLimits: limits, now: t0),
                estate: handle, reads: reads)
            #expect(plain.matches.first { $0.id == id }?.text == expected)
            #expect(plain.compressionResults.isEmpty)
        }
    }

    @Test("Explicit complete source preservation remains authoritative")
    func learnedFallbackCanPreserveSource() async throws {
        try await withSharedCognitionLock {
            let reads = RecipeEstateReadsFake()
            let handle = makeTestHandle()
            let body = "  The reactor launch is approved only if the audit passes.\n"
            let drawer = makeTestDrawer(content: body)
            let id = drawer.id
            await reads.scriptRecallRequest { _, request in
                guard request.queryText == "reactor" else { throw FakeUnscripted(verb: "recall(request)") }
                return makeRecallResult(request: request, hits: [makeRecallHit(drawer)])
            }
            let output = try await DistilledRecall().run(
                input: .init(query: "reactor", referenceExpansionLimits: limits, now: t0,
                             compressionStrategy: .learnedPreferred,
                             preservationPolicy: .completeSourceOnFailure),
                estate: handle, reads: reads)
            #expect(output.matches.first { $0.id == id }?.text == body)
        }
    }

    @Test("Required learned compression reports unavailable instead of silently falling back")
    func requiredLearnedFailure() async throws {
        try await withSharedCognitionLock {
            let reads = RecipeEstateReadsFake()
            let handle = makeTestHandle()
            let drawer = makeTestDrawer(content: "The reactor deadline is October.")
            await reads.scriptRecallRequest { _, request in
                guard request.queryText == "reactor" else { throw FakeUnscripted(verb: "recall(request)") }
                return makeRecallResult(request: request, hits: [makeRecallHit(drawer)])
            }
            do {
                _ = try await DistilledRecall().run(
                    input: .init(query: "reactor", referenceExpansionLimits: limits, now: t0,
                                 compressionStrategy: .learnedRequired),
                    estate: handle, reads: reads)
                Issue.record("Expected unavailable learned provider error")
            } catch DistilledRecallCompressionError.learnedProviderUnavailable(let reason) {
                // ContextDistillLib's receipt reason when no scorer is given; the Rust twin pins the same text.
                // Any other error propagates out of the catch and fails the test.
                #expect(reason == "learned provider unavailable")
            }
        }
    }
}
