// codechi:test zut
use super::*;

#[test]
fn verb_table_only_edges_are_admitted() {
    use RowState::*;
    for (from, to, verb) in [
        (Pending, Accepted, "confirm"), (Pending, Accepted, "automated_confirm"),
        (Pending, Accepted, "actuator_confirm"), (Contested, Accepted, "confirm"),
        (Superseded, Withdrawn, "withdraw"), (Decayed, Withdrawn, "withdraw"),
        (Expired, Withdrawn, "withdraw"), (Superseded, Decayed, "lineage_advance"),
    ] {
        assert!(can_transition(from, to, verb), "{from:?} --{verb}--> {to:?}");
    }
}
