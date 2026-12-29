import Foundation
import Testing
import IntellectusLib
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

// GLKTelemetrySuite §3: provision emits one provision metric tagged with the estate kind.

extension GLKTelemetrySuite {
    // MARK: - §3 Provision emissions

    @Suite("§3 GLKTelemetry — provision emissions")
    struct ProvisionTests {

        /// provision(.locusOnly) emits exactly one provision metric
        /// tagged with kind=LocusOnly.
        @Test("provision emits provision metric with correct kind tag")
        func provisionEmitsMetricWithKindTag() async throws {
            try await withIntellectusLock {
                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                let kit = GeniusLocusKit()
                let storage = makeStorage()
                let handle = try await kit.provision(
                    newDatabase: try await newEstateDatabase(storage),
                    storage: storage,
                    owner: testOwner,
                    params: locusOnlyParams(), now: testSupportEstateInstant
                )

                let provisions = provisionMetrics(in: sink, for: handle)
                #expect(provisions.count == 1,
                    "provision() must emit exactly 1 provision metric; got \(provisions.count)")

                if case let .metric(_, _, tags, _) = provisions.first! {
                    #expect(tags["kind"] == "LocusOnly",
                        "kind tag must be 'LocusOnly'; got \(tags["kind"] ?? "nil")")
                    #expect(tags["estate_id"] == handle.estateUUID.uuidString,
                        "estate_id tag must match the provisioned estate UUID")
                }
            }
        }

        /// provision(.glk) emits a provision metric tagged with kind=GLK.
        @Test("provision(.glk) emits provision metric with kind=GLK")
        func provisionGLKEmitsCorrectKind() async throws {
            try await withIntellectusLock {
                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                let kit = GeniusLocusKit()
                let storage = makeStorage()
                let handle = try await kit.provision(
                    newDatabase: try await newEstateDatabase(storage),
                    storage: storage,
                    owner: testOwner,
                    params: glkParams(), now: testSupportEstateInstant
                )

                let provisions = provisionMetrics(in: sink, for: handle)
                #expect(provisions.count == 1,
                    "provision(.glk) must emit exactly 1 provision metric")

                if case let .metric(_, _, tags, _) = provisions.first! {
                    #expect(tags["kind"] == "GLK",
                        "kind tag must be 'GLK'; got \(tags["kind"] ?? "nil")")
                }
            }
        }

        /// Two provision calls each emit their own provision metric.
        @Test("each provision call emits its own provision metric")
        func eachProvisionEmitsOwnMetric() async throws {
            try await withIntellectusLock {
                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                let kit = GeniusLocusKit()
                let storageA = makeStorage()
                let storageB = makeStorage()
                let handleA = try await kit.provision(
                    newDatabase: try await newEstateDatabase(storageA),
                    storage: storageA,
                    owner: testOwner,
                    params: locusOnlyParams(name: "EstateA"), now: testSupportEstateInstant
                )
                let handleB = try await kit.provision(
                    newDatabase: try await newEstateDatabase(storageB),
                    storage: storageB,
                    owner: testOwner,
                    params: locusOnlyParams(name: "EstateB"), now: testSupportEstateInstant
                )

                #expect(provisionMetrics(in: sink, for: handleA).count == 1,
                    "EstateA's provision must emit exactly 1 provision metric")
                #expect(provisionMetrics(in: sink, for: handleB).count == 1,
                    "EstateB's provision must emit exactly 1 provision metric")
            }
        }
    }
}
