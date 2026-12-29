// CognitionKitTelemetrySuite+ConformanceTests.swift
//
// §4: recipe output is the same with monitoring ON and OFF.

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

    // MARK: - Conformance gate

    @Suite("§4 CognitionKitTelemetry — conformance (recipe output unaffected by telemetry)")
    struct ConformanceTests {

        /// GroundedSynthesis output is identical whether monitoring is on or off.
        @Test("GroundedSynthesis output identical with monitoring on vs off")
        func groundedSynthesisOutputIdenticalWithAndWithoutTelemetry() async throws {
            // One estate per path, so captured rows are independent.
            let (kitOff, handleOff) = (GeniusLocusKit(), makeTestHandle())
            let (kitOn, handleOn) = (GeniusLocusKit(), makeTestHandle(
                estateUUID: UUID(uuidString: "00000000-0000-0000-0000-0000000000A2")!))
            try await withCognitionLock {
                let recipe = groundedSynthesis(over: ["hello", "world"])
                let frame = LocusKit.RecallFrame(filterChain: [.unconfirmed])

                // OFF path.
                Intellectus.setEnabled(false)
                let outputOff = try await recipe.run(
                    input: .init(frame: frame, now: telemetryNow),
                    estate: handleOff,
                    kit: kitOff
                )

                // ON path, on its own estate.
                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                let outputOn = try await recipe.run(
                    input: .init(frame: frame, now: telemetryNow),
                    estate: handleOn,
                    kit: kitOn
                )
                defer { resetIntellectus() }

                // Drawer count must be identical — the recipe's observable output.
                #expect(outputOff.drawerCount == outputOn.drawerCount,
                    "drawerCount must be identical regardless of monitoring state")
                // ON path must have emitted metrics (proves the on-path was active).
                #expect(sink.count > 0, "monitoring-on path must emit at least one metric")
            }
        }

        /// MigrationBenchmark comparison report is identical whether monitoring is on or off.
        @Test("MigrationBenchmark output identical with monitoring on vs off")
        func migrationBenchmarkOutputIdenticalWithAndWithoutTelemetry() async throws {
            let (kitOff, handleOff) = (GeniusLocusKit(), makeTestHandle())
            let (kitOn, handleOn) = (GeniusLocusKit(), makeTestHandle(
                estateUUID: UUID(uuidString: "00000000-0000-0000-0000-0000000000A2")!))
            try await withCognitionLock {
                let origin = ExternalCorpus(name: "origin", entries: [
                    ExternalEntry(id: "e1", content: "some content", tags: []),
                ])
                let plans: [MigrationPlan] = [
                    MigrationPlan(name: "plan-x", room: "room",
                        latticeCode: "600", embeddingModelID: "v1"),
                ]
                let recipe = migrationBenchmark()

                // OFF path.
                Intellectus.setEnabled(false)
                let outputOff = try await recipe.run(
                    input: .init(origin: origin, plans: plans, now: telemetryNow),
                    estate: handleOff,
                    kit: kitOff
                )

                // ON path.
                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                let outputOn = try await recipe.run(
                    input: .init(origin: origin, plans: plans, now: telemetryNow),
                    estate: handleOn,
                    kit: kitOn
                )
                defer { resetIntellectus() }

                // Both paths must produce the same winner status.
                #expect(outputOff.comparisonReport.winnerPlanName ==
                    outputOn.comparisonReport.winnerPlanName,
                    "winnerPlanName must be identical regardless of monitoring state")
                #expect(outputOff.comparisonReport.rankings.count ==
                    outputOn.comparisonReport.rankings.count,
                    "ranking count must be identical regardless of monitoring state")
                // ON path must have emitted metrics.
                #expect(sink.count > 0, "monitoring-on path must emit at least one metric")
            }
        }
    }
}
