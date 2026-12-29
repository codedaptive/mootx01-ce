// row_state.rs
//
// Row-state finite-state automaton per cookbook § 9.
//
// Every row in an estate sits in exactly one state at any time.
// The automaton specifies which transitions are legal, which
// states are reachable, and which combinations of bitmap fields
// are forbidden (I-22). The cookbook proves three properties:
//
//   reachability: every state is reachable from `Pending` (the start of
//                 proposals; other nouns start in `Active`) via legal verbs.
//   liveness:     no state is a dead-end (every state has at
//                 least one outgoing transition or is terminal).
//   safety:       no legal sequence of verbs produces a forbidden
//                 combination of bitmap fields.
//
// CONSTITUTIONAL: row-state changes are gated by two tables: § 9 for
// RowVerb transitions, § 10 for Substrate.mutate/withdraw verb edges.
// A (from, verb) pair absent from its applicable table is rejected.

// RowState, RowVerb, and RowStateError are defined in substrate-types and
// re-exported here so callers can import them from `crate::row_state`.
// The transition table and validate / check_forbidden_combinations stay in
// this module: they are compute, not data, and live in substrate-lib, the
// orchestration layer over substrate-kernel.
pub use substrate_types::row_state::{RowState, RowStateError, RowVerb};

mod transition_key;
pub use transition_key::TransitionKey;

mod transitions;

mod transition;
pub use transition::transition;

mod bitmap_fields;
pub use bitmap_fields::BitmapFields;

mod validate;
pub use validate::validate;

mod check_forbidden_combinations;
pub use check_forbidden_combinations::check_forbidden_combinations;

// Reachability proof (cookbook § 9.6)
//
// Every state is reachable from `Pending`, where proposals start. Other
// nouns start in `Active`, which Observe reaches from `Pending`. Proof by
// construction:
//
//   Pending    → ε (initial)
//   Active     → Pending --Observe--> Active
//   Accepted   → Pending --Observe--> Active --Promote--> Accepted
//   Contested  → Pending --Contest--> Contested
//   Decayed    → Pending --Observe--> Active --Decay--> Decayed
//   Superseded → Pending --Observe--> Active --Supersede--> Superseded
//   Withdrawn  → Pending --Retract--> Withdrawn
//   Expired    → Pending --Expire--> Expired
//   Rejected   → Pending --Reject--> Rejected
//   Tombstoned → any state EXCEPT Accepted --Tombstone--> Tombstoned (S-3)
//
// Supersede is legal from Active, Accepted and Contested only; Pending
// has no Supersede edge.
//
// Liveness proof (cookbook § 9.7)
//
// No state is a dead-end before Tombstoned. Every non-terminal
// state has at least one outgoing transition. The Cluster-B
// historical states (Superseded, Withdrawn, Expired, Decayed) each
// carry a `revive` (Observe → Active) edge in addition to tombstone,
// so they are recoverable, not dead-ends. Every Cluster-A state
// (Active, Pending, Contested, Accepted) carries a Mutate self-loop.
// Accepted moves on Contest, Supersede, Retract and Decay, never to
// Tombstoned directly (the table's share of S-3; LocusKit's expunge
// also refuses a drawer that was ever accepted). The Cluster-C
// state Rejected reaches only tombstone. Tombstoned is the sole
// absolute terminal.
//
// Mutation gate (cookbook § 2.9 C1)
//
// LocusKit's `mutate_adjective` reaches `validate(state, verb, fields)`
// through `audit_gate::admit` (RowVerb::Mutate) before committing, so a
// forbidden combination, such as state=Accepted with sensitivity above
// elevated, cannot be written.

#[cfg(test)]
mod row_state_tests;
