// LocusKitTelemetrySuite+ConformanceTests.swift
// The §6 conformance suite of LocusKitTelemetrySuite.

import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

extension LocusKitTelemetrySuite {
    // MARK: - §6 Conformance gate

    @Suite("§6 LocusKitTelemetry — conformance (results unaffected by telemetry)", .scratchDirectory)
    struct ConformanceTests {

        /// addDrawer result is identical with monitoring ON and OFF.
        @Test("addDrawer result is identical with monitoring on vs off")
        func addDrawerResultIdenticalWithAndWithoutTelemetry() async throws {
            try await withIntellectusLock {
                let drawer = sampleDrawer(id: "conf1")
                let now = Date(timeIntervalSince1970: 1_000_000)

                // OFF path.
                Intellectus.setEnabled(false)
                let storeOff = try await makeInMemoryStore()
                try await storeOff.addDrawer(drawer, now: now)
                let rowOff = try await storeOff.getDrawer(id: TestStorage.tid("conf1"))

                // ON path.
                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                let storeOn = try await makeInMemoryStore()
                try await storeOn.addDrawer(drawer, now: now)
                let rowOn = try await storeOn.getDrawer(id: TestStorage.tid("conf1"))
                defer { resetIntellectus() }

                // Rows must be identical.
                #expect(rowOff?.id == rowOn?.id,
                    "drawer id must be identical regardless of monitoring state")
                #expect(rowOff?.content == rowOn?.content,
                    "drawer content must be identical regardless of monitoring state")
                #expect(rowOff?.adjectiveBitmap == rowOn?.adjectiveBitmap,
                    "drawer adjectiveBitmap must be identical regardless of monitoring state")
                // ON path emitted metrics (proves the on-path was active).
                #expect(sink.count > 0, "monitoring-on path must emit at least one metric")
            }
        }

        /// drawersIn result is identical with monitoring ON and OFF.
        @Test("drawersIn result is identical with monitoring on vs off")
        func drawersInResultIdentical() async throws {
            try await withIntellectusLock {
                let now = Date(timeIntervalSince1970: 1_000_000)

                // OFF path.
                Intellectus.setEnabled(false)
                let storeOff = try await makeInMemoryStore()
                try await storeOff.addDrawer(sampleDrawer(id: "cr1"), now: now)
                try await storeOff.addDrawer(sampleDrawer(id: "cr2"), now: now)
                let rowsOff = try await storeOff.drawersIn(wing: "wing-tel")

                // ON path.
                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                let storeOn = try await makeInMemoryStore()
                try await storeOn.addDrawer(sampleDrawer(id: "cr1"), now: now)
                try await storeOn.addDrawer(sampleDrawer(id: "cr2"), now: now)
                let rowsOn = try await storeOn.drawersIn(wing: "wing-tel")
                defer { resetIntellectus() }

                #expect(rowsOff.count == rowsOn.count,
                    "drawersIn count must be identical regardless of monitoring state")
                // Compare as sets: row order across two separate stores is not
                // guaranteed to match, so the invariant is set equality.
                #expect(Set(rowsOff.map(\.id)) == Set(rowsOn.map(\.id)),
                    "drawersIn ids must be identical regardless of monitoring state")
                #expect(sink.count > 0, "monitoring-on path must emit at least one metric")
            }
        }
    }
}
