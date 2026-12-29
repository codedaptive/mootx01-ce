// codechi:test rit
use std::collections::HashMap;
use crate::note_ir::NoteIR;
use crate::resident::lineage_screen_survivors::lineage_screen_survivors;
use crate::fixed_drawer::fixed_drawer;
use locus_kit::adjectives::{AdjectiveSensitivity, State};
use locus_kit::drawer::Drawer;
use uuid::Uuid;

fn note(key: &str) -> NoteIR {
    NoteIR::new(key, vec![], HashMap::new(), vec![], vec![], "", None, None)
}

fn drawer(lineage: &str, sensitivity: AdjectiveSensitivity, state: State) -> Drawer {
    // LocusKit `Drawer::adjective_sensitivity` reads sensitivity from bits 6..11;
    // adjectives.rs defines state in bits 0..5 and the sensitivity raw values.
    fixed_drawer("row", "content", Uuid::parse_str(lineage).unwrap(), (sensitivity.raw_value() << 6) | state.raw_value())
}

#[test]
fn restricted_and_secret_stable_lineages_are_rejected() {
    let restricted = drawer("6536d7da-3d05-4dc5-624e-0bc079568151", AdjectiveSensitivity::Restricted, State::Active);
    let secret = drawer("3ad126b0-cb86-b1df-f608-71930aeee469", AdjectiveSensitivity::Secret, State::Active);
    assert!(lineage_screen_survivors(vec![note("Area/Note"), note("Area/Other")], &[restricted, secret]).is_empty());
}

#[test]
fn explicit_and_frontmatter_lineages_are_screened() {
    let mut explicit = note("first");
    explicit.moot_id = Some(Uuid::parse_str("11111111-1111-1111-1111-111111111111").unwrap());
    let mut frontmatter = note("second");
    frontmatter.frontmatter.insert("moot_id".into(), "22222222-2222-2222-2222-222222222222".into());
    let rows = [
        drawer("11111111-1111-1111-1111-111111111111", AdjectiveSensitivity::Restricted, State::Active),
        drawer("22222222-2222-2222-2222-222222222222", AdjectiveSensitivity::Secret, State::Active),
    ];
    assert!(lineage_screen_survivors(vec![explicit, frontmatter], &rows).is_empty());
}

#[test]
fn protected_row_in_any_state_blocks_even_with_normal_row() {
    let lineage = "6536d7da-3d05-4dc5-624e-0bc079568151";
    for state in [State::Superseded, State::Tombstoned, State::Rejected] {
        let rows = [drawer(lineage, AdjectiveSensitivity::Normal, State::Active), drawer(lineage, AdjectiveSensitivity::Restricted, state)];
        assert!(lineage_screen_survivors(vec![note("Area/Note")], &rows).is_empty());
    }
}

#[test]
fn normal_elevated_and_unmatched_notes_survive_in_order() {
    let first = note("Area/Note");
    let blocked = note("Inbox/Thought");
    let second = note("Area/Other");
    let unmatched = note("unmatched");
    let rows = [
        drawer("6536d7da-3d05-4dc5-624e-0bc079568151", AdjectiveSensitivity::Normal, State::Active),
        drawer("7ef8f6f1-8bbc-58b6-e09b-6be0e3b6e9a9", AdjectiveSensitivity::Secret, State::Active),
        drawer("3ad126b0-cb86-b1df-f608-71930aeee469", AdjectiveSensitivity::Elevated, State::Active),
    ];
    assert_eq!(lineage_screen_survivors(vec![first.clone(), blocked, second.clone(), unmatched.clone()], &rows), vec![first, second, unmatched]);
}
