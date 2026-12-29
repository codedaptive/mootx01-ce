import Foundation
import Testing
import IntellectusLib
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

// GLKTelemetrySuite §7: estate results are identical with monitoring on and off.

extension GLKTelemetrySuite {
    // MARK: - §7 Conformance gate

    @Suite("§7 GLKTelemetry — conformance (results unaffected by telemetry)")
    struct ConformanceTests {

        /// Estate handle and mount state are correct regardless of monitoring.
        @Test("estate handle and mount state identical with monitoring on vs off")
        func estateHandleAndMountStateIdentical() async throws {
            try await withIntellectusLock {
                // OFF path.
                Intellectus.setEnabled(false)
                let kitOff = GeniusLocusKit()
                let storageOff = makeStorage()
                let handleOff = try await kitOff.open(storage: storageOff, owner: testOwner, now: testSupportEstateInstant)
                let mountStateOff = await kitOff.mountState(for: handleOff)

                // ON path.
                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }
                let kitOn = GeniusLocusKit()
                let storageOn = makeStorage()
                let handleOn = try await kitOn.open(storage: storageOn, owner: testOwner, now: testSupportEstateInstant)
                let mountStateOn = await kitOn.mountState(for: handleOn)

                // Mount state must be identical regardless of monitoring.
                #expect(mountStateOff == mountStateOn,
                    "mount state must be identical regardless of monitoring state; off=\(String(describing: mountStateOff)), on=\(String(describing: mountStateOn))")

                // ON path emitted metrics.
                #expect(sink.metricCount(estateID: handleOn.estateUUID) > 0,
                    "monitoring-on path must emit at least one metric for this estate")
            }
        }

        /// provision() output is identical regardless of monitoring.
        @Test("provision params and estate kind correct with monitoring on vs off")
        func provisionResultIdentical() async throws {
            try await withIntellectusLock {
                // OFF path.
                Intellectus.setEnabled(false)
                let kitOff = GeniusLocusKit()
                let storageOff = makeStorage()
                let handleOff = try await kitOff.provision(
                    newDatabase: try await newEstateDatabase(storageOff),
                    storage: storageOff,
                    owner: testOwner,
                    params: locusOnlyParams(name: "ConformanceOff"), now: testSupportEstateInstant
                )
                let mountStateOff = await kitOff.mountState(for: handleOff)

                // ON path.
                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }
                let kitOn = GeniusLocusKit()
                let storageOn = makeStorage()
                let handleOn = try await kitOn.provision(
                    newDatabase: try await newEstateDatabase(storageOn),
                    storage: storageOn,
                    owner: testOwner,
                    params: locusOnlyParams(name: "ConformanceOn"), now: testSupportEstateInstant
                )
                let mountStateOn = await kitOn.mountState(for: handleOn)

                // Results must be identical.
                #expect(mountStateOff == mountStateOn,
                    "provision mount state must be identical regardless of monitoring state")

                // ON path emitted metrics.
                #expect(sink.metricCount(estateID: handleOn.estateUUID) > 0,
                    "monitoring-on provision path must emit at least one metric for this estate")
            }
        }

        /// quiesce() state transition is correct regardless of monitoring.
        @Test("quiesce produces quiesced state with monitoring on vs off")
        func quiesceResultIdentical() async throws {
            try await withIntellectusLock {
                // OFF path.
                Intellectus.setEnabled(false)
                let kitOff = GeniusLocusKit()
                let storageOff = makeStorage()
                let handleOff = try await kitOff.open(storage: storageOff, owner: testOwner, now: testSupportEstateInstant)
                try await kitOff.quiesce(handleOff)
                let mountStateOff = await kitOff.mountState(for: handleOff)

                // ON path.
                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }
                let kitOn = GeniusLocusKit()
                let storageOn = makeStorage()
                let handleOn = try await kitOn.open(storage: storageOn, owner: testOwner, now: testSupportEstateInstant)
                try await kitOn.quiesce(handleOn)
                let mountStateOn = await kitOn.mountState(for: handleOn)

                #expect(mountStateOff == .quiesced,
                    "quiesce must produce .quiesced state on off-path")
                #expect(mountStateOn == .quiesced,
                    "quiesce must produce .quiesced state on on-path")

                // ON path emitted metrics.
                #expect(sink.metricCount(estateID: handleOn.estateUUID) > 0,
                    "monitoring-on quiesce path must emit at least one metric for this estate")
            }
        }
    }
}
