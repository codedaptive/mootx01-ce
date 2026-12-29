// codechi:test zut
use crate::resident::rejection_holds::RejectionHolds;
use std::collections::HashSet;

fn paths(items: &[&str]) -> HashSet<String> { items.iter().map(|s| (*s).into()).collect() }
fn reject(holds: &mut RejectionHolds, path: &str, digest: Option<&str>) -> Vec<String> {
    holds.apply_screen(Some(&paths(&[path])), &paths(&[path]), &HashSet::new(), |_| digest.map(str::to_owned))
}

#[test]
fn first_rejection_records_and_withholds() {
    let mut holds = RejectionHolds::default();
    assert_eq!(holds.withholding_paths(), paths(&[]));
    assert_eq!(reject(&mut holds, "a.md", Some("d1")), vec!["a.md"]);
    assert_eq!(holds.withholding_paths(), paths(&["a.md"]));
}

#[test]
fn repeated_digest_is_not_recorded() {
    let mut holds = RejectionHolds::default();
    reject(&mut holds, "a.md", Some("d1"));
    assert!(reject(&mut holds, "a.md", Some("d1")).is_empty());
}

#[test]
fn changed_digest_is_recorded() {
    let mut holds = RejectionHolds::default();
    reject(&mut holds, "a.md", Some("d1"));
    assert_eq!(reject(&mut holds, "a.md", Some("d2")), vec!["a.md"]);
}

#[test]
fn unreadable_first_read_is_recorded_once_then_readable_digest_is_stored() {
    let mut holds = RejectionHolds::default();
    assert_eq!(reject(&mut holds, "a.md", None), vec!["a.md"]);
    assert!(reject(&mut holds, "a.md", None).is_empty());
    assert!(reject(&mut holds, "a.md", Some("d1")).is_empty());
    assert_eq!(reject(&mut holds, "a.md", Some("d2")), vec!["a.md"]);
}

#[test]
fn unreadable_read_keeps_known_digest() {
    let mut holds = RejectionHolds::default();
    reject(&mut holds, "a.md", Some("d1"));
    assert!(reject(&mut holds, "a.md", None).is_empty());
    assert!(reject(&mut holds, "a.md", Some("d1")).is_empty());
    assert_eq!(reject(&mut holds, "a.md", Some("d2")), vec!["a.md"]);
}

#[test]
fn passing_path_in_scope_releases_hold_but_outside_path_remains() {
    let mut holds = RejectionHolds::default();
    reject(&mut holds, "a.md", Some("d1"));
    reject(&mut holds, "b.md", Some("d1"));
    assert!(holds.apply_screen(Some(&paths(&["a.md"])), &paths(&["a.md"]), &paths(&["a.md"]), |_| None).is_empty());
    assert_eq!(holds.withholding_paths(), paths(&["b.md"]));
}

#[test]
fn whole_scope_releases_every_hold_not_rejected() {
    let mut holds = RejectionHolds::default();
    reject(&mut holds, "a.md", Some("d1"));
    reject(&mut holds, "b.md", Some("d1"));
    assert!(holds.apply_screen(None, &paths(&["b.md"]), &paths(&[]), |_| Some("d1".into())).is_empty());
    assert_eq!(holds.withholding_paths(), paths(&["b.md"]));
}

#[test]
fn release_drops_hold_and_allows_recording_again() {
    let mut holds = RejectionHolds::default();
    reject(&mut holds, "a.md", Some("d1"));
    holds.release("a.md");
    assert_eq!(holds.withholding_paths(), paths(&[]));
    assert_eq!(reject(&mut holds, "a.md", Some("d1")), vec!["a.md"]);
}

#[test]
fn newly_rejected_paths_are_returned_in_ascending_order() {
    let mut holds = RejectionHolds::default();
    assert_eq!(holds.apply_screen(None, &paths(&["z.md", "a.md", "m.md"]), &paths(&[]), |_| Some("d1".into())), vec!["a.md", "m.md", "z.md"]);
}
