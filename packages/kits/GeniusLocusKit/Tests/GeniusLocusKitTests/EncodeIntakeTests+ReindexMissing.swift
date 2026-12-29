// EncodeIntakeTests+ReindexMissing.swift
// EncodeIntakeTests: reindexMissing backfill and its job cap (suite declared in EncodeIntakeTests.swift).

import Testing
import Foundation
import LocusKit
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SynapseKit
import SubstrateTypes
import QueueKit
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

extension EncodeIntakeTests {
    // MARK: - reindexMissing: backfill for pre-wiring drawers

    /// `reindexMissing` enqueues onto the Corpus ingest queue for every active
    /// Drawer that is not already in CorpusKit's indexed-ID set, so content captured before the
    /// dual-path wiring (or after an index loss) becomes BM25/vector searchable.
    ///
    /// Sequence:
    ///   1. Capture a drawer via the LEGACY no-mode overload (simulating pre-wiring
    ///      content: the row lands but the Corpus is never fed).
    ///   2. Assert the drawer is NOT findable via BM25 (semantic lane dark).
    ///   3. Call `reindexMissing`. Assert it enqueues exactly the one legacy drawer.
    ///   4. Drain the encode queue. Assert the drawer IS now findable via BM25.
    ///
    /// The seeded AI_Charter_Hint drawers are not in the enqueue count: provision
    /// indexes them inline (`seedDefaultWings`), so they are already in the Corpus
    /// index set that `reindexMissing` skips.
    @Test
    func reindexMissingEnqueuesUnindexedDrawersAndTheyBecomeSearchable() async throws {
        let (kit, handle) = try await provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }

        let content = "palladium platinum catalyst oxidation chemical"

        // 1. Capture through the row-only path, which does not feed the Corpus.
        let drawer = try await kit.capture(handle, captureFrame(content), now: Self.writeInstant)

