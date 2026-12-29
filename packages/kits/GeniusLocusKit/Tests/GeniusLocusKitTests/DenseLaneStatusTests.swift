// DenseLaneStatusTests.swift
//
// Tests for the dense float lane (Lane D) observable degradation contract in
// the GLK RecallDirector (Step 4.5) and the FloatLaneOutcome consumption path.
//
// §1 Dark lane explainer: unionBest result carries a non-nil denseLaneStatus
//    when the dense lane is dark. Every dark reason carries an explicit tag:
//    - No corpus: "dark:noCorpus".
//    - Corpus present, empty/nil query: "dark:emptyQuery".
//    - Corpus + query, but lane dark: "dark:noFloatRows", "dark:providerOptOut", etc.
//    - Lane ran and returned hits: nil (the ONLY nil case).
// §2 Dark lane counter: glk.recall.dense_lane_dark counter moves when lane is
//    dark in a unionBest recall.
// §3 Hit path: denseLaneStatus is nil when the lane ran and produced hits.
// §4 Other modes: locusOnly, corpusOnly (degraded), hybrid carry nil
//    denseLaneStatus (these modes do not attempt the dense float lane).
// §5 Counter not emitted when monitoring is disabled.
// §6 storeError force-proof: full chain assert via _testForceFloatStoreError seam.
//
// §1, §2 and §5 (the monitoring-off case in the §2 suite) live in this file.
// §3 and §4 live in DenseLaneHappyPathTests.swift and DenseLaneOtherModesTests.swift,
// §6 in DenseLaneStoreErrorTests.swift; the wing-lexicon settle and derived-signal
// census suites in WingLexiconSettleAccountingTests.swift and DerivedSignalCensusLaneTests.swift;
// the drain-lane and empty-reindex suites in DerivedSignalDrainLaneTests.swift and
// EmptyReindexDrainStatusTests.swift; the signal-log suite (RecallSignalLogTests.swift) is in
// the integration group. This file and DerivedSignalDrainLaneTests share
// openEstateWithDeterministicCorpusNoIngest (its own file in this test module);
// openEstateWithFloatCorpusAndIngest and recallAllActive are in GeniusLocusKitTestSupport.
//
// INTELLECTUS LOCK: all tests that toggle Intellectus or call GLK methods that
// cross telemetry emit sites (open, recall) hold withIntellectusLock for their
// entire duration.

import Testing
import IntellectusLib
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

// MARK: - §1 Dark lane explainer

@Suite("§1 DenseLaneStatus — explainer marker in GLKRecallResult", .serialized)
struct DenseLaneExplainerTests {

    /// unionBest with no corpus registered: dense lane was never attempted →
    /// denseLaneStatus must carry "dark:noCorpus" so callers can distinguish
    /// "lane never attempted" from "lane ran and returned hits" (nil).
    @Test("denseLaneStatus is dark:noCorpus when no corpus is registered")
    func denseLaneStatusDarkNoCorpusWhenNoCorpus() async throws {
        let (kit, handle) = try await openBareEstate()
        let request = GLKRecallRequest(
            frame: recallAllActive(),
            mode: .unionBest,
            scoring: .rrf,
            limit: 5,
            fallback: .failClosed,
            queryText: "dense float lane test",
            origin: .internal
        )
        let result = try await kit.recall(handle, request, now: testSupportEstateInstant)
        #expect(result.denseLaneStatus == "dark:noCorpus",
            "denseLaneStatus must be 'dark:noCorpus' when no corpus is registered; got '\(result.denseLaneStatus ?? "nil")'")
    }

    /// unionBest with no corpus + empty query → denseLaneStatus must be
    /// "dark:noCorpus" (the no-corpus check fires first; same outer guard).
    @Test("denseLaneStatus is dark:noCorpus when no corpus and empty query text")
    func denseLaneStatusDarkNoCorpusEmptyQuery() async throws {
        let (kit, handle) = try await openBareEstate()
        let request = GLKRecallRequest(
            frame: recallAllActive(),
            mode: .unionBest,
            scoring: .rrf,
            limit: 5,
            fallback: .failClosed,
            queryText: "",   // empty query
            origin: .internal
        )
        let result = try await kit.recall(handle, request, now: testSupportEstateInstant)
        #expect(result.denseLaneStatus == "dark:noCorpus",
            "denseLaneStatus must be 'dark:noCorpus' when no corpus (no-corpus check fires first); got '\(result.denseLaneStatus ?? "nil")'")
    }

    /// unionBest with corpus registered but query text nil → denseLaneStatus
    /// must be "dark:emptyQuery" so callers can distinguish "lane never
    /// attempted due to missing query" from "lane ran and returned hits".
    @Test("denseLaneStatus is dark:emptyQuery when corpus registered and query text is nil")
    func denseLaneStatusDarkEmptyQueryWhenQueryTextNil() async throws {
        let (kit, handle) = try await openEstateWithDeterministicCorpusNoIngest()
        let request = GLKRecallRequest(
            frame: recallAllActive(),
            mode: .unionBest,
            scoring: .rrf,
            limit: 5,
            fallback: .failClosed,
            queryText: nil,  // no query text
            origin: .internal
        )
        let result = try await kit.recall(handle, request, now: testSupportEstateInstant)
        #expect(result.denseLaneStatus == "dark:emptyQuery",
            "denseLaneStatus must be 'dark:emptyQuery' when corpus registered but no query; got '\(result.denseLaneStatus ?? "nil")'")
    }

    /// unionBest with a deterministic corpus + nothing indexed: corpus is registered, the
    /// lane is attempted, embedFloat succeeds but no float rows exist →
    /// denseLaneStatus must carry "dark:noFloatRows".
    @Test("denseLaneStatus is dark:noFloatRows when corpus registered but no float rows")
    func denseLaneStatusDarkNoFloatRowsWhenEmptyCorpus() async throws {
        let (kit, handle) = try await openEstateWithDeterministicCorpusNoIngest()
        let request = GLKRecallRequest(
            frame: recallAllActive(),
            mode: .unionBest,
            scoring: .rrf,
            limit: 5,
            fallback: .failClosed,
            queryText: "dense float lane test",
            origin: .internal
        )
        let result = try await kit.recall(handle, request, now: testSupportEstateInstant)

        // The deterministic provider embeds the query to 32 floats but the store
        // has no indexed documents → .unavailableNoFloatRows → "dark:noFloatRows".
        #expect(result.denseLaneStatus == "dark:noFloatRows",
            "denseLaneStatus must be 'dark:noFloatRows' for empty corpus; got '\(result.denseLaneStatus ?? "nil")'")
    }
}

