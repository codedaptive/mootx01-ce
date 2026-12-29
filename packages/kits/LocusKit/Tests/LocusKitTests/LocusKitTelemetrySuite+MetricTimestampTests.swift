// LocusKitTelemetrySuite+MetricTimestampTests.swift
// The §9 metric timestamps suite of LocusKitTelemetrySuite.
// Over 150 lines: one behaviour's tests in one nested suite.

import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

extension LocusKitTelemetrySuite {
    // MARK: - §9 Metric timestamps

    @Suite("§9 LocusKitTelemetry — metric timestamps", .scratchDirectory)
    struct MetricTimestampTests {

        /// addKGFact's add_count is stamped with the fact's own filedAt in epoch seconds.
        /// The fixture is 1_700_000_000.5 s, which is 1700000000500 ms, so a raw-millisecond
        /// conversion, or a wall-clock read at emission, fails the exact comparison.
        @Test("kg_fact_add_uses_filed_at_timestamp")
        func kg_fact_add_uses_filed_at_timestamp() async throws {
            try await withIntellectusLock {
                let fixture = try await makeTreeFixture()
                let estateTag = await fixture.store.estateUuid.uuidString
                // The source drawer is filed before the sink is installed, so the sink sees only the fact add.
                try await fixture.store.addDrawer(treeDrawer("d1", under: fixture.roomNodeID), now: TestInstant.now)
                let fact = sampleKGFact(id: "ts-fact", drawerID: "d1",
                                        filedAt: Date(timeIntervalSince1970: 1_700_000_000.5))

                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                try await fixture.store.addKGFact(fact)

                expectSingleMetricTs(sink, name: "locuskit.kgfact.add_count", estateTag: estateTag,
                                     ts: 1_700_000_000.5, source: "the fact's filedAt in epoch seconds",
                                     verb: "DrawerStore.addKGFact")
            }
        }

        /// addTunnel's add_count is stamped with the tunnel's own filedAt in epoch seconds.
        /// The fixture is 1_700_000_000.5 s, so a raw-millisecond conversion or a wall-clock
        /// read at emission fails the exact comparison.
        @Test("tunnel_add_uses_filed_at_timestamp")
        func tunnel_add_uses_filed_at_timestamp() async throws {
            try await withIntellectusLock {
                let fixture = try await makeTreeFixture()
                let estateTag = await fixture.store.estateUuid.uuidString
                // Both endpoints are filed before the sink is installed, so the sink sees only the tunnel add.
                try await fixture.store.addDrawer(treeDrawer("t1", under: fixture.roomNodeID), now: TestInstant.now)
                try await fixture.store.addDrawer(treeDrawer("t2", under: fixture.roomNodeID), now: TestInstant.now)
                let tunnel = sampleTunnel(sourceId: "t1", targetId: "t2",
                                          filedAt: Date(timeIntervalSince1970: 1_700_000_000.5))

                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                try await fixture.store.addTunnel(tunnel)

                expectSingleMetricTs(sink, name: "locuskit.tunnel.add_count", estateTag: estateTag,
                                     ts: 1_700_000_000.5, source: "the tunnel's filedAt in epoch seconds",
                                     verb: "DrawerStore.addTunnel")
            }
        }

        /// Each drawer read emits its query metrics with a wall-clock ts inside that read's
        /// own window. Covers the wing label (empty and non-empty), the wing_room label
        /// (missing room and present room, both early-return and full paths) and the all label.
        @Test("drawer_query_timestamp_in_wall_clock_window")
        func drawer_query_timestamp_in_wall_clock_window() async throws {
            try await withIntellectusLock {
                let fixture = try await makeTreeFixture()
                let estateTag = await fixture.store.estateUuid.uuidString
                try await fixture.store.addDrawer(treeDrawer("w1", under: fixture.roomNodeID), now: TestInstant.now)
                try await fixture.store.addDrawer(treeDrawer("w2", under: fixture.roomNodeID), now: TestInstant.now)
                defer { resetIntellectus() }

                let names = ["locuskit.drawer.query_latency_ms", "locuskit.drawer.query_result_count"]

                let wingEmpty = try await recordRead {
                    _ = try await fixture.store.drawersIn(wing: "wing-missing")
                }
                expectQueryWindow(wingEmpty, names: names, estateTag: estateTag, query: "wing",
                                  verb: "drawersIn(wing:) on a missing wing")

                let wingFull = try await recordRead {
                    _ = try await fixture.store.drawersIn(wing: "wing-tel")
                }
                expectQueryWindow(wingFull, names: names, estateTag: estateTag, query: "wing",
                                  verb: "drawersIn(wing:)")

                let roomEmpty = try await recordRead {
                    _ = try await fixture.store.drawersIn(wing: "wing-tel", room: "room-missing")
                }
                expectQueryWindow(roomEmpty, names: names, estateTag: estateTag, query: "wing_room",
                                  verb: "drawersIn(wing:room:) on a missing room")

                let roomFull = try await recordRead {
                    _ = try await fixture.store.drawersIn(wing: "wing-tel", room: "room-tel")
                }
                expectQueryWindow(roomFull, names: names, estateTag: estateTag, query: "wing_room",
                                  verb: "drawersIn(wing:room:)")

                let all = try await recordRead {
                    _ = try await fixture.store.allDrawers()
                }
                expectQueryWindow(all, names: names, estateTag: estateTag, query: "all",
                                  verb: "allDrawers()")
            }
        }

