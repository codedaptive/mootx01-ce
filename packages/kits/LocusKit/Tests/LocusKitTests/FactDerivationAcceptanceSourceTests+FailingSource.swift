// FactDerivationAcceptanceSourceTests+FailingSource.swift

import Foundation
import os
import Testing
import PersistenceKit
import PersistenceKitSQLite
@testable import LocusKit

/// Throws `SeamUnavailable` for every question.
private struct FailingSource: FactDerivationAcceptanceSource {
    func carriesBindingProtocolByEstateFormat() async throws -> Bool { throw SeamUnavailable() }
    func acceptancePointer(workKeyDigest: String) async throws -> FactDerivationAcceptancePointer? {
        throw SeamUnavailable()
    }
}

extension FactDerivationAcceptanceSourceTests {
    // MARK: - 4. A failing source

    @Test("a source that fails is thrown by the probe, the filter and the count, never read as absent")
    func aFailingSeamIsThrownNeverReadAsAbsent() async throws {
        let branchThreeOnly = TestStorage.sqlite(TestStorage.tempURL())
        try await branchThreeOnly.open(schema: Self.unrelatedSchema)
        await #expect(throws: SeamUnavailable.self, "probe on a branch-3-only storage") {
            _ = try await FactDerivationBindingStore.hasProtocolSchema(
                storage: branchThreeOnly, acceptanceSource: FailingSource())
        }

        let storage = TestStorage.sqlite(TestStorage.tempURL())
        let estate = try await boundEstate(storage, acceptanceTable: true)
        let source = try await captureSource(estate, content: "R-305 failing source case.")
        let bound = try await bindFact("failing", object: "acme", source: source, estate: estate, storage: storage)
        try await insertPointer(bound.matchingPointer, workKeyDigest: bound.context.workKeyDigest, storage: storage)
        await estate.store.installFactDerivationAcceptanceSource(FailingSource())

        await #expect(throws: SeamUnavailable.self, "filterAcceptedFactDerivations") {
            _ = try await estate.store.filterAcceptedFactDerivations([bound.fact])
        }
        await #expect(throws: SeamUnavailable.self, "countStatusKGFacts") {
            _ = try await estate.store.countStatusKGFacts()
        }
    }
}
