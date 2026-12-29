// LocusKitTelemetrySuite+DisabledGateTests.swift
// The §1 disabled-gate suite of LocusKitTelemetrySuite.

import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

extension LocusKitTelemetrySuite {
    // MARK: - §1 Disabled gate

    @Suite("§1 LocusKitTelemetry — disabled gate", .scratchDirectory)
    struct DisabledGateTests {

        /// When monitoring is OFF, addDrawer emits nothing.
        @Test("addDrawer emits no metrics when monitoring is disabled")
        func addDrawerEmitsNothingWhenDisabled() async throws {
            try await withIntellectusLock {
                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(false)
                defer { resetIntellectus() }

                let store = try await makeInMemoryStore()
                let drawer = sampleDrawer()
                try await store.addDrawer(drawer, now: Date(timeIntervalSince1970: 1_000_000))

                #expect(sink.count == 0,
                    "addDrawer() must not emit when monitoring is disabled")
            }
        }

        /// When monitoring is OFF, drawersIn emits nothing.
        @Test("drawersIn emits no metrics when monitoring is disabled")
        func drawersInEmitsNothingWhenDisabled() async throws {
            try await withIntellectusLock {
                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(false)
                defer { resetIntellectus() }

                let store = try await makeInMemoryStore()
                _ = try await store.drawersIn(wing: "wing-tel")

                #expect(sink.count == 0,
                    "drawersIn() must not emit when monitoring is disabled")
            }
        }

        /// When monitoring is OFF, addKGFact emits nothing.
        @Test("addKGFact emits no metrics when monitoring is disabled")
        func addKGFactEmitsNothingWhenDisabled() async throws {
            try await withIntellectusLock {
                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(false)
                defer { resetIntellectus() }

                let store = try await makeInMemoryStore()
                let drawer = sampleDrawer()
                try await store.addDrawer(drawer, now: Date(timeIntervalSince1970: 1_000_000))
                let fact = sampleKGFact()
                // Reset count after addDrawer to isolate addKGFact
                Intellectus.install(sink: CapturingSink())
                let sink2 = CapturingSink()
                Intellectus.install(sink: sink2)
                try await store.addKGFact(fact)

                #expect(sink2.count == 0,
                    "addKGFact() must not emit when monitoring is disabled")
            }
        }

        /// When monitoring is OFF, addTunnel emits nothing.
        @Test("addTunnel emits no metrics when monitoring is disabled")
        func addTunnelEmitsNothingWhenDisabled() async throws {
            try await withIntellectusLock {
                let store = try await makeInMemoryStore()
                // Add two drawers first (monitoring off)
                let d1 = sampleDrawer(id: "d1")
                let d2 = sampleDrawer(id: "d2")
                try await store.addDrawer(d1, now: Date(timeIntervalSince1970: 1_000_000))
                try await store.addDrawer(d2, now: Date(timeIntervalSince1970: 1_000_001))

                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(false)
                defer { resetIntellectus() }

                let tunnel = sampleTunnel(sourceId: "d1", targetId: "d2")
                try await store.addTunnel(tunnel)

                #expect(sink.count == 0,
                    "addTunnel() must not emit when monitoring is disabled")
            }
        }
    }
}
