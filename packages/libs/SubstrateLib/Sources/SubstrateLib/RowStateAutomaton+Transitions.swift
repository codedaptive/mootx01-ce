// RowStateAutomaton+Transitions.swift
//
// The § 9 RowVerb lifecycle table and its lookup, with the reachability
// and liveness proofs over it.

import SubstrateTypes

extension RowStateAutomaton {
    /// Legal § 9 RowVerb transitions. Keys are (from, verb); values are
    /// the resulting state. Absence from this map means "illegal".
    public static let transitions: [TransitionKey: RowState] = [
        // ---- from pending ----
        // mutate is a self-loop on every Cluster-A state: an active-cluster
        // row is refreshed in place with one mutate audit event (LOCUSKIT_SPEC
        // refresh), and the row keeps its state.
        TransitionKey(.pending, .mutate):        .pending,
        TransitionKey(.pending, .observe):       .active,
        TransitionKey(.pending, .reject):        .rejected,
        TransitionKey(.pending, .retract):       .withdrawn,
        TransitionKey(.pending, .expire):        .expired,
        TransitionKey(.pending, .contest):       .contested,
        TransitionKey(.pending, .tombstone):     .tombstoned,

        // ---- from active ----
        TransitionKey(.active, .mutate):         .active,
        TransitionKey(.active, .promote):        .accepted,
        TransitionKey(.active, .retract):        .withdrawn,
        TransitionKey(.active, .supersede):      .superseded,
        TransitionKey(.active, .decay):          .decayed,
        TransitionKey(.active, .expire):         .expired,
        TransitionKey(.active, .contest):        .contested,
        TransitionKey(.active, .tombstone):      .tombstoned,

        // ---- from contested ----
        // A contested row can be superseded (cookbook § 9.3, SPEC § 5.2),
        // matching the §10 verbTable.
        TransitionKey(.contested, .mutate):         .contested,
        TransitionKey(.contested, .supersede):      .superseded,
        TransitionKey(.contested, .resolveContest): .active,
        // A contested memory judged false is terminally rejectable (cookbook §9.3).
        TransitionKey(.contested, .reject):         .rejected,
        TransitionKey(.contested, .retract):        .withdrawn,
        TransitionKey(.contested, .tombstone):      .tombstoned,

        // ---- from decayed ----
        // revive: re-observation restores a decayed row to active
        // (cookbook §9.3 "revived"). The four Cluster-B → active
        // transitions below are the complete `revive` verb surface.
        TransitionKey(.decayed, .observe):       .active,
        TransitionKey(.decayed, .expire):        .expired,
        TransitionKey(.decayed, .tombstone):     .tombstoned,

        // ---- from superseded ----
        // revive: superseded → active is admitted at the automaton
        // level. The automaton is stateless on (from, verb) and cannot
        // see lineage; the lineage-conflict domain rule (a superseded
        // row may not revive while a living successor holds its lineage
        // head) is enforced one layer up, at LocusKit's Estate.mutate
        // revive guard, which has store access (cookbook §9.3).
        TransitionKey(.superseded, .observe):    .active,
        TransitionKey(.superseded, .tombstone):  .tombstoned,
        // superseded → decayed is the lineage_advance path (cookbook
        // §9.3); modeled in the §10 verbTable, not the lifecycle table.

        // ---- from withdrawn ----
        // revive: a withdrawn (explicitly retracted) row may be restored
        // to active — "unwithdraw" per cookbook §9.3.
        TransitionKey(.withdrawn, .observe):     .active,
        TransitionKey(.withdrawn, .tombstone):   .tombstoned,

        // ---- from expired ----
        // revive: an expired row may be restored to active. The automaton
        // carries no TTL, so the restored row is an ordinary active row
        // with no expiry attached.
        TransitionKey(.expired, .observe):       .active,
        TransitionKey(.expired, .tombstone):     .tombstoned,

        // ---- from rejected ----
        TransitionKey(.rejected, .tombstone):    .tombstoned,
        // rejected is otherwise terminal

        // ---- from accepted ----
        // The § 9 RowVerb edges out of accepted agree with the § 10
        // MutationKind/withdraw verb-edge table (`verbTable` in RowStateAutomaton.swift):
        // an accepted row can be contested (re-reviewed), superseded,
        // withdrawn (§ 10 "withdraw" is the lifecycle verb `retract`) or
        // decayed. mutate is the § 9 in-place self-loop; § 10 models verb
        // edges for Substrate.mutate/withdraw, not that self-loop (SPEC § 5.2).
        // The forbidden-combination check runs on the next state, so
        // S-1 and S-4 bind only while the row stays accepted, including
        // across a mutate.
        TransitionKey(.accepted, .mutate):       .accepted,
        TransitionKey(.accepted, .contest):      .contested,
        TransitionKey(.accepted, .supersede):    .superseded,
        TransitionKey(.accepted, .retract):      .withdrawn,
        TransitionKey(.accepted, .decay):        .decayed,
        // tombstone is intentionally NOT permitted from accepted
        // (S-3, cookbook § 9.3, § 9.4: an accepted row is never expunged while
        // it is accepted). S-3 bars only this direct edge: a row that has
        // left accepted through one of the audited moves above can be
        // tombstoned from its new state, as cookbook § 9.3 allows.
        // accepted has no revive (observe) edge and no reject edge: it is
        // not historical, and it has passed review.

        // ---- from tombstoned ----
        // tombstoned is absolute terminal.
    ]

    /// Computes the resulting state of a legal transition, or
    /// returns nil if the transition is illegal.
    public static func transition(from state: RowState,
                                   on verb: RowVerb) -> RowState? {
        return transitions[TransitionKey(state, verb)]
    }
}

// MARK: - Reachability proof (cookbook § 9.6)
//
// Every state is reachable from `pending`, where proposals start. Other
// nouns start in `active`, which observe reaches from `pending`. Proof by
// construction:
//
//   pending  → ε (initial)
//   active   → pending --observe--> active
//   accepted → pending --observe--> active --promote--> accepted
//   contested→ pending --contest--> contested
//   decayed  → pending --observe--> active --decay--> decayed
//   superseded→ pending --observe--> active --supersede--> superseded
//               supersede is legal from active, contested and accepted, not pending.
//   withdrawn→ pending --retract--> withdrawn
//   expired  → pending --expire--> expired
//   rejected → pending --reject--> rejected
//   tombstoned→ pending --tombstone--> tombstoned
//                Every state except accepted and tombstoned has a tombstone edge; S-3 closes accepted.
//
// MARK: - Liveness proof (cookbook § 9.7)
//
// No state is a dead-end before tombstoned. Every non-terminal
// state has at least one outgoing transition. The Cluster-B
// historical states (superseded, withdrawn, expired, decayed) each
// carry a `revive` (observe → active) edge in addition to tombstone,
// so they are recoverable, not dead-ends. Every Cluster-A state
// (active, pending, contested, accepted) carries a mutate self-loop.
// accepted moves on contest, supersede, retract and decay, never to
// tombstoned directly (the table's share of S-3; LocusKit's expunge
// also refuses a drawer that was ever accepted). The Cluster-C
// state rejected reaches only tombstone. tombstoned is the sole
// absolute terminal.
