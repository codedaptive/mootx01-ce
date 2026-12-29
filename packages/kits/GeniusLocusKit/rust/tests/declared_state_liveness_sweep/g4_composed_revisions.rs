// codechi:test zit
// MARK: - G4: composed revisions (operator level)

use std::collections::BTreeSet;

use genius_locus_kit::composed_recall_operators::{self as ops, ComposedRevisionRow, ComposedRow, ComposedUnit};

use super::support::{assert_live_set, cluster_a, raws, SUPERSEDED};

fn composed_row(id: &str) -> ComposedRow {
    ComposedRow { id: id.to_string(), event_time: 0, wing: "wing".to_string(), room: "room".to_string() }
}

/// Runs `apply_revisions` over one living row and one superseded row in the
/// same lineage. True when the superseded unit is replaced by the living unit.
fn revision_replaces(living_raw: i64, superseded_raw: i64) -> bool {
    let units = vec![
        ComposedUnit::new(vec![composed_row("living")]),
        ComposedUnit::new(vec![composed_row("superseded")]),
    ];
    let rows = vec![
        ComposedRevisionRow { id: "living".into(), lineage: "lineage-1".into(), state_raw: living_raw },
        ComposedRevisionRow { id: "superseded".into(), lineage: "lineage-1".into(), state_raw: superseded_raw },
    ];
    let out = ops::apply_revisions(&units, &[], &rows);
    out[1].replaced_by == Some(0)
}

/// G4 living axis: a living row (any raw other than 16) replaces the superseded
/// row iff its raw is Cluster A.
#[test]
fn g4_revision_living_set_is_exactly_cluster_a() {
    let observed: BTreeSet<i64> = raws().filter(|&r| revision_replaces(r, SUPERSEDED)).collect();
    assert_live_set("G4 living revision rows", &observed, &cluster_a());
}

/// G4 superseded axis: only raw 16 takes part as a superseded row. Living row
/// fixed at raw 0 (Cluster A).
#[test]
fn g4_revision_superseded_set_is_exactly_16() {
    let observed: BTreeSet<i64> = raws().filter(|&r| revision_replaces(0, r)).collect();
    // A superseded unit is only replaced when its raw is 16; the living row is
    // reported as the replacer. The observed set is the superseded raws that
    // were replaced.
    assert_live_set("G4 superseded revision rows", &observed, &BTreeSet::from([SUPERSEDED]));
}
