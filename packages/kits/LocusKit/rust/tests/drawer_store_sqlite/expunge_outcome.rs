// codechi:test rit
//! The expunge outcome's refused-sibling report.

use locus_kit::adjectives::{AdjectiveSensitivity, State, Trust};
use locus_kit::drawer_store::DrawerStore;
use substrate_lib::row_state::RowVerb;
use uuid::Uuid;

use super::support::{NOW, TempDb, open_sqlite, sample_drawer};

/// The caller can tell the expunge was partial: the outcome carries the
/// refused sibling ids in walk order.
#[test]
fn expunge_outcome_reports_refused_siblings() {
    let db = TempDb::new();
    let store = open_sqlite(db.path());
    let lineage = Uuid::new_v4();

    let mut d1 = sample_drawer("d1-outcome-accepted", "w", "r", "accepted-content");
    d1.lineage_id = lineage;
    d1.adjective_bitmap = Trust::Canonical.raw_value() << 18;
    store.add_drawer(&d1, NOW).unwrap();
    store
        .mutate_state(&d1.id, State::Accepted, RowVerb::Promote, "alice", None, NOW + 100)
        .unwrap();

    let mut d2 = sample_drawer("d2-outcome-head", "w", "r", "head-content");
    d2.lineage_id = lineage;
    store.add_drawer(&d2, NOW + 200).unwrap();

    let outcome = store
        .expunge_gated(&d2.id, "test", None, NOW + 300, true, AdjectiveSensitivity::Secret, false)
        .unwrap();
    assert_eq!(
        outcome.refused_sibling_ids,
        vec![d1.id.clone()],
        "the refused accepted sibling must be reported to the caller"
    );
}

/// A lineage with no accepted members: every member is scrubbed and
/// tombstoned, and the outcome reports zero refusals.
#[test]
fn expunge_outcome_empty_for_clean_lineage() {
    let db = TempDb::new();
    let store = open_sqlite(db.path());
    let lineage = Uuid::new_v4();

    let mut d1 = sample_drawer("d1-clean-predecessor", "w", "r", "predecessor-content");
    d1.lineage_id = lineage;
    store.add_drawer(&d1, NOW).unwrap();
    let mut d2 = sample_drawer("d2-clean-head", "w", "r", "head-content");
    d2.lineage_id = lineage;
    store.add_drawer(&d2, NOW + 100).unwrap();

    let outcome = store
        .expunge_gated(&d2.id, "test", None, NOW + 200, true, AdjectiveSensitivity::Secret, false)
        .unwrap();
    assert!(
        outcome.refused_sibling_ids.is_empty(),
        "no refusals in a lineage without accepted members"
    );

    // Gate-admitted members are still scrubbed and tombstoned as before.
    let d1_after = store.get_drawer(&d1.id).unwrap().unwrap();
    assert_eq!(d1_after.adjective_bitmap & 0x3F, State::Tombstoned.raw_value());
    assert_eq!(d1_after.content, "");
    let d2_after = store.get_drawer(&d2.id).unwrap().unwrap();
    assert_eq!(d2_after.adjective_bitmap & 0x3F, State::Tombstoned.raw_value());
    assert_eq!(d2_after.content, "");
}