        /// Each KGFact read emits query_result_count with a wall-clock ts inside that read's
        /// own window. Covers the drawer, all, filtered and timeline labels. The KG query
        /// emitter has one metric, so only query_result_count is checked.
        @Test("kg_fact_query_timestamp_in_wall_clock_window")
        func kg_fact_query_timestamp_in_wall_clock_window() async throws {
            try await withIntellectusLock {
                let fixture = try await makeTreeFixture()
                let estateTag = await fixture.store.estateUuid.uuidString
                try await fixture.store.addDrawer(treeDrawer("d1", under: fixture.roomNodeID), now: TestInstant.now)
                try await fixture.store.addKGFact(sampleKGFact(id: "k1", drawerID: "d1"))
                try await fixture.store.addKGFact(sampleKGFact(id: "k2", drawerID: "d1"))
                defer { resetIntellectus() }

                let names = ["locuskit.kgfact.query_result_count"]

                let forDrawer = try await recordRead {
                    _ = try await fixture.store.kgFacts(forDrawerID: TestStorage.tid("d1"))
                }
                expectQueryWindow(forDrawer, names: names, estateTag: estateTag, query: "drawer",
                                  verb: "kgFacts(forDrawerID:)")

                let all = try await recordRead {
                    _ = try await fixture.store.allKGFacts()
                }
                expectQueryWindow(all, names: names, estateTag: estateTag, query: "all",
                                  verb: "allKGFacts()")

                let filtered = try await recordRead {
                    _ = try await fixture.store.kgFacts(subjectEq: "SubjectA")
                }
                expectQueryWindow(filtered, names: names, estateTag: estateTag, query: "filtered",
                                  verb: "kgFacts(subjectEq:)")

                let timeline = try await recordRead {
                    _ = try await fixture.store.allKGFactsIncludingRetired()
                }
                expectQueryWindow(timeline, names: names, estateTag: estateTag, query: "timeline",
                                  verb: "allKGFactsIncludingRetired()")
            }
        }

        /// With monitoring OFF, no query emits a sample. Every drawer and KG-fact read runs
        /// and returns its rows, so the zero count is not an artefact of reads that never
        /// ran. This test proves the emission gate and nothing about when the timestamp
        /// clock is read. That placement is a property of the call sites, checked by
        /// inspection, and the sink cannot observe it.
        @Test("disabled_queries_emit_no_timestamp_samples")
        func disabled_queries_emit_no_timestamp_samples() async throws {
            try await withIntellectusLock {
                let fixture = try await makeTreeFixture()
                try await fixture.store.addDrawer(treeDrawer("d1", under: fixture.roomNodeID), now: TestInstant.now)
                try await fixture.store.addDrawer(treeDrawer("d2", under: fixture.roomNodeID), now: TestInstant.now)
                try await fixture.store.addKGFact(sampleKGFact(id: "k1", drawerID: "d1"))

                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(false)
                defer { resetIntellectus() }

                let store = fixture.store
                let wing = try await store.drawersIn(wing: "wing-tel")
                let room = try await store.drawersIn(wing: "wing-tel", room: "room-tel")
                let emptyWing = try await store.drawersIn(wing: "wing-missing")
                let emptyRoom = try await store.drawersIn(wing: "wing-tel", room: "room-missing")
                let all = try await store.allDrawers()
                let forDrawer = try await store.kgFacts(forDrawerID: TestStorage.tid("d1"))
                let allFacts = try await store.allKGFacts()
                let filtered = try await store.kgFacts(subjectEq: "SubjectA")
                let timeline = try await store.allKGFactsIncludingRetired()

                #expect(wing.count == 2 && room.count == 2 && all.count == 2,
                        "the drawer reads must return their rows, so the zero-sample result is not an artefact of reads that never ran")
                #expect(emptyWing.isEmpty && emptyRoom.isEmpty,
                        "the empty-wing and missing-room reads must return no rows")
                #expect(forDrawer.count == 1 && allFacts.count == 1 && filtered.count == 1 && timeline.count == 1,
                        "the KG reads must return their rows, so the zero-sample result is not an artefact of reads that never ran")
                #expect(sink.count == 0,
                        "no drawer or KG query may emit a sample while monitoring is disabled; got \(sink.count)")
            }
        }
    }
}
