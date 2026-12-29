// codechi:test rit
use crate::resident::live_lineage_rows::live_lineage_rows;
use crate::fixed_drawer::fixed_drawer;
use locus_kit::{adjectives::State, drawer::Drawer};
use uuid::Uuid;

const LINEAGE: Uuid = Uuid::from_u128(1);

fn row(id: &str, lineage: Uuid, state: State) -> Drawer {
    fixed_drawer(id, id, lineage, state.raw_value())
}

fn live_ids(drawers: &[Drawer]) -> Vec<&str> {
    live_lineage_rows(LINEAGE, drawers).map(|row| row.id.as_str()).collect()
}

#[test]
fn rows_of_the_lineage_in_any_live_state_are_kept_in_order() {
    let rows = [row("active", LINEAGE, State::Active), row("superseded", LINEAGE, State::Superseded), row("pending", LINEAGE, State::Pending)];
    assert_eq!(live_ids(&rows), vec!["active", "superseded", "pending"]);
}

#[test]
fn a_row_with_a_tombstone_timestamp_is_left_out() {
    let mut stamped = row("stamped", LINEAGE, State::Active);
    stamped.tombstoned_at = Some(1);
    assert_eq!(live_ids(&[stamped, row("kept", LINEAGE, State::Active)]), vec!["kept"]);
}

#[test]
fn a_row_in_the_tombstoned_state_is_left_out() {
    assert_eq!(live_ids(&[row("tombstoned", LINEAGE, State::Tombstoned), row("kept", LINEAGE, State::Active)]), vec!["kept"]);
}

#[test]
fn rows_of_other_lineages_are_left_out() {
    assert_eq!(live_ids(&[row("other", Uuid::from_u128(2), State::Active)]), Vec::<&str>::new());
}
