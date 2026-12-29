// CognitionKitTelemetrySuite+CallerClockRecallTelemetryTests.swift
//
// §5b: the caller-supplied now reaches NeuronKit hybridRecall telemetry, on an
// open in-memory estate.

import Foundation
import Testing
import IntellectusLib
import GeniusLocusKit
import LocusKit
import NeuronKit
import PersistenceKit
import PersistenceKitInMemory
@testable import CognitionKit

extension CognitionKitTelemetrySuite {

    @Suite("§5b CognitionKitTelemetry — caller-supplied now reaches hybridRecall telemetry")
    struct CallerClockRecallTelemetryTests {

        /// G2. GroundedSynthesis forwards `now` into hybridRecall, which emits
        /// neuronkit.recall.candidate_count stamped with the caller's `now`.
        /// The metric is NeuronKit's own, so the run reaches the real
        /// hybridRecall on an open estate: the CK -> NeuronKit caller-now chain.
        // slow: end-to-end product validation (live estate, FDC build)
        @Test("GroundedSynthesis stamps the recall telemetry with the caller's now")
        func groundedSynthesisStampsCallerNow() async throws {
            let (kit, handle) = try await makeEstate(capturing: [
                "hello world", "quantum notes",
            ])
            try await withCognitionLock {
                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                _ = try await GroundedSynthesis().run(
                    input: .init(
                        frame: LocusKit.RecallFrame(filterChain: [.unconfirmed]),
                        now: telemetryNow),
                    estate: handle,
                    kit: kit)

                let recalls = sink.metrics(named: "neuronkit.recall.candidate_count")
                #expect(!recalls.isEmpty, "hybridRecall must emit candidate_count")
                for sample in recalls {
                    if case let .metric(_, _, _, ts) = sample {
                        #expect(ts == telemetryNow.timeIntervalSince1970,
                            "candidate_count must carry the caller's now; got ts \(ts)")
                    }
                }
            }
        }

        /// G3. ShapedRecall's session_hybrid path forwards `now` into hybridRecall,
        /// the same NeuronKit emission G2 checks, reached through the other recipe
        /// entry point, on an open estate for the same reason.
        // slow: end-to-end product validation (live estate, FDC build)
        @Test("ShapedRecall session_hybrid stamps the recall telemetry with the caller's now")
        func shapedRecallSessionHybridStampsCallerNow() async throws {
            let (kit, handle) = try await makeEstate(capturing: [
                "discussion about quantum entanglement",
            ])
            try await withCognitionLock {
                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                _ = try await ShapedRecall().run(
                    input: .init(
                        query: "quantum",
                        preset: "session_hybrid",
                        filter: .unconfirmed,
                        limit: 10,
                        now: telemetryNow),
                    estate: handle,
                    kit: kit)

                let recalls = sink.metrics(named: "neuronkit.recall.candidate_count")
                #expect(!recalls.isEmpty, "session_hybrid must reach hybridRecall and emit candidate_count")
                for sample in recalls {
                    if case let .metric(_, _, _, ts) = sample {
                        #expect(ts == telemetryNow.timeIntervalSince1970,
                            "session_hybrid candidate_count must carry the caller's now; got ts \(ts)")
                    }
                }
            }
        }
    }
}
