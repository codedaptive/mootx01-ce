// DenseLaneOtherModesTests.swift
// DenseLaneStatus §4: locusOnly, hybrid and degraded corpusOnly results carry nil denseLaneStatus.

import Testing
import Foundation
import LocusKit
import CorpusKit
import CorpusKitProviders
import CorpusKitWholeRecordDense
@testable import CorpusKit
import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
import IntellectusLib
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

// MARK: - §4 Other modes carry nil denseLaneStatus

@Suite("§4 DenseLaneStatus — non-unionBest modes carry nil", .serialized)
struct DenseLaneOtherModesTests {

    /// locusOnly does not attempt the dense float lane → denseLaneStatus == nil.
    @Test("locusOnly result carries nil denseLaneStatus")
    func locusOnlyCarriesNilDenseLaneStatus() async throws {
        let (kit, handle) = try await openBareEstate()
        let request = GLKRecallRequest(
            frame: recallAllActive(),
            mode: .locusOnly,
            scoring: .rrf,
            limit: 5,
            fallback: .failClosed,
            origin: .internal
        )
        let result = try await kit.recall(handle, request, now: testSupportEstateInstant)
        #expect(result.denseLaneStatus == nil,
            "locusOnly denseLaneStatus must be nil; got '\(result.denseLaneStatus ?? "nil")'")
    }

    /// hybrid does not include the dense float lane → denseLaneStatus == nil.
    @Test("hybrid result carries nil denseLaneStatus")
    func hybridCarriesNilDenseLaneStatus() async throws {
        let (kit, handle) = try await openBareEstate()
        let request = GLKRecallRequest(
            frame: recallAllActive(),
            mode: .hybrid,
            scoring: .rrf,
            limit: 5,
            fallback: .allowDegraded,
            queryText: "some query text",
            origin: .internal
        )
        let result = try await kit.recall(handle, request, now: testSupportEstateInstant)
        #expect(result.denseLaneStatus == nil,
            "hybrid denseLaneStatus must be nil; got '\(result.denseLaneStatus ?? "nil")'")
    }

    /// corpusOnly (degraded to locusOnly) does not include the dense float lane.
    @Test("corpusOnly degrades to locusOnly (allowDegraded) and carries nil denseLaneStatus")
    func corpusOnlyDegradedCarriesNilDenseLaneStatus() async throws {
        let (kit, handle) = try await openBareEstate()
        let request = GLKRecallRequest(
            frame: recallAllActive(),
            mode: .corpusOnly,
            scoring: .rrf,
            limit: 5,
            fallback: .allowDegraded,
            queryText: "some query text",
            origin: .internal
        )
        let result = try await kit.recall(handle, request, now: testSupportEstateInstant)
        #expect(result.denseLaneStatus == nil,
            "corpusOnly (degraded to locusOnly) denseLaneStatus must be nil; got '\(result.denseLaneStatus ?? "nil")'")
    }
}
