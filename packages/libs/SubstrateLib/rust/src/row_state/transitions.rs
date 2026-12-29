use std::collections::HashMap;
use std::sync::OnceLock;

use super::{RowState, RowVerb, TransitionKey};

/// Build the § 9 RowVerb transition table on first access. It is
/// immutable after initialization. Source: cookbook § 9.3; SPEC § 5.2.
pub(super) fn transitions() -> &'static HashMap<TransitionKey, RowState> {
    static TABLE: OnceLock<HashMap<TransitionKey, RowState>> = OnceLock::new();
    TABLE.get_or_init(|| {
        use RowState::*;
        use RowVerb::*;
        let mut m = HashMap::new();

        // ---- from Pending ----
        // Mutate is a self-loop on every Cluster-A state: an active-cluster
        // row is refreshed in place with one mutate audit event (LOCUSKIT_SPEC
        // refresh), and the row keeps its state.
        m.insert(TransitionKey::new(Pending, Mutate), Pending);
        m.insert(TransitionKey::new(Pending, Observe), Active);
        m.insert(TransitionKey::new(Pending, Reject), Rejected);
        m.insert(TransitionKey::new(Pending, Retract), Withdrawn);
        m.insert(TransitionKey::new(Pending, Expire), Expired);
        m.insert(TransitionKey::new(Pending, Contest), Contested);
        m.insert(TransitionKey::new(Pending, Tombstone), Tombstoned);

        // ---- from Active ----
        m.insert(TransitionKey::new(Active, Mutate), Active);
        m.insert(TransitionKey::new(Active, Promote), Accepted);
        m.insert(TransitionKey::new(Active, Retract), Withdrawn);
        m.insert(TransitionKey::new(Active, Supersede), Superseded);
        m.insert(TransitionKey::new(Active, Decay), Decayed);
        m.insert(TransitionKey::new(Active, Expire), Expired);
        m.insert(TransitionKey::new(Active, Contest), Contested);
        m.insert(TransitionKey::new(Active, Tombstone), Tombstoned);

        // ---- from Contested ----
        m.insert(TransitionKey::new(Contested, Mutate), Contested);
        m.insert(TransitionKey::new(Contested, ResolveContest), Active);
        // A contested memory judged false is terminally rejectable (cookbook
        // §9.3: Contested → Reject → Rejected). The §10 verb table in verbs/can_transition.rs
        // carries the same edge.
        m.insert(TransitionKey::new(Contested, Reject), Rejected);
        // A contested row may be superseded by its successor (§9 lifecycle
        // table), matching the §10 verb table in verbs/can_transition.rs.
        m.insert(TransitionKey::new(Contested, Supersede), Superseded);
        m.insert(TransitionKey::new(Contested, Retract), Withdrawn);
        m.insert(TransitionKey::new(Contested, Tombstone), Tombstoned);

        // ---- from Decayed ----
        // revive: re-observation restores a decayed row to active
        // (cookbook §9.3 "revived"). The four Cluster-B → active
        // transitions below are the complete `revive` verb surface.
        m.insert(TransitionKey::new(Decayed, Observe), Active);
        m.insert(TransitionKey::new(Decayed, Expire), Expired);
        m.insert(TransitionKey::new(Decayed, Tombstone), Tombstoned);

        // ---- from Superseded ----
        // revive: Superseded → Active is admitted at the automaton
        // level. The automaton is stateless on (from, verb) and cannot
        // see lineage; the lineage-conflict domain rule (a superseded
        // row may not revive while a living successor holds its lineage
        // head) is enforced one layer up, at LocusKit's Estate::mutate
        // revive guard, which has store access (cookbook §9.3).
        m.insert(TransitionKey::new(Superseded, Observe), Active);
        m.insert(TransitionKey::new(Superseded, Tombstone), Tombstoned);
        // Superseded → Decayed is the lineage_advance path (cookbook
        // §9.3); modeled in the §10 verb table, not the lifecycle table.

        // ---- from Withdrawn ----
        // revive: a withdrawn (explicitly retracted) row may be restored
        // to active — "unwithdraw" per cookbook §9.3.
        m.insert(TransitionKey::new(Withdrawn, Observe), Active);
        m.insert(TransitionKey::new(Withdrawn, Tombstone), Tombstoned);

        // ---- from Expired ----
        // revive: an expired row may be restored to active. The automaton
        // carries no TTL, so the restored row is an ordinary active row.
        m.insert(TransitionKey::new(Expired, Observe), Active);
        m.insert(TransitionKey::new(Expired, Tombstone), Tombstoned);

        // ---- from Rejected ----
        m.insert(TransitionKey::new(Rejected, Tombstone), Tombstoned);
        // otherwise terminal

        // ---- from Accepted ----
        // The § 9 RowVerb edges out of Accepted agree with the § 10
        // MutationKind/withdraw verb-edge table (verbs/can_transition.rs `can_transition`):
        // an accepted row can be contested (re-reviewed), superseded,
        // withdrawn (§ 10 "withdraw" is the lifecycle verb `Retract`) or
        // decayed. Mutate is the § 9 in-place self-loop; § 10 models verb
        // edges (Substrate.mutate/withdraw), not this self-loop (SPEC § 5.2).
        // The forbidden-combination check runs on the next state, so S-1 and
        // S-4 bind only while the row stays accepted, including across a Mutate.
        m.insert(TransitionKey::new(Accepted, Mutate), Accepted);
        m.insert(TransitionKey::new(Accepted, Contest), Contested);
        m.insert(TransitionKey::new(Accepted, Supersede), Superseded);
        m.insert(TransitionKey::new(Accepted, Retract), Withdrawn);
        m.insert(TransitionKey::new(Accepted, Decay), Decayed);
        // Tombstone is intentionally NOT permitted from Accepted
        // (S-3, cookbook § 9.3, § 9.4: an accepted row is never expunged while
        // it is accepted). S-3 bars only this direct edge: a row that has
        // left Accepted through one of the audited moves above can be
        // tombstoned from its new state, as cookbook § 9.3 allows.
        // Accepted has no revive (Observe) edge and no Reject edge: it is
        // not historical, and it has passed review.

        // ---- from Tombstoned ----
        // tombstoned is absolute terminal.

        m
    })
}
