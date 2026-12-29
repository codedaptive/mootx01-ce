// Corpus+FloatLane.swift
//
// The whole-record dense float query surface of the legacy `Corpus` actor:
// the single-signal nearest recall over the stored float rows (vectorIndex 1),
// the forced store-error test seam and the float-lane logger. The per-signal
// recall and the discrimination signal are in the `Corpus+FloatLane*.swift`
// and `Corpus+floatNearest.swift` siblings.
//
// The engine members these extensions read (`slots`, `vectorStore`,
// `chunkSourceMap`, `defaultProvider`, `_forcedFloatError`) are `package`
// visible for exactly this target.

import CorpusKit
import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import SynapseKit

/// OSLog logger (category "CorpusKit"): float-lane store errors are logged
/// so they are never swallowed.
let floatLaneLog = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "CorpusKit")

extension Corpus {

    /// Test-only: force `floatNearest` to return `.storeError(error)` on the next call.
    ///
    /// Intended for tests that need to verify the store-error code path (observable
    /// degradation contract §4). The error is consumed on the first `floatNearest`
    /// call after this is set; subsequent calls behave normally.
    ///
    /// Never call this in production code. Marked `internal` so it is visible to
    /// `@testable import CorpusKit` test suites and invisible to callers outside the module.
    func _testForceFloatStoreError(_ error: Error) {
        _forcedFloatError = error
    }

    /// Dense float nearest-neighbour recall: embed `query` to its
    /// pooled float vector and rank stored chunks by cosine over the in-house
    /// `FloatBruteForceIndex`. Returns a `FloatLaneOutcome` that is always
    /// observable — dark lanes carry a typed reason, store errors are logged
    /// and counted, never swallowed.
    ///
    /// Ranking is by cosine because cosine is scale-invariant: an answer
    /// statement ranks above a near-duplicate of the question. The 256-bit
    /// SimHash-Hamming lane does not give that ordering.
    ///
    /// **Degradation contract:** this method never throws. A dark lane is
    /// represented as `.unavailableProviderOptOut`, `.unavailableNoFloatRows`,
    /// or `.emptyQuery` — all expected outcomes. `.storeError` is NOT expected:
    /// the error is logged (OSLog "CorpusKit") and emitted as
    /// `corpus.float_lane.store_error` telemetry before returning so the
    /// failure is always observable. The query continues on other lanes.
    ///
    /// **Telemetry** (off by default — single `Atomic<Bool>` load when disabled):
    /// - `corpus.float_lane.hit`           — lane ran and returned ≥1 result.
    /// - `corpus.float_lane.dark_provider` — provider opted out.
    /// - `corpus.float_lane.dark_no_rows`  — no float rows stored.
    /// - `corpus.float_lane.store_error`   — unexpected store failure.
    ///
    /// - Parameters:
    ///   - query: the query text.
    ///   - limit: maximum number of matches.
    /// - Returns: a `FloatLaneOutcome` describing the result.
    public func floatNearest(query: String, limit: Int) async -> FloatLaneOutcome {
        guard limit > 0, !query.isEmpty else {
            // Empty query or zero limit — no telemetry: this is a no-op call.
            return .emptyQuery
        }

        // Test-only hook: if a forced error is installed, consume it and return
        // .storeError immediately. This exercises the observable store-error code
        // path without requiring production modifications to the vector store.
        // Both entry points consult the hook: this single-signal path, and the
        // per-signal `floatNearestPerSignal` for its DEFAULT slot (slot 0), so the
        // store-error dark contract is observable through whichever path GLK uses.
        if let forced = _forcedFloatError {
            _forcedFloatError = nil
            floatLaneLog.error("floatNearest: findNearestFloat failed — \(forced, privacy: .public)")
            Intellectus.report(.metric(
                name: "corpus.float_lane.store_error",
                value: 1.0,
                tags: ["kit": "CorpusKit"],
                ts: Date().timeIntervalSince1970
            ))
            return .storeError(forced)
        }

        // Single-signal entry point: run the dense float lane on the DEFAULT
        // signal. The per-provider mechanics live in `floatNearest(provider:…)`
        // so `floatNearestPerSignal` can reuse them unchanged.
        return await floatNearest(provider: defaultProvider, query: query, limit: limit)
    }
}
