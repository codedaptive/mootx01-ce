// FactExtractionDutyWorkerTests.swift
//
// Regression coverage for the duty-worker driver of `.factExtraction` in each
// `EstateHost`: a second, unconditional enqueue+drain cycle beside the
// `FactExtractionSignal`. The duty worker must read the live `fact_extraction`
// preference on every cycle, so turning it off stops the duty worker as well as
// tearing down the signal.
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

// MARK: - The duty worker must read the live preference every cycle

@Suite("AriaResident — fact-extraction duty worker (F2)")
struct FactExtractionDutyWorkerTests {

    @Test("an off preference skips the cycle and detaches the runtime extractor")
    func skipsAndDetachesWhenOff() async throws {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let (kit, handle) = try await openTestEstate()
        defer { Task { try? await kit.close(handle) } }

        // Simulate a runtime extractor registered while the preference was on.
        _ = try await kit.activateFactExtractor(
            testExtractor, recipeID: "duty-off-test:v1", for: handle)
        #expect(await kit.registeredFactExtractor(for: handle) != nil)

        try await kit.provisionPreference(.factExtraction, .off, for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))

        let report = try await AriaResident.runFactExtractionDutyCycle(
            kit: kit, handle: handle, now: Date())

        #expect(report == nil, "an off preference must skip the cycle, not merely find zero debt")
        #expect(
            await kit.registeredFactExtractor(for: handle) == nil,
            "the off edge must detach the runtime extractor via unregisterFactExtractor"
        )
        #expect(
            try await kit.dutyDebt(.factExtraction, in: handle, now: now) == 0,
            "dutyDebt(.factExtraction) gates on the extractor being registered — detaching it must zero the debt too"
        )
    }

    @Test("an on preference runs the ordinary enqueue-then-drain cycle")
    func runsWhenOn() async throws {
        let (kit, handle) = try await openTestEstate()
        defer { Task { try? await kit.close(handle) } }

        _ = try await kit.activateFactExtractor(
            testExtractor, recipeID: "duty-on-test:v1", for: handle)
        try await kit.provisionPreference(.factExtraction, .on, for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))

        let report = try await AriaResident.runFactExtractionDutyCycle(
            kit: kit, handle: handle, now: Date())

        #expect(report != nil, "an on preference must run the cycle rather than skip it")
        #expect(
            await kit.registeredFactExtractor(for: handle) != nil,
            "the extractor must remain attached while the preference is on"
        )
    }
}
