// LocusKitTelemetrySuite+WriteGateTelemetryTests.swift
// The §8 write-gate telemetry suite of LocusKitTelemetrySuite.

import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

extension LocusKitTelemetrySuite {
    // MARK: - §8 Write-gate telemetry

    @Suite("§8 LocusKitTelemetry — write-gate emit", .scratchDirectory)
    struct WriteGateTelemetryTests {

        // Forbidden adjective bitmap: secret (48 << 6 = 0xC00) | exportable (32 << 12 = 0x20000).
        // AuditGate.admit() returns .failure for this combination per I-22.
        private static let forbiddenBitmap: Int64 = 0x20C00

        /// Successful addDrawer emits exactly one gate.admit_count metric when monitoring is ON.
        @Test("gateAdmit emitted on successful addDrawer when monitoring ON")
        func gateAdmitEmittedOnSuccess() async throws {
            try await withIntellectusLock {
                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                let store = try await makeInMemoryStore()
                let estateTag = await store.estateUuid.uuidString
                try await store.addDrawer(sampleDrawer(), now: Date(timeIntervalSince1970: 1_000_000))

                let admits = sink.count(named: "locuskit.gate.admit_count", forEstate: estateTag)
                #expect(admits == 1,
                    "addDrawer must emit 1 gate.admit_count for estate \(estateTag); got \(admits)")
            }
        }

        /// When monitoring is OFF, gate.admit_count is not emitted.
        @Test("gateAdmit NOT emitted when monitoring OFF")
        func gateAdmitSilentWhenDisabled() async throws {
            try await withIntellectusLock {
                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(false)
                defer { resetIntellectus() }

                let store = try await makeInMemoryStore()
                let estateTag = await store.estateUuid.uuidString
                try await store.addDrawer(sampleDrawer(), now: Date(timeIntervalSince1970: 1_000_000))

                let admits = sink.count(named: "locuskit.gate.admit_count", forEstate: estateTag)
                #expect(admits == 0,
                    "gate.admit_count must not emit when monitoring is disabled; got \(admits)")
            }
        }

        /// A drawer with the I-22-violating bitmap causes AuditGate to reject it;
        /// gate.reject_count is emitted before the throw when monitoring is ON.
        @Test("gateReject emitted on forbidden-bitmap addDrawer when monitoring ON")
        func gateRejectEmittedOnForbiddenCapture() async throws {
            try await withIntellectusLock {
                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                let store = try await makeInMemoryStore()
                let estateTag = await store.estateUuid.uuidString

                // secret (48 << 6) | exportable (32 << 12): rejected by AuditGate I-22.
                let forbidden = Drawer(
                    id: TestStorage.tid("forbidden-gate-tel"),
                    content: "gate reject telemetry test",
                    parentNodeId: "test-parent",
                    addedBy: "newton",
                    filedAt: Date(timeIntervalSince1970: 1_000_000),
                    embeddingModelID: "test-model-v1",
                    provenance: 0,
                    adjectiveBitmap: Self.forbiddenBitmap,
                    operationalBitmap: 0
                )
                do {
                    try await store.addDrawer(forbidden, now: Date(timeIntervalSince1970: 1_000_000))
                    Issue.record("expected LocusKitError.invalidContent for forbidden bitmap")
                } catch LocusKitError.invalidContent {
                    // expected — gate rejected the write
                }

                let rejects = sink.count(named: "locuskit.gate.reject_count", forEstate: estateTag)
                #expect(rejects == 1,
                    "gate.reject_count must fire after AuditGate rejection; got \(rejects)")
            }
        }
    }
}