// MARK: - §2 Dark lane counter

@Suite("§2 DenseLaneStatus — glk.recall.dense_lane_dark counter", .serialized)
struct DenseLaneCounterTests {

    /// glk.recall.dense_lane_dark must be emitted when the lane is dark in a
    /// unionBest recall with monitoring enabled.
    @Test("dense_lane_dark counter moves when lane is dark in unionBest")
    func denseLaneDarkCounterMovesWhenDark() async throws {
        try await withIntellectusLock {
            let sink = CapturingSink()
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(true)
            defer {
                Intellectus.setEnabled(false)
                Intellectus.install(sink: NoOpSink.shared)
            }

            let (kit, handle) = try await openEstateWithDeterministicCorpusNoIngest()
            let request = GLKRecallRequest(
                frame: recallAllActive(),
                mode: .unionBest,
                scoring: .rrf,
                limit: 5,
                fallback: .failClosed,
                queryText: "dense float lane test",
                origin: .internal
            )
            _ = try await kit.recall(handle, request, now: testSupportEstateInstant)

            let darkCount = sink.count(name: "glk.recall.dense_lane_dark")
            #expect(darkCount >= 1,
                "glk.recall.dense_lane_dark must be emitted at least once; got \(darkCount)")

            // corpus.float_lane.dark_no_rows must also have been emitted by CorpusKit.
            let ckDarkRows = sink.count(name: "corpus.float_lane.dark_no_rows")
            #expect(ckDarkRows >= 1,
                "corpus.float_lane.dark_no_rows must be emitted by CorpusKit; got \(ckDarkRows)")
        }
    }

    /// When monitoring is disabled, dense_lane_dark must NOT be emitted.
    @Test("dense_lane_dark counter not emitted when monitoring is disabled")
    func denseLaneDarkCounterNotEmittedWhenMonitoringOff() async throws {
        try await withIntellectusLock {
            let sink = CapturingSink()
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(false)
            defer {
                Intellectus.install(sink: NoOpSink.shared)
            }

            let (kit, handle) = try await openEstateWithDeterministicCorpusNoIngest()
            let request = GLKRecallRequest(
                frame: recallAllActive(),
                mode: .unionBest,
                scoring: .rrf,
                limit: 5,
                fallback: .failClosed,
                queryText: "test",
                origin: .internal
            )
            _ = try await kit.recall(handle, request, now: testSupportEstateInstant)

            let darkCount = sink.count(name: "glk.recall.dense_lane_dark")
            #expect(darkCount == 0,
                "dense_lane_dark must not be emitted when monitoring is disabled; got \(darkCount)")
        }
    }
}
