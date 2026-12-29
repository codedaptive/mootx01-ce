// MutateMutationKindTests+MissingRow.swift
// The missing-row tests of MutateMutationKindTests.

import Testing
import SubstrateTypes
import Foundation
import PersistenceKit
@testable import LocusKit

extension MutateMutationKindTests {

    // MARK: - Missing row

    @Test(".contest on a missing row throws drawerNotFound")
    func contest_missingRow_throwsNotFound() async throws {
        let estate = try await makeEstate()
        let thrown = await #expect(throws: LocusKitError.self) {
            try await estate.mutate(rowID: "no-such-id", kind: .contest, now: TestInstant.now)
        }
        if case .drawerNotFound? = thrown {
            // Correct error type.
        } else {
            Issue.record("expected .drawerNotFound, got \(String(describing: thrown))")
        }
    }

    /// Security invariant: `mutate(.confirm)`
    /// promotes a drawer to userConfirmed, so the confirm path must be bound
    /// to an EXISTING drawer — a non-drawer / unknown rowID (e.g. a KGFact or
    /// Tunnel id smuggled in) must be refused, never silently confirmed. The
    /// storage-layer `getDrawer` guard enforces this noun binding; this test
    /// pins it so a future refactor cannot remove it.
    @Test(".confirm on a missing/non-drawer row throws drawerNotFound")
    func confirm_missingRow_throwsNotFound() async throws {
        let estate = try await makeEstate()
        let thrown = await #expect(throws: LocusKitError.self) {
            try await estate.mutate(rowID: "no-such-id", kind: .confirm, now: TestInstant.now)
        }
        if case .drawerNotFound? = thrown {
            // Correct: confirm is drawer-bound; a non-drawer id cannot be confirmed.
        } else {
            Issue.record("expected .drawerNotFound, got \(String(describing: thrown))")
        }
    }
}
