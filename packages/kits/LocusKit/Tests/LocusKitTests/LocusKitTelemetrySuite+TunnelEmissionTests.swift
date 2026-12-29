// LocusKitTelemetrySuite+TunnelEmissionTests.swift
// The §5 tunnel emissions suite of LocusKitTelemetrySuite.

import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

extension LocusKitTelemetrySuite {
    // MARK: - §5 Tunnel emissions

    @Suite("§5 LocusKitTelemetry — tunnel emissions", .scratchDirectory)
    struct TunnelEmissionTests {

        /// addTunnel emits add_count when monitoring is ON.
        @Test("addTunnel emits tunnel.add_count when enabled")
        func addTunnelEmitsAddCount() async throws {
            try await withIntellectusLock {
                let store = try await makeInMemoryStore()
                let estateTag = await store.estateUuid.uuidString
                let d1 = sampleDrawer(id: "t1")
                let d2 = sampleDrawer(id: "t2")
                try await store.addDrawer(d1, now: Date(timeIntervalSince1970: 1_000_000))
                try await store.addDrawer(d2, now: Date(timeIntervalSince1970: 1_000_001))

                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                let tunnel = sampleTunnel(sourceId: "t1", targetId: "t2")
                try await store.addTunnel(tunnel)

                let addCount = sink.count(named: "locuskit.tunnel.add_count", forEstate: estateTag)
                #expect(addCount == 1,
                    "addTunnel must emit exactly 1 tunnel.add_count for this estate; got \(addCount)")
            }
        }

        /// Two addTunnel calls on the same store emit two add_count metrics.
        @Test("two addTunnel calls emit two tunnel.add_count metrics")
        func twoTunnelCallsEmitTwo() async throws {
            try await withIntellectusLock {
                let store = try await makeInMemoryStore()
                let estateTag = await store.estateUuid.uuidString
                let d1 = sampleDrawer(id: "u1")
                let d2 = sampleDrawer(id: "u2")
                let d3 = sampleDrawer(id: "u3")
                try await store.addDrawer(d1, now: Date(timeIntervalSince1970: 1_000_000))
                try await store.addDrawer(d2, now: Date(timeIntervalSince1970: 1_000_001))
                try await store.addDrawer(d3, now: Date(timeIntervalSince1970: 1_000_002))

                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                try await store.addTunnel(sampleTunnel(sourceId: "u1", targetId: "u2"))
                try await store.addTunnel(sampleTunnel(sourceId: "u2", targetId: "u3"))

                let tunnelCount = sink.count(named: "locuskit.tunnel.add_count", forEstate: estateTag)
                #expect(tunnelCount == 2,
                    "two addTunnel calls must emit 2 tunnel.add_count for estate \(estateTag); got \(tunnelCount)")
            }
        }
    }
}
