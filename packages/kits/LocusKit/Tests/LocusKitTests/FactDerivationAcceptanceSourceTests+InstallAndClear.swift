// FactDerivationAcceptanceSourceTests+InstallAndClear.swift

import Foundation
import os
import Testing
import PersistenceKit
import PersistenceKitSQLite
@testable import LocusKit

extension FactDerivationAcceptanceSourceTests {
    // MARK: - 5. Install and clear

    @Test("install reports true and installs; installing nil reports false and restores the table read")
    func installReportsAndClears() async throws {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        let estate = try await boundEstate(storage, acceptanceTable: true)
        let source = try await captureSource(estate, content: "R-305 install and clear source.")
        let bound = try await bindFact("clear", object: "acme", source: source, estate: estate, storage: storage)
        try await insertPointer(bound.matchingPointer, workKeyDigest: bound.context.workKeyDigest, storage: storage)

        #expect(await estate.installFactDerivationAcceptanceSource(FixedPointerSource(pointers: [:])))
        #expect(await estate.hasFactDerivationAcceptanceSource)
        // The installed source has no pointer, so the fact the table accepts is hidden.
        #expect(try await estate.store.filterAcceptedFactDerivations([bound.fact]).isEmpty,
                "hidden while a pointerless source is installed")

        #expect(await estate.installFactDerivationAcceptanceSource(nil) == false)
        #expect(await estate.hasFactDerivationAcceptanceSource == false)
        #expect(await estate.store.hasFactDerivationAcceptanceSource == false)
        #expect(try await estate.store.filterAcceptedFactDerivations([bound.fact]).map(\.id) == [bound.fact.id],
                "visible through the table read once cleared")
    }
}
