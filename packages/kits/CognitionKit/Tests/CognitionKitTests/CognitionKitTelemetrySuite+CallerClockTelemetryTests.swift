// CognitionKitTelemetrySuite+CallerClockTelemetryTests.swift
//
// §5: the caller-supplied now reaches NeuronKit telemetry through Bias.run.

import Foundation
import Testing
import IntellectusLib
import GeniusLocusKit
import LocusKit
import NeuronKit
import PersistenceKit
import PersistenceKitInMemory
@testable import CognitionKit
import CognitionKitTestSupport

extension CognitionKitTelemetrySuite {

    // MARK: - Caller-supplied clock reaches NeuronKit telemetry

    @Suite("§5 CognitionKitTelemetry — caller-supplied now reaches NeuronKit telemetry")
    struct CallerClockTelemetryTests {

        /// G1. Bias.run forwards `now` into NeuronKit.learnedPreference, whose
        /// Bradley-Terry fit emits neuronkit.tournament.bt_update stamped with the
        /// caller's `now`. A recipe that read `Date()` itself would stamp wall-clock
        /// time here and fail the ts assertion. Swift twin of the Rust gate
        /// run_bias_bt_update_ts_is_caller_now_in_seconds
        /// (rust/tests/cognitionkit_telemetry_tests/bias_stamp.rs).
        @Test("Bias.run stamps the Bradley-Terry fit telemetry with the caller's now")
        func runBiasBtUpdateTsIsCallerNowInSeconds() async throws {
            try await withCognitionLock {
                let handle = makeTestHandle()

                // Curation records so the fit has competitors: two "kept" rows
                // the user confirmed (confirmation raw 1 at provenance bits
                // 18-23) and two "dropped" rows withdrawn. Every row is
                // curated, so the unconfirmed active frame finds none.
                let keptNodeId = "kept"
                let confirmed = (0..<2).map { _ in
                    makeTestDrawer(content: "kept row", parentNodeId: keptNodeId,
                                   filedAt: telemetryCaptureNow, provenance: 1 << 18)
                }
                let withdrawn = (0..<2).map { _ in
                    makeTestDrawer(content: "dropped row", parentNodeId: "dropped",
                                   filedAt: telemetryCaptureNow,
                                   adjectiveBitmap: Int64(LocusKit.State.withdrawn.rawValue))
                }
                let reads = RecipeEstateReadsFake(recallFrame: { _, frame in
                    guard frame.filterChain.count == 2 else {
                        throw FakeUnscripted(verb: "recall(frame) \(frame.filterChain)")
                    }
                    switch (frame.filterChain[0], frame.filterChain[1]) {
                    case (.unconfirmed, .state(.active)): return []
                    case (.userConfirmed, .state(.active)): return fakeHydrated(confirmed, frame.hydrationLevel)
                    case (.unconfirmed, .state(.withdrawn)): return fakeHydrated(withdrawn, frame.hydrationLevel)
                    default: throw FakeUnscripted(verb: "recall(frame) \(frame.filterChain)")
                    }
                })

                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                _ = try await Bias.run(
                    reads: reads, handle: handle,
                    reference: [(keptNodeId, 1.0)],
                    now: telemetryNow)

                let fits = sink.metrics(named: "neuronkit.tournament.bt_update")
                #expect(!fits.isEmpty, "the learned-preference fit must emit bt_update")
                for sample in fits {
                    if case let .metric(_, _, _, ts) = sample {
                        #expect(ts == telemetryNow.timeIntervalSince1970,
                            "bt_update must carry the caller's now; got ts \(ts)")
                    }
                }
            }
        }
    }
}