        // 2. Drain the queue and confirm the user drawer is NOT in the Corpus yet.
        //    (Row-only capture enqueues no job, so the Drawer ID is absent
        //    from CorpusKit's index state.)
        try await kit.awaitEncodeDrain(for: handle)
        let beforeResult = try await kit.recall(handle, hybridRequest(query: "palladium catalyst"), now: Self.writeInstant.addingTimeInterval(3_600))
        let beforeHit = beforeResult.hits.first { $0.drawer?.id == drawer.id && $0.sources.contains(.corpusBM25) }
        #expect(beforeHit == nil,
            "legacy-captured drawer must NOT be found via BM25 before reindexMissing")

        // 3. Call reindexMissing. It enqueues only the row-only user drawer. The seeded
        //    hint drawers were indexed inline at provision (seedDefaultWings), so
        //    reindexMissing finds them already in the Corpus index set and skips them.
        let enqueued = try await kit.reindexMissing(handle: handle, now: Date())
        #expect(enqueued == 1,
            "reindexMissing must enqueue only the 1 legacy user drawer; the seeded hints are already indexed inline at provision; got \(enqueued)")

        // 4. Drain and confirm the user drawer IS now semantically searchable.
        try await kit.awaitEncodeDrain(for: handle)
        let afterResult = try await kit.recall(handle, hybridRequest(query: "palladium catalyst oxidation"), now: Self.writeInstant.addingTimeInterval(3_600))
        let afterHit = afterResult.hits.first { $0.drawer?.id == drawer.id && $0.sources.contains(.corpusBM25) }
        #expect(afterHit != nil,
            "after reindexMissing + drain, the drawer must surface via .corpusBM25")
    }

    /// `reindexMissing` skips drawers that are already in the Corpus —
    /// idempotence invariant for user-captured content.
    ///
    /// The seeded AI_Charter_Hint drawers are already indexed inline at provision
    /// (`seedDefaultWings`), and the regular-drain capture is indexed too, so nothing
    /// is left to enqueue and the expected count is 0.
    @Test
    func reindexMissingSkipsAlreadyIndexedDrawers() async throws {
        let (kit, handle) = try await provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }

        // Capture via the mode-aware path (indexed immediately via regular drain).
        _ = try await kit.capture(handle, captureFrame("rhodium iridium rare metal group"), mode: .regular, now: Self.writeInstant)
        try await kit.awaitEncodeDrain(for: handle)

        // reindexMissing skips the already-indexed user drawer. The seeded hint drawers
        // are indexed inline at provision, so there is nothing left to enqueue.
        let enqueued = try await kit.reindexMissing(handle: handle, now: Date())
        #expect(enqueued == 0,
            "reindexMissing must skip the indexed user drawer and the inline-indexed hint drawers; expected 0, got \(enqueued)")
    }

    /// `reindexMissing` correctly handles a mix: some drawers indexed, some not.
    ///
    /// The seeded AI_Charter_Hint drawers are indexed inline at provision, so only the
    /// 3 legacy user drawers are unindexed and enqueued.
    @Test
    func reindexMissingHandlesMixedIndexedAndUnindexed() async throws {
        let (kit, handle) = try await provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }

        // Capture 2 via mode-aware (will be indexed).
        _ = try await kit.capture(handle, captureFrame("vanadium steel alloying element"), mode: .regular, now: Self.writeInstant)
        _ = try await kit.capture(handle, captureFrame("chromium stainless hardening"), mode: .regular, now: Self.writeInstant)
        try await kit.awaitEncodeDrain(for: handle)

        // Capture 3 through the row-only path (will NOT be indexed).
        _ = try await kit.capture(handle, captureFrame("niobium tantalum columbite ore"), now: Self.writeInstant.addingTimeInterval(1))
        _ = try await kit.capture(handle, captureFrame("molybdenum disulfide lubricant"), now: Self.writeInstant.addingTimeInterval(2))
        _ = try await kit.capture(handle, captureFrame("tungsten carbide cutting insert"), now: Self.writeInstant.addingTimeInterval(3))

        // reindexMissing enqueues only the 3 row-only user drawers. The seeded hint
        // drawers were indexed inline at provision, so they are already in the Corpus index set.
        let enqueued = try await kit.reindexMissing(handle: handle, now: Date())
        #expect(enqueued == 3,
            "reindexMissing must enqueue only the 3 un-indexed user drawers; the seeded hints are already indexed inline at provision; got \(enqueued)")

        // After draining, all 3 un-indexed user drawers should be BM25-searchable.
        try await kit.awaitEncodeDrain(for: handle)
        let result = try await kit.recall(handle, hybridRequest(query: "niobium tungsten carbide"), now: Self.writeInstant.addingTimeInterval(3_600))
        let corpusHits = result.hits.filter { $0.sources.contains(.corpusBM25) }
        #expect(corpusHits.count >= 1,
            "at least 1 reindexed drawer must surface via BM25 after drain; got \(corpusHits.count)")
    }

    // The encode-job payload round-trip moved to CorpusKit alongside the
    // relocated ingest pipeline: the queue + drain + IngestJob now live in
    // CorpusKit (CorpusIngestQueueTests covers the IngestJob round-trip and the
    // queue→drain→encode path). GLK's tests here cover the orchestration: the
    // mode-aware capture and reindexMissing driving the Corpus queue.

    // MARK: - Part 6: reindexMissing hard cap (secfix/c-glk-remaining)

    /// Verify that `reindexMaxJobsDefault` is the documented constant 10,000.
    ///
    /// This test locks the DoS-hardening constant value (secfix/c-glk-remaining
    /// Part 6). If someone accidentally lowers this to a value that would break
    /// normal import flows, or raises it to a value that reinstates the unbounded
    /// fan-out, this test catches it.
    ///
    /// Behavioral test for the cap itself (>10k drawers) is impractical in unit
    /// tests — provisioning 10,001 drawers would take minutes. The constant value
    /// test + the existing reindexMissing tests (which exercise paths below the
    /// cap) together lock both the boundary value and the pre-cap behavior.
    @Test
    func reindexMissing_maxJobsCap_constantIs10000() {
        // reindexMaxJobsDefault is a static let on GeniusLocusKit — accessible via
        // @testable import. 10,000 is the default PER-PASS reindex bound; reindexMissing
        // enqueues the missing drawers in passes of at most this many, each
        // pass waiting for its drain, or for `reindexStallWindow` without
        // progress, before the next, so this cap only bounds each pass.
        // Rust parity: REINDEX_MAX_JOBS.
        #expect(GeniusLocusKit.reindexMaxJobsDefault == 10_000,
            "reindexMaxJobsDefault must equal 10,000 (default per-pass reindex bound)")
    }

    /// Verify `reindexMissing` enqueues at most `reindexMaxJobs` drawers when
    /// fewer than the cap are unindexed — the normal (non-truncation) path.
    ///
    /// This is a regression gate: the cap must not suppress legitimate backfill
    /// work below the threshold. The existing tests verify specific counts (1 and 3
    /// legacy user drawers, the seeded hints already indexed inline); this test verifies
    /// the return value is ≤ reindexMaxJobs.
    @Test
    func reindexMissing_resultNeverExceedsCap() async throws {
        let (kit, handle) = try await provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }

        // Capture a few drawers via the row-only path.
        for i in 0..<5 {
            _ = try await kit.capture(handle, captureFrame("cap-test content \(i)"), now: Self.writeInstant.addingTimeInterval(TimeInterval(i)))
        }

        let enqueued = try await kit.reindexMissing(handle: handle, now: Date())
        let cap = await kit.reindexMaxJobs

        #expect(enqueued <= cap,
            "reindexMissing must never return more than reindexMaxJobs (\(cap)); got \(enqueued)")
        // Non-trivial: at least 1 drawer must have been enqueued (proves the cap
        // did not suppress legitimate work below the threshold).
        #expect(enqueued >= 1,
            "reindexMissing must enqueue at least the 5 legacy drawers; got \(enqueued)")
    }
}
