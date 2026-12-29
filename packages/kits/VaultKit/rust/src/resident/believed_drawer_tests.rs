// codechi:test rit
use crate::resident::believed_drawer::believed_drawer;
use crate::fixed_drawer::fixed_drawer;
use locus_kit::{adjectives::State, drawer::Drawer};
use uuid::Uuid;

fn row(id: &str, lineage: Uuid, state: State) -> Drawer {
    fixed_drawer(id, id, lineage, state.raw_value())
}

#[test]
fn first_believed_row_wins() {
    let id = Uuid::from_u128(1);
    let rows = [row("old", id, State::Superseded), row("first", id, State::Active), row("second", id, State::Pending)];
    assert_eq!(believed_drawer(id, &rows).map(|r| r.id.as_str()), Some("first"));
}

#[test]
fn superseded_only_returns_none() {
    let id = Uuid::from_u128(1);
    assert!(believed_drawer(id, &[row("old", id, State::Superseded)]).is_none());
}

#[test]
fn other_lineage_returns_none() {
    assert!(believed_drawer(Uuid::from_u128(1), &[row("other", Uuid::from_u128(2), State::Active)]).is_none());
}
