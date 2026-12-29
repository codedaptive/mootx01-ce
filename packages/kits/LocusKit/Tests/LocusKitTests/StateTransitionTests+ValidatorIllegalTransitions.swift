import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SubstrateTypes
import Testing
@testable import LocusKit

// The validator's illegal transitions, part of StateTransitionTests.
extension StateTransitionTests {

    // MARK: - Validator: illegal transitions throw disciplineViolation

    @Test("illegal: active → pending (no transition)")
    func illegalActiveToPending() {
        #expect(throws: LocusKitError.self) {
            try DrawerStateValidator.validate(from: .active, to: .pending, via: .observe)
        }
    }

    @Test("illegal: rejected → active (terminal, cannot revive)")
    func illegalRejectedToActive() {
        #expect(throws: LocusKitError.self) {
            try DrawerStateValidator.validate(from: .rejected, to: .active, via: .observe)
        }
    }

    @Test("illegal: accepted → active (accepted is not historical, so it has no revive edge)")
    func illegalAcceptedToActive() {
        #expect(throws: LocusKitError.self) {
            try DrawerStateValidator.validate(from: .accepted, to: .active, via: .observe)
        }
    }

    @Test("illegal: tombstoned → active (terminal, cannot revive)")
    func illegalTombstonedToActive() {
        #expect(throws: LocusKitError.self) {
            try DrawerStateValidator.validate(from: .tombstoned, to: .active, via: .observe)
        }
    }

    @Test("illegal: active → active via mutateConfirm (wrong from-state for confirm)")
    func illegalActiveToActiveConfirm() {
        #expect(throws: LocusKitError.self) {
            try DrawerStateValidator.validate(from: .active, to: .active, via: .observe)
        }
    }

    @Test("legal (F14): pending → withdrawn via retract — cookbook §9.2 allows direct retraction")
    func legalPendingToWithdrawnRetract() throws {
        // Cookbook §9.2 permits direct pending → withdrawn via .retract;
        // SubstrateLib's transition map encodes this directly.
        try DrawerStateValidator.validate(from: .pending, to: .withdrawn, via: .retract)
    }

    @Test("illegal: disciplineViolation carries from/to raw values and reason")
    func illegalCarriesRawValuesAndReason() {
        do {
            try DrawerStateValidator.validate(from: .active, to: .pending, via: .observe)
            Issue.record("validate should have thrown")
        } catch let LocusKitError.disciplineViolation(from, to, reason) {
            #expect(from == State.active.rawValue)
            #expect(to == State.pending.rawValue)
            #expect(reason.contains("§9.2"))
        } catch {
            Issue.record("unexpected error: \(error)")
        }
    }
}
