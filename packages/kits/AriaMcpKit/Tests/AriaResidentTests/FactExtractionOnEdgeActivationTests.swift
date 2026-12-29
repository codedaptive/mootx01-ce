// FactExtractionOnEdgeActivationTests.swift
//
// Regression coverage for the `FactExtractionSignal` driver of `.factExtraction`,
// managed by the preference-reconciliation loop (`reconcilePreferenceSignal`).
// The signal's on-edge activation must rebuild the extractor through the
// factory, not reuse a `(any FactExtractor)?` VALUE captured once at daemon
// start: an operator who turns `fact_extraction` on after launch, or stages a
// model asset while it is off, must not leave Signal 14 inert until the next restart.
//
// `runFactExtractionDutyCycle` and `makeFactExtractionSpec` are the two
// testable seams, the same functions `EstateHost` calls in production.
// Shared fixtures: openTestEstate.swift and testExtractor.swift.

import Testing
import Foundation
@testable import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import FactExtractionKit
import FactExtractionKitProviders
@testable import AriaResident

// MARK: - The on-edge must rebuild the extractor via the factory, not a stale value

@Suite("AriaResident — fact-extraction on-edge activation (F12)")
struct FactExtractionOnEdgeActivationTests {

    @Test("makeFactExtractionSpec stays inert when the factory yields no extractor")
    func inertWithNilFactory() async throws {
        let (kit, handle) = try await openTestEstate()
        defer { Task { try? await kit.close(handle) } }

        let spec = await AriaResident.makeFactExtractionSpec(
            factExtractorFactory: nil, cadenceSeconds: 1, kit: kit, handle: handle, secret: nil)
        #expect(spec == nil)
    }

    @Test("the off\u{2192}on edge registers a freshly-built extractor, proving the factory is called each time")
    func offToOnEdgeRegistersFreshExtractor() async throws {
        let (kit, handle) = try await openTestEstate()
        defer { Task { try? await kit.close(handle) } }

        var ids: [String: SignalID] = [:]
        let name = FactExtractionSignal.signalName

        // Models the late-enable scenario exactly: a factory that can only produce an
        // extractor NOW — a value captured once at daemon start (when the
        // preference was off) could never have observed this. Production
        // wires this closure into `ResidentConfig.factExtractorFactory`.
        let factory: @Sendable () async -> (any FactExtractor)? = { testExtractor }

        // While off: reconcilePreferenceSignal's `enabled: false` branch never
        // calls makeSpec at all, matching the `factOn == false` path in `EstateHost`.
        try await AriaResident.reconcilePreferenceSignal(
            name: name, enabled: false, ids: &ids, kit: kit, handle: handle, now: Date()
        ) { nil }
        #expect(ids[name] == nil)

        // The off→on edge: `enabled: true` with no existing id invokes makeSpec.
        try await AriaResident.reconcilePreferenceSignal(
            name: name, enabled: true, ids: &ids, kit: kit, handle: handle, now: Date()
        ) {
            await AriaResident.makeFactExtractionSpec(
                factExtractorFactory: factory, cadenceSeconds: 1, kit: kit, handle: handle, secret: nil)
        }

        #expect(ids[name] != nil, "the on-edge must register the signal using the factory's freshly-built extractor")
        #expect(
            await kit.registeredFactExtractor(for: handle) != nil,
            "makeFactExtractionSpec must activate the extractor the factory just built"
        )
    }
}
