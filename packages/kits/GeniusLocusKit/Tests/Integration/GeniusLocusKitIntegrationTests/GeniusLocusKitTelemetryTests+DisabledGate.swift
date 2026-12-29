import Foundation
import Testing
import IntellectusLib
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

// GLKTelemetrySuite §1: with monitoring off, open, close, provision and quiesce emit nothing.

extension GLKTelemetrySuite {
    // MARK: - §1 Disabled gate

    @Suite("§1 GLKTelemetry — disabled gate")
    struct DisabledGateTests {

        /// When monitoring is OFF, open() emits no metrics.
        @Test("open emits no metrics when monitoring is disabled")
        func openEmitsNothingWhenDisabled() async throws {
            try await withIntellectusLock {
                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(false)
                defer { resetIntellectus() }

                let kit = GeniusLocusKit()
                let storage = makeStorage()
                _ = try await kit.open(storage: storage, owner: testOwner, now: testSupportEstateInstant)

                #expect(sink.count == 0,
                    "open() must not emit when monitoring is disabled")
            }
        }

        /// When monitoring is OFF, close() emits no metrics.
        @Test("close emits no metrics when monitoring is disabled")
        func closeEmitsNothingWhenDisabled() async throws {
            try await withIntellectusLock {
                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(false)
                defer { resetIntellectus() }

                let kit = GeniusLocusKit()
                let storage = makeStorage()
                let handle = try await kit.open(storage: storage, owner: testOwner, now: testSupportEstateInstant)
                try await kit.close(handle)

                #expect(sink.count == 0,
                    "close() must not emit when monitoring is disabled")
            }
        }

        /// When monitoring is OFF, provision() emits no metrics.
        @Test("provision emits no metrics when monitoring is disabled")
        func provisionEmitsNothingWhenDisabled() async throws {
            try await withIntellectusLock {
                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(false)
                defer { resetIntellectus() }

                let kit = GeniusLocusKit()
                let storage = makeStorage()
                _ = try await kit.provision(
                    newDatabase: try await newEstateDatabase(storage),
                    storage: storage,
                    owner: testOwner,
                    params: locusOnlyParams(), now: testSupportEstateInstant
                )

                #expect(sink.count == 0,
                    "provision() must not emit when monitoring is disabled")
            }
        }

        /// When monitoring is OFF, quiesce() emits no metrics.
        @Test("quiesce emits no metrics when monitoring is disabled")
        func quiesceEmitsNothingWhenDisabled() async throws {
            try await withIntellectusLock {
                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(false)
                defer { resetIntellectus() }

                let kit = GeniusLocusKit()
                let storage = makeStorage()
                let handle = try await kit.open(storage: storage, owner: testOwner, now: testSupportEstateInstant)
                try await kit.quiesce(handle)

                #expect(sink.count == 0,
                    "quiesce() must not emit when monitoring is disabled")
            }
        }
    }
}
