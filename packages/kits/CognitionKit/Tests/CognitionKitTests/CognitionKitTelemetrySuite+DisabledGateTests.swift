// CognitionKitTelemetrySuite+DisabledGateTests.swift
//
// §1: with monitoring OFF, GroundedSynthesis emits no metric.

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

    // MARK: - Disabled gate

    @Suite("§1 CognitionKitTelemetry — disabled gate")
    struct DisabledGateTests {

        /// When monitoring is OFF, GroundedSynthesis emits no metrics.
        @Test("GroundedSynthesis emits no metrics when monitoring is disabled")
        func groundedSynthesisEmitsNothingWhenDisabled() async throws {
            try await withCognitionLock {
                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(false)
                defer { resetIntellectus() }

                let recipe = groundedSynthesis(over: ["hello world"])
                _ = try await recipe.run(
                    input: .init(frame: LocusKit.RecallFrame(filterChain: [.unconfirmed]), now: telemetryNow),
                    estate: makeTestHandle(),
                    kit: GeniusLocusKit()
                )

                #expect(sink.count == 0,
                    "GroundedSynthesis must not emit when monitoring is disabled; got \(sink.count)")
            }
        }
    }
}
