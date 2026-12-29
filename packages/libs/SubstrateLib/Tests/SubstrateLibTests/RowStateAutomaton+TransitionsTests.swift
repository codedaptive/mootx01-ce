// RowStateAutomaton+TransitionsTests.swift
//
// `RowStateAutomatonTests` cases for the § 9 lifecycle table
// (RowStateAutomaton+Transitions.swift).

import Testing
@testable import SubstrateLib
import SubstrateML
import SubstrateKernel
import SubstrateTypes

extension RowStateAutomatonTests {
    // MARK: - § 9 lifecycle transition table

    @Test func testPendingToActiveViaObserve() {
        #expect(RowStateAutomaton.transition(from: .pending, on: .observe) == .active)
    }

    @Test func testAcceptedCannotBeTombstoned() {
        // S-3: enforced by absence from the § 9 lifecycle transition table.
        #expect(RowStateAutomaton.transition(from: .accepted, on: .tombstone) == nil)
    }

    @Test func testMutateActiveStaysActive() {
        #expect(RowStateAutomaton.transition(from: .active, on: .mutate) == .active)
    }

    @Test func testDecayedCanReviveOnObserve() {
        #expect(RowStateAutomaton.transition(from: .decayed, on: .observe) == .active)
    }

    @Test func testAllClusterBStatesReviveOnObserve() {
        // revive surface (cookbook §9.3): every Cluster-B historical state
        // restores to active via .observe. Superseded is admitted here; the
        // lineage-conflict rule is enforced at LocusKit's revive guard.
        for from: RowState in [.decayed, .withdrawn, .expired, .superseded] {
            #expect(RowStateAutomaton.transition(from: from, on: .observe) == .active,
                    "\(from) should revive to .active via .observe")
        }
    }

    @Test func testTerminalClusterCStatesDoNotRevive() {
        // Rejected/tombstoned have no .observe → .active edge; revive is
        // refused at the automaton. Accepted is live audit-grade, not
        // historical — also no revive edge.
        #expect(RowStateAutomaton.transition(from: .rejected, on: .observe) == nil)
        #expect(RowStateAutomaton.transition(from: .tombstoned, on: .observe) == nil)
        #expect(RowStateAutomaton.transition(from: .accepted, on: .observe) == nil)
    }

    @Test("S-3 bars only the direct edge: accepted → tombstoned is refused; accepted → contested → tombstoned and accepted → withdrawn → tombstoned are admitted")
    func s3BarsOnlyTheDirectEdge() {
        // The table bars only the direct edge: contested and withdrawn reach
        // tombstoned, which a drawer that was never accepted needs. The row
        // itself is protected one layer up: LocusKit `expungeGated` refuses
        // any drawer that was ever accepted.
        #expect(RowStateAutomaton.transition(from: .accepted, on: .tombstone) == nil)
        for exit in [RowVerb.contest, .retract] {
            let middle = RowStateAutomaton.transition(from: .accepted, on: exit)
            #expect(middle != nil, "\(exit)")
            if let middle {
                #expect(RowStateAutomaton.transition(from: middle, on: .tombstone) == .tombstoned, "\(exit) then tombstone")
            }
        }
    }

    /// Pins the whole lifecycle table: every edge, and no other. The
    /// (accepted, contest) edge carries the privacy tightening of a fact whose
    /// source tightens (LocusKit `FactSourceRegrade.demoted`); without it, every
    /// source tightening that reaches an accepted fact is refused.
    @Test("the whole lifecycle table is pinned: every edge, and no other")
    func wholeTableIsPinned() {
        let expected: [TransitionKey: RowState] = [
            TransitionKey(.pending, .mutate): .pending,
            TransitionKey(.pending, .observe): .active,
            TransitionKey(.pending, .reject): .rejected,
            TransitionKey(.pending, .retract): .withdrawn,
            TransitionKey(.pending, .expire): .expired,
            TransitionKey(.pending, .contest): .contested,
            TransitionKey(.pending, .tombstone): .tombstoned,
            TransitionKey(.active, .mutate): .active,
            TransitionKey(.active, .promote): .accepted,
            TransitionKey(.active, .retract): .withdrawn,
            TransitionKey(.active, .supersede): .superseded,
            TransitionKey(.active, .decay): .decayed,
            TransitionKey(.active, .expire): .expired,
            TransitionKey(.active, .contest): .contested,
            TransitionKey(.active, .tombstone): .tombstoned,
            TransitionKey(.contested, .mutate): .contested,
            TransitionKey(.contested, .resolveContest): .active,
            TransitionKey(.contested, .reject): .rejected,
            TransitionKey(.contested, .retract): .withdrawn,
            TransitionKey(.contested, .supersede): .superseded,
            TransitionKey(.contested, .tombstone): .tombstoned,
            TransitionKey(.accepted, .mutate): .accepted,
            TransitionKey(.accepted, .contest): .contested,
            TransitionKey(.accepted, .supersede): .superseded,
            TransitionKey(.accepted, .retract): .withdrawn,
            TransitionKey(.accepted, .decay): .decayed,
            TransitionKey(.decayed, .observe): .active,
            TransitionKey(.decayed, .expire): .expired,
            TransitionKey(.decayed, .tombstone): .tombstoned,
            TransitionKey(.superseded, .observe): .active,
            TransitionKey(.superseded, .tombstone): .tombstoned,
            TransitionKey(.withdrawn, .observe): .active,
            TransitionKey(.withdrawn, .tombstone): .tombstoned,
            TransitionKey(.expired, .observe): .active,
            TransitionKey(.expired, .tombstone): .tombstoned,
            TransitionKey(.rejected, .tombstone): .tombstoned,
        ]
        // 36 edges: a mutate self-loop on each of the four Cluster-A states,
        // and 32 state moves.
        #expect(expected.count == 36)
        #expect(RowStateAutomaton.transitions.count == expected.count)
        for state in RowState.allCases {
            for verb in RowVerb.allCases {
                #expect(RowStateAutomaton.transition(from: state, on: verb) == expected[TransitionKey(state, verb)],
                        "\(state) --\(verb)-->")
            }
        }
    }
}
