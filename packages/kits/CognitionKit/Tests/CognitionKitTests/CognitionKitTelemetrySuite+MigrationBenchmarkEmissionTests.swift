// CognitionKitTelemetrySuite+MigrationBenchmarkEmissionTests.swift
// Over 150 lines: one nested suite's tests; the small-files rule starts a new test file past 300 lines.
//
// §3: MigrationBenchmark recipe.run emissions, their step_count and ts, and
// no emission for a disabled monitor or a refused input.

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

    // MARK: - MigrationBenchmark emissions

    @Suite("§3 CognitionKitTelemetry — MigrationBenchmark recipe emissions")
    struct MigrationBenchmarkEmissionTests {

        /// One run call emits exactly two cognitionkit.recipe.run metrics:
        /// one with status "start" and one with status "complete".
        @Test("MigrationBenchmark emits start and complete when monitoring is enabled")
        func runEmitsStartAndComplete() async throws {
            try await withCognitionLock {
                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                let recipe = migrationBenchmark()
                let origin = ExternalCorpus(name: "src", entries: [
                    ExternalEntry(id: "e1", content: "first entry", tags: []),
                    ExternalEntry(id: "e2", content: "second entry", tags: []),
                ])
                let plans: [MigrationPlan] = [
                    MigrationPlan(name: "plan-alpha", room: "r",
                        latticeCode: "600", embeddingModelID: "v1"),
                ]
                _ = try await recipe.run(
                    input: .init(origin: origin, plans: plans, now: telemetryNow),
                    estate: makeTestHandle(),
                    kit: GeniusLocusKit()
                )

                let recipeMetrics = sink.metrics(named: CognitionKitMetrics.recipeRun)
                #expect(recipeMetrics.count == 2,
                    "MigrationBenchmark run must emit exactly 2 metrics; got \(recipeMetrics.count)")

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
                #expect(startTags?["recipe"] == "migration_benchmark",
                    "start metric must tag recipe 'migration_benchmark'")
                #expect(completeTags?["recipe"] == "migration_benchmark",
                    "complete metric must tag recipe 'migration_benchmark'")
            }
        }

        /// The step_count tag on complete equals the plan count.
        @Test("step_count tag equals plan count")
        func stepCountTagMatchesPlanCount() async throws {
            try await withCognitionLock {
                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                let recipe = migrationBenchmark()
                let origin = ExternalCorpus(name: "src", entries: [
                    ExternalEntry(id: "e1", content: "alpha", tags: []),
                ])
                let plans: [MigrationPlan] = [
                    MigrationPlan(name: "plan-a", room: "r", latticeCode: "600", embeddingModelID: "v1"),
                    MigrationPlan(name: "plan-b", room: "r", latticeCode: "600", embeddingModelID: "v1"),
                ]
                _ = try await recipe.run(
                    input: .init(origin: origin, plans: plans, now: telemetryNow),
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
                    #expect(tags["step_count"] == "2",
                        "step_count must equal plan count 2; got \(tags["step_count"] ?? "nil")")
                }
            }
        }

        /// When monitoring is disabled, MigrationBenchmark emits nothing.
        @Test("MigrationBenchmark emits nothing when monitoring is disabled")
        func emitsNothingWhenDisabled() async throws {
            try await withCognitionLock {
                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(false)
                defer { resetIntellectus() }

                let recipe = migrationBenchmark()
                let origin = ExternalCorpus(name: "src", entries: [
                    ExternalEntry(id: "e1", content: "first entry", tags: []),
                ])
                let plans: [MigrationPlan] = [
                    MigrationPlan(name: "plan-alpha", room: "r",
                        latticeCode: "600", embeddingModelID: "v1"),
                ]
                _ = try await recipe.run(
                    input: .init(origin: origin, plans: plans, now: telemetryNow),
                    estate: makeTestHandle(),
                    kit: GeniusLocusKit()
                )

                #expect(sink.count == 0,
                    "MigrationBenchmark must not emit when monitoring is disabled; got \(sink.count)")
            }
        }

        /// A refused input emits no recipe.run event even with monitoring on: the
        /// start metric fires only after the precondition checks (SPEC § 11.2).
        /// Twin of Rust `migration_benchmark_no_emit_when_empty_plans`.
        @Test("MigrationBenchmark emits nothing when plans is empty")
        func migrationBenchmarkNoEmitWhenEmptyPlans() async throws {
            try await withCognitionLock {
                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                let origin = ExternalCorpus(name: "src", entries: [
                    ExternalEntry(id: "e1", content: "content", tags: []),
                ])
                await #expect(throws: RecipeError.insufficientBranches(minimum: 1, provided: 0)) {
                    try await migrationBenchmark().run(
                        input: .init(origin: origin, plans: [], now: telemetryNow),
                        estate: makeTestHandle(), kit: GeniusLocusKit())
                }
                #expect(sink.metrics(named: CognitionKitMetrics.recipeRun).isEmpty)
            }
        }

        /// Over-cap plans are refused before the start metric too.
        /// Twin of Rust `migration_benchmark_no_emit_when_too_many_plans`.
        @Test("MigrationBenchmark emits nothing when plans exceed the cap")
        func migrationBenchmarkNoEmitWhenTooManyPlans() async throws {
            try await withCognitionLock {
                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                let origin = ExternalCorpus(name: "src", entries: [
                    ExternalEntry(id: "e1", content: "content", tags: []),
                ])
                let plans = (0...MigrationBenchmark.maxPlans).map {
                    MigrationPlan(name: "plan-\($0)", room: "r", latticeCode: "600", embeddingModelID: "v1")
                }
                await #expect(throws: RecipeError.tooManyPlans(
                    count: MigrationBenchmark.maxPlans + 1, maximum: MigrationBenchmark.maxPlans)) {
                    try await migrationBenchmark().run(
                        input: .init(origin: origin, plans: plans, now: telemetryNow),
                        estate: makeTestHandle(), kit: GeniusLocusKit())
                }
                #expect(sink.metrics(named: CognitionKitMetrics.recipeRun).isEmpty)
            }
        }

        /// MigrationBenchmark stamps its recipe.run start and complete `ts` with the
        /// caller's `now`, in epoch seconds (SPEC § 11.1). The run reads no clock, so
        /// both paired events must equal `telemetryNow.timeIntervalSince1970`. Each
        /// benchmark report's `evaluatedAt` must equal `telemetryNow` too, so the
        /// report timestamp also comes from the caller.
        @Test("MigrationBenchmark stamps recipe.run ts and evaluatedAt with the caller's now")
        func migrationBenchmarkRecipeRunTsIsCallerNowInSeconds() async throws {
            try await withCognitionLock {
                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                let recipe = migrationBenchmark()
                let origin = ExternalCorpus(name: "src", entries: [
                    ExternalEntry(id: "e1", content: "first entry", tags: []),
                ])
                let plans: [MigrationPlan] = [
                    MigrationPlan(name: "plan-alpha", room: "r",
                        latticeCode: "600", embeddingModelID: "v1"),
                ]
                let output = try await recipe.run(
                    input: .init(origin: origin, plans: plans, now: telemetryNow),
                    estate: makeTestHandle(),
                    kit: GeniusLocusKit()
                )

                var stamps: [String: Double] = [:]
                for sample in sink.metrics(named: CognitionKitMetrics.recipeRun) {
                    guard case let .metric(_, _, tags, ts) = sample,
                          tags["recipe"] == "migration_benchmark",
                          let status = tags["status"],
                          status == "start" || status == "complete" else { continue }
                    stamps[status] = ts
                }
                let expected = telemetryNow.timeIntervalSince1970
                #expect(stamps["start"] == expected,
                    "migration_benchmark start ts must be the caller's now \(expected); got \(String(describing: stamps["start"]))")
                #expect(stamps["complete"] == expected,
                    "migration_benchmark complete ts must be the caller's now \(expected); got \(String(describing: stamps["complete"]))")

                #expect(!output.benchmarkReports.isEmpty,
                    "run must produce at least one benchmark report")
                for (index, report) in output.benchmarkReports.enumerated() {
                    #expect(report.evaluatedAt == telemetryNow,
                        "benchmarkReports[\(index)].evaluatedAt must be the caller's now; got \(report.evaluatedAt)")
                }
            }
        }
    }
}
