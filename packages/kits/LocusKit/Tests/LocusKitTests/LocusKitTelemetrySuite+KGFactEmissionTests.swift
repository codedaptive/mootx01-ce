// LocusKitTelemetrySuite+KGFactEmissionTests.swift
// The §4 KGFact emissions suite of LocusKitTelemetrySuite.

import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

extension LocusKitTelemetrySuite {
    // MARK: - §4 KGFact emissions

    @Suite("§4 LocusKitTelemetry — KGFact emissions", .scratchDirectory)
    struct KGFactEmissionTests {

        /// addKGFact emits add_count when monitoring is ON.
        @Test("addKGFact emits kgfact.add_count when enabled")
        func addKGFactEmitsAddCount() async throws {
            try await withIntellectusLock {
                let store = try await makeInMemoryStore()
                let estateTag = await store.estateUuid.uuidString
                // Insert the drawer first (monitoring off for setup).
                try await store.addDrawer(sampleDrawer(), now: Date(timeIntervalSince1970: 1_000_000))

                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                try await store.addKGFact(sampleKGFact())

                let addCount = sink.count(named: "locuskit.kgfact.add_count", forEstate: estateTag)
                #expect(addCount == 1,
                    "addKGFact must emit exactly 1 kgfact.add_count for this estate; got \(addCount)")
            }
        }

        /// kgFacts(forDrawerID:) emits query_result_count with query="drawer".
        @Test("kgFacts(forDrawerID:) emits query_result_count with query=drawer")
        func kgFactsForDrawerEmitsResultCount() async throws {
            try await withIntellectusLock {
                let store = try await makeInMemoryStore()
                let estateTag = await store.estateUuid.uuidString
                let drawer = sampleDrawer()
                try await store.addDrawer(drawer, now: Date(timeIntervalSince1970: 1_000_000))
                try await store.addKGFact(sampleKGFact(id: "f1"))
                try await store.addKGFact(sampleKGFact(id: "f2"))

                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                let facts = try await store.kgFacts(forDrawerID: TestStorage.tid("d1"))

                guard let sample = sink.metrics(named: "locuskit.kgfact.query_result_count", forEstate: estateTag).first,
                      case let .metric(_, value, tags, _) = sample else {
                    Issue.record("no estate-filtered kgfact.query_result_count emitted")
                    return
                }
                #expect(tags["query"] == "drawer",
                    "kgFacts(forDrawerID:) must tag query='drawer'; got \(tags["query"] ?? "nil")")
                #expect(value == Double(facts.count),
                    "query_result_count must equal fact count; got \(value), expected \(facts.count)")
            }
        }

        /// allKGFacts emits query_result_count with query="all".
        @Test("allKGFacts emits query_result_count with query=all")
        func allKGFactsEmitsResultCountAll() async throws {
            try await withIntellectusLock {
                let store = try await makeInMemoryStore()
                let estateTag = await store.estateUuid.uuidString
                let drawer = sampleDrawer()
                try await store.addDrawer(drawer, now: Date(timeIntervalSince1970: 1_000_000))
                try await store.addKGFact(sampleKGFact(id: "g1"))

                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                _ = try await store.allKGFacts()

                guard let sample = sink.metrics(named: "locuskit.kgfact.query_result_count", forEstate: estateTag).first,
                      case let .metric(_, _, tags, _) = sample else {
                    Issue.record("no estate-filtered kgfact.query_result_count emitted for allKGFacts")
                    return
                }
                #expect(tags["query"] == "all",
                    "allKGFacts must tag query='all'; got \(tags["query"] ?? "nil")")
            }
        }
    }
}
