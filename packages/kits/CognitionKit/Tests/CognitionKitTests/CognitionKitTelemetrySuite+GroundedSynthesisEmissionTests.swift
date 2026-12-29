// CognitionKitTelemetrySuite+GroundedSynthesisEmissionTests.swift
// §2: GroundedSynthesis recipe.run emissions, their step_count and their ts.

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

    // MARK: - GroundedSynthesis emissions

    @Suite("§2 CognitionKitTelemetry — GroundedSynthesis recipe emissions")
    struct GroundedSynthesisEmissionTests {

        /// One run call emits exactly two cognitionkit.recipe.run metrics:
        /// one with status "start" and one with status "complete".
        @Test("GroundedSynthesis emits start and complete when monitoring is enabled")
        func runEmitsStartAndComplete() async throws {
            try await withCognitionLock {
                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                let recipe = groundedSynthesis(over: ["hello world"])
                _ = try await recipe.run(
                    input: .init(frame: LocusKit.RecallFrame(filterChain: [.unconfirmed]), now: telemetryNow),
                    estate: makeTestHandle(),
                    kit: GeniusLocusKit()
                )

                let recipeMetrics = sink.metrics(named: CognitionKitMetrics.recipeRun)
                #expect(recipeMetrics.count == 2,
                    "run must emit exactly 2 cognitionkit.recipe.run metrics; got \(recipeMetrics.count)")

                var startTags: [String: String]? = nil
                var completeTags: [String: String]? = nil
                for sample in recipeMetrics {
                    if case let .metric(_, _, tags, _) = sample {
                        if tags["status"] == "start" { startTags = tags }
                        if tags["status"] == "complete" { completeTags = tags }
                    }
                }
                #expect(startTags != nil, "must have a 'start' metric")
                #expect(completeTags != nil, "must have a 'complete' metric")
                #expect(startTags?["recipe"] == "grounded_synthesis",
                    "start metric must tag recipe 'grounded_synthesis'")
                #expect(completeTags?["recipe"] == "grounded_synthesis",
                    "complete metric must tag recipe 'grounded_synthesis'")
            }
        }

        /// Two run calls emit four cognitionkit.recipe.run metrics total.
        @Test("two GroundedSynthesis runs emit four recipe.run metrics")
        func twoRunsEmitFourMetrics() async throws {
            try await withCognitionLock {
                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                let recipe = groundedSynthesis(over: ["hello world"])
                let handle = makeTestHandle()
                let kit = GeniusLocusKit()
                let frame = LocusKit.RecallFrame(filterChain: [.unconfirmed])
                _ = try await recipe.run(input: .init(frame: frame, now: telemetryNow), estate: handle, kit: kit)
                _ = try await recipe.run(input: .init(frame: frame, now: telemetryNow), estate: handle, kit: kit)

                // Count only CognitionKit recipe.run metrics, the category
                // under test. Both runs emit start+complete = 4 total.
                let recipeMetrics = sink.metrics(named: CognitionKitMetrics.recipeRun)
                #expect(recipeMetrics.count == 4,
                    "two runs must emit 4 cognitionkit.recipe.run metrics; got \(recipeMetrics.count)")
            }
        }

        /// The step_count tag on complete equals the number of recalled drawers.
        @Test("step_count tag equals recalled drawer count")
        func stepCountTagMatchesDrawerCount() async throws {
            try await withCognitionLock {
                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                let recipe = groundedSynthesis(over: ["hello", "world", "test"])
                let output = try await recipe.run(
                    input: .init(frame: LocusKit.RecallFrame(filterChain: [.unconfirmed]), now: telemetryNow),
                    estate: makeTestHandle(),
                    kit: GeniusLocusKit()
                )

                let complete = sink.metrics(named: CognitionKitMetrics.recipeRun).first {
                    if case let .metric(_, _, tags, _) = $0 { return tags["status"] == "complete" }
                    return false
                }
                guard let complete else {
                    Issue.record("no complete metric emitted"); return
                }
                if case let .metric(_, _, tags, _) = complete {
                    #expect(tags["step_count"] == "\(output.drawerCount)",
                        "step_count must equal drawer count; got \(tags["step_count"] ?? "nil")")
                }
            }
        }

        /// Pins the cognitionkit.recipe.run `ts` stamp to the caller's `now` in epoch
        /// SECONDS (SPEC § 11.1). GroundedSynthesis takes its start time from
        /// `input.now`, so both paired events must equal
        /// `telemetryNow.timeIntervalSince1970` exactly. A wall-clock read stamps the
        /// current time and fails that equality. A stamp in milliseconds is about
        /// 1000x larger and fails it too. Swift twin of the Rust gate
        /// grounded_synthesis_recipe_run_ts_is_caller_now_in_seconds.
        @Test("GroundedSynthesis stamps recipe.run ts with the caller's now in epoch seconds")
        func groundedSynthesisRecipeRunTsIsCallerNowInSeconds() async throws {
            try await withCognitionLock {
                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                _ = try await groundedSynthesis(over: ["hello world"]).run(
                    input: .init(frame: LocusKit.RecallFrame(filterChain: [.unconfirmed]), now: telemetryNow),
                    estate: makeTestHandle(),
                    kit: GeniusLocusKit()
                )

                var stamps: [String: Double] = [:]
                for sample in sink.metrics(named: CognitionKitMetrics.recipeRun) {
                    guard case let .metric(_, _, tags, ts) = sample,
                          tags["recipe"] == "grounded_synthesis",
                          let status = tags["status"],
                          status == "start" || status == "complete" else { continue }
                    stamps[status] = ts
                }
                let expected = telemetryNow.timeIntervalSince1970
                #expect(stamps["start"] == expected,
                    "recipe.run start ts must be the caller's now \(expected); got \(String(describing: stamps["start"]))")
                #expect(stamps["complete"] == expected,
                    "recipe.run complete ts must be the caller's now \(expected); got \(String(describing: stamps["complete"]))")
            }
        }
    }
}
