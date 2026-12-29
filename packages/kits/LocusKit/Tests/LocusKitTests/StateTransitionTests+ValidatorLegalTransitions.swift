import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SubstrateTypes
import Testing
@testable import LocusKit

// The validator's legal transitions (pure function), part of StateTransitionTests.
extension StateTransitionTests {

    // MARK: - Validator: legal transitions (pure function)
    //
    // One @Test per legal (from, to, via) triple from spec § 6.2.
    // Each asserts `validate` does not throw — a green here means
    // the row is in the legal-transition table.

    @Test("legal: pending → active via mutateConfirm")
    func legalPendingToActiveConfirm() throws {
        try DrawerStateValidator.validate(from: .pending, to: .active, via: .observe)
    }

    @Test("legal: pending → rejected via mutateReject")
    func legalPendingToRejectedReject() throws {
        try DrawerStateValidator.validate(from: .pending, to: .rejected, via: .reject)
    }

    @Test("legal: active → contested via mutateContest")
    func legalActiveToContestedContest() throws {
        try DrawerStateValidator.validate(from: .active, to: .contested, via: .contest)
    }

    @Test("legal: contested → active via mutateResolve")
    func legalContestedToActiveResolve() throws {
        try DrawerStateValidator.validate(from: .contested, to: .active, via: .resolveContest)
    }

    @Test("legal_contested_to_superseded_via_supersede")
    func legal_contested_to_superseded_via_supersede() throws {
        // LOCUSKIT_SPEC § 9 (supersede): SubstrateLib's lifecycle table (2.4.0) admits
        // contested → superseded via .supersede. The validator defers to
        // RowStateAutomaton, so the edge is legal here too.
        try DrawerStateValidator.validate(from: .contested, to: .superseded, via: .supersede)
    }

    @Test("illegal_pending_to_superseded_via_supersede")
    func illegal_pending_to_superseded_via_supersede() {
        // LOCUSKIT_SPEC § 9 (supersede) admits contested, not pending: pending → superseded
        // via .supersede stays refused by RowStateAutomaton.
        #expect(throws: LocusKitError.self) {
            try DrawerStateValidator.validate(from: .pending, to: .superseded, via: .supersede)
        }
    }

    @Test("legal: active → decayed via maintenance")
    func legalActiveToDecayedMaintenance() throws {
        try DrawerStateValidator.validate(from: .active, to: .decayed, via: .decay)
    }

    @Test("legal: active → withdrawn via withdraw")
    func legalActiveToWithdrawnWithdraw() throws {
        try DrawerStateValidator.validate(from: .active, to: .withdrawn, via: .retract)
    }

    @Test("legal: active → expired via maintenance")
    func legalActiveToExpiredMaintenance() throws {
        try DrawerStateValidator.validate(from: .active, to: .expired, via: .expire)
    }

    // revive surface (cookbook §9.3): all four Cluster-B historical
    // states restore to active via .observe. The automaton legalizes
    // every one; the superseded lineage-conflict rule is enforced one
    // layer up at Estate.mutate, not in this pure transition check.

    @Test("legal: decayed → active via revive (.observe)")
    func legalDecayedToActiveRevive() throws {
        try DrawerStateValidator.validate(from: .decayed, to: .active, via: .observe)
    }

    @Test("legal: withdrawn → active via revive (.observe) — unwithdraw")
    func legalWithdrawnToActiveRevive() throws {
        try DrawerStateValidator.validate(from: .withdrawn, to: .active, via: .observe)
    }

    @Test("legal: expired → active via revive (.observe) — TTL revive")
    func legalExpiredToActiveRevive() throws {
        try DrawerStateValidator.validate(from: .expired, to: .active, via: .observe)
    }

    @Test("legal: superseded → active via revive (.observe) — lineage rule is enforced at Estate.mutate")
    func legalSupersededToActiveRevive() throws {
        // The automaton admits superseded → active; it is stateless and
        // cannot see lineage. The "living successor" contradiction is a
        // store-level domain rule checked in Estate.mutate's revive guard
        // (see the revive tests in MutateMutationKindTests), not here.
        try DrawerStateValidator.validate(from: .superseded, to: .active, via: .observe)
    }

    @Test("legal: active → accepted via mutateAccept (any → accepted)")
    func legalActiveToAcceptedAccept() throws {
        try DrawerStateValidator.validate(from: .active, to: .accepted, via: .promote)
    }

    @Test("legal: active → tombstoned via expunge (any → tombstoned)")
    func legalActiveToTombstonedExpunge() throws {
        try DrawerStateValidator.validate(from: .active, to: .tombstoned, via: .tombstone)
    }

    @Test("illegal (F14): tombstoned → accepted — tombstoned is absolute terminal per cookbook §9.2")
    func illegalTombstonedToAcceptedAccept() {
        // Cookbook §9.2 permits only active → accepted, via .promote.
        #expect(throws: LocusKitError.self) {
            try DrawerStateValidator.validate(from: .tombstoned, to: .accepted, via: .promote)
        }
    }

    @Test("illegal (F14): tombstoned → tombstoned — tombstoned is absolute terminal")
    func illegalTombstonedToTombstonedExpunge() {
        // Cookbook §9.2 makes tombstoned absolute terminal: no outgoing
        // transitions, including a re-expunge.
        #expect(throws: LocusKitError.self) {
            try DrawerStateValidator.validate(from: .tombstoned, to: .tombstoned, via: .tombstone)
        }
    }
}
