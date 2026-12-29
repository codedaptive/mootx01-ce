use crate::row_state::RowState;

#[cfg(test)]
mod can_transition_tests;

/// Returns true iff `(from, verb) → to` is a legal § 10 verb edge.
/// Used by Substrate.mutate and withdraw, not for § 9 RowVerb transitions.
/// A rejected row admits only expunge to tombstoned (S-16).
pub fn can_transition(from: RowState, to: RowState, verb: &str) -> bool {
    transition(from, verb) == Some(to)
}

fn transition(from: RowState, verb: &str) -> Option<RowState> {
    use RowState::*;
    match (from, verb) {
        // From active:
        (Active, "contest") => Some(Contested),
        (Active, "supersede") => Some(Superseded),
        (Active, "withdraw") => Some(Withdrawn),
        (Active, "expunge") => Some(Tombstoned),
        (Active, "decay") => Some(Decayed),
        (Active, "expire") => Some(Expired),
        // From pending:
        (Pending, "confirm") => Some(Accepted),
        (Pending, "reject") => Some(Rejected),
        (Pending, "contest") => Some(Contested),
        (Pending, "automated_confirm") => Some(Accepted),
        (Pending, "actuator_confirm") => Some(Accepted),
        (Pending, "withdraw") => Some(Withdrawn),
        (Pending, "expunge") => Some(Tombstoned),
        // From contested:
        (Contested, "confirm") => Some(Accepted),
        (Contested, "reject") => Some(Rejected),
        (Contested, "supersede") => Some(Superseded),
        (Contested, "withdraw") => Some(Withdrawn),
        // A contested row is expunged from contested (cookbook § 9.3
        // δ(contested, expunge) = tombstoned); shares the § 9 edge
        // (Contested, Tombstone). S-3 does not bar it: only Accepted is closed.
        (Contested, "expunge") => Some(Tombstoned),
        // From accepted:
        (Accepted, "contest") => Some(Contested),
        (Accepted, "supersede") => Some(Superseded),
        (Accepted, "withdraw") => Some(Withdrawn),
        (Accepted, "decay") => Some(Decayed),
        // From superseded:
        (Superseded, "withdraw") => Some(Withdrawn),
        (Superseded, "expunge") => Some(Tombstoned),
        (Superseded, "lineage_advance") => Some(Decayed),
        // revive surface (§9.3): every Cluster-B state confirms back to
        // active. The superseded lineage-conflict rule is enforced in
        // LocusKit's revive guard, not here (this table is stateless).
        (Superseded, "confirm") => Some(Active),
        // From decayed:
        (Decayed, "withdraw") => Some(Withdrawn),
        (Decayed, "expunge") => Some(Tombstoned),
        (Decayed, "confirm") => Some(Active),
        // From withdrawn:
        (Withdrawn, "confirm") => Some(Active),
        (Withdrawn, "expunge") => Some(Tombstoned),
        // From expired:
        (Expired, "withdraw") => Some(Withdrawn),
        (Expired, "expunge") => Some(Tombstoned),
        (Expired, "confirm") => Some(Active),
        // From rejected:
        (Rejected, "expunge") => Some(Tombstoned),
        // Tombstoned: terminal.
        _ => None,
    }
}
