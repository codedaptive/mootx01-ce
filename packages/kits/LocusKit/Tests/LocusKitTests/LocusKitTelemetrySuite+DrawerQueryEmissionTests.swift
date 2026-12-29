// LocusKitTelemetrySuite+DrawerQueryEmissionTests.swift
// The §3 drawer query emissions suite of LocusKitTelemetrySuite.

import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

extension LocusKitTelemetrySuite {
    // MARK: - §3 Drawer query emissions

    @Suite("§3 LocusKitTelemetry — drawer query emissions", .scratchDirectory)
    struct DrawerQueryEmissionTests {

        /// drawersIn(wing:) emits query_latency_ms and query_result_count.
        @Test("drawersIn(wing:) emits query metrics when enabled")
        func drawersInWingEmitsQueryMetrics() async throws {
            try await withIntellectusLock {
                let store = try await makeInMemoryStore()
                let estateTag = await store.estateUuid.uuidString
                try await store.addDrawer(sampleDrawer(id: "q1"), now: Date(timeIntervalSince1970: 1_000_000))
                try await store.addDrawer(sampleDrawer(id: "q2"), now: Date(timeIntervalSince1970: 1_000_001))

                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                let results = try await store.drawersIn(wing: "wing-tel")

                // Filter by estate tag to isolate from concurrent test emissions.
                let latencyCount = sink.count(named: "locuskit.drawer.query_latency_ms", forEstate: estateTag)
                let resultCountCount = sink.count(named: "locuskit.drawer.query_result_count", forEstate: estateTag)
                #expect(latencyCount == 1,
                    "drawersIn(wing:) must emit exactly 1 query_latency_ms for this estate; got \(latencyCount)")
                #expect(resultCountCount == 1,
                    "drawersIn(wing:) must emit exactly 1 query_result_count for this estate")

                // result_count value must match actual drawer count returned.
                guard let countSample = sink.metrics(named: "locuskit.drawer.query_result_count", forEstate: estateTag).first,
                      case let .metric(_, value, _, _) = countSample else {
                    Issue.record("no estate-filtered query_result_count metric emitted")
                    return
                }
                #expect(value == Double(results.count),
                    "query_result_count must equal actual result count; got \(value), expected \(results.count)")
            }
        }

        /// drawersIn(wing:) result_count tag includes "query":"wing".
        @Test("drawersIn(wing:) metric carries query=wing tag")
        func drawersInWingCarriesQueryTag() async throws {
            try await withIntellectusLock {
                let store = try await makeInMemoryStore()
                let estateTag = await store.estateUuid.uuidString

                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                _ = try await store.drawersIn(wing: "wing-tel")

                guard let sample = sink.metrics(named: "locuskit.drawer.query_result_count", forEstate: estateTag).first,
                      case let .metric(_, _, tags, _) = sample else {
                    Issue.record("no estate-filtered query_result_count metric emitted")
                    return
                }
                #expect(tags["query"] == "wing",
                    "drawersIn(wing:) must tag query='wing'; got \(tags["query"] ?? "nil")")
            }
        }

        /// allDrawers emits query_result_count with query="all".
        @Test("allDrawers emits query_result_count with query=all tag")
        func allDrawersEmitsQueryMetrics() async throws {
            try await withIntellectusLock {
                let store = try await makeInMemoryStore()
                let estateTag = await store.estateUuid.uuidString
                try await store.addDrawer(sampleDrawer(id: "all1"), now: Date(timeIntervalSince1970: 1_000_000))

                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                _ = try await store.allDrawers()

                guard let sample = sink.metrics(named: "locuskit.drawer.query_result_count", forEstate: estateTag).first,
                      case let .metric(_, _, tags, _) = sample else {
                    Issue.record("no estate-filtered query_result_count metric emitted for allDrawers")
                    return
                }
                #expect(tags["query"] == "all",
                    "allDrawers must tag query='all'; got \(tags["query"] ?? "nil")")
            }
        }
    }
}
