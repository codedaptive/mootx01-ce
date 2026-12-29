// MutateMutationKindTests+CorrectSensitivityTrust.swift
// The correctSensitivity and correctTrust tests of MutateMutationKindTests.

import Testing
import SubstrateTypes
import Foundation
import PersistenceKit
@testable import LocusKit

extension MutateMutationKindTests {

    // MARK: - correctSensitivity: adjective bits 6–11

    @Test(".correctSensitivity(.elevated) writes elevated to adjective bits 6–11")
    func correctSensitivity_elevated_updatesAdjectiveBits() async throws {
        let estate = try await makeEstate()
        let drawer = try await captureActive(in: estate, content: "sensitivity target")
        #expect(drawer.adjectiveSensitivity == .normal)

        try await estate.mutate(rowID: drawer.id, kind: .correctSensitivity(.elevated), now: TestInstant.now)

        let after = try await peek(estate, id: drawer.id)
        #expect(after.adjectiveSensitivity == .elevated,
                "sensitivity should be .elevated after correctSensitivity(.elevated)")
        #expect(after.state == .active, "state must be unchanged after correctSensitivity")
    }

    @Test(".correctSensitivity and .correctTrust are independently settable")
    func correctSensitivity_andTrust_areIndependent() async throws {
        let estate = try await makeEstate()
        let drawer = try await captureActive(in: estate)

        try await estate.mutate(rowID: drawer.id, kind: .correctSensitivity(.restricted), now: TestInstant.now)
        try await estate.mutate(rowID: drawer.id, kind: .correctTrust(.imported), now: TestInstant.now)

        let after = try await peek(estate, id: drawer.id)
        // Each axis settable independently — other axes must be unchanged.
        #expect(after.adjectiveSensitivity == .restricted, "sensitivity must be .restricted")
        #expect(after.trust == .imported, "trust must be .imported")
        #expect(after.state == .active, "state must be unchanged")
    }

    // MARK: - correctTrust: adjective bits 18–23

    @Test(".correctTrust(.derived) writes derived to adjective bits 18–23")
    func correctTrust_derived_updatesAdjectiveBits() async throws {
        let estate = try await makeEstate()
        let drawer = try await captureActive(in: estate, content: "trust target")
        #expect(drawer.trust == .verbatim)

        try await estate.mutate(rowID: drawer.id, kind: .correctTrust(.derived), now: TestInstant.now)

        let after = try await peek(estate, id: drawer.id)
        #expect(after.trust == .derived,
                "trust should be .derived after correctTrust(.derived)")
        #expect(after.state == .active, "state must be unchanged after correctTrust")
    }
}
