// codechi:test rit
use crate::resident::{resident_baselines::ResidentBaselines, synced_note::SyncedNote};
use std::collections::HashSet;
use uuid::Uuid;

fn baseline(path: &str, text: &str) -> SyncedNote {
    SyncedNote { estate_content: "estate".into(), vault_path: path.into(), vault_text: text.into() }
}

#[test]
fn default_is_empty_and_set_stores_synced_note() {
    let mut baselines = ResidentBaselines::default();
    let id = Uuid::from_u128(1);
    assert_eq!(baselines.synced(id), None);
    assert_eq!(baselines.stale_text("a.md"), None);
    baselines.set_baseline(baseline("a.md", "one"), id);
    assert_eq!(baselines.synced(id), Some(&baseline("a.md", "one")));
}

#[test]
fn move_preserves_old_text_and_clears_new_path_staleness() {
    let mut baselines = ResidentBaselines::default();
    let id = Uuid::from_u128(1);
    baselines.set_baseline(baseline("old.md", "old text"), id);
    baselines.record_stale_text("new.md", "obsolete");
    baselines.set_baseline(baseline("new.md", "new text"), id);
    assert_eq!(baselines.stale_text("old.md"), Some("old text"));
    assert_eq!(baselines.stale_text("new.md"), None);
    assert_eq!(baselines.synced(id), Some(&baseline("new.md", "new text")));
}

#[test]
fn setting_same_path_clears_staleness() {
    let mut baselines = ResidentBaselines::default();
    let id = Uuid::from_u128(1);
    baselines.set_baseline(baseline("a.md", "old"), id);
    baselines.record_stale_text("a.md", "stale");
    baselines.set_baseline(baseline("a.md", "new"), id);
    assert_eq!(baselines.stale_text("a.md"), None);
    assert_eq!(baselines.synced(id), Some(&baseline("a.md", "new")));
}

#[test]
fn forget_path_removes_only_stale_text_at_that_path() {
    let mut baselines = ResidentBaselines::default();
    baselines.record_stale_text("a.md", "a");
    baselines.record_stale_text("b.md", "b");
    baselines.forget_path("a.md");
    assert_eq!(baselines.stale_text("a.md"), None);
    assert_eq!(baselines.stale_text("b.md"), Some("b"));
}

#[test]
fn clear_removes_baselines_and_stale_text() {
    let mut baselines = ResidentBaselines::default();
    let id = Uuid::from_u128(1);
    baselines.set_baseline(baseline("a.md", "a"), id);
    baselines.record_stale_text("b.md", "b");
    baselines.clear();
    assert_eq!(baselines.synced(id), None);
    assert_eq!(baselines.stale_text("b.md"), None);
}

#[test]
fn lineage_for_prefers_path_match_over_smaller_uuid() {
    let mut baselines = ResidentBaselines::default();
    let (a, b) = (Uuid::from_u128(1), Uuid::from_u128(2));
    baselines.set_baseline(baseline("other.md", "a"), a);
    baselines.set_baseline(baseline("target.md", "b"), b);
    assert_eq!(baselines.lineage_for(&HashSet::from([a, b]), "target.md"), Some(b));
}

#[test]
fn lineage_for_falls_back_to_lowest_synced_uuid() {
    let mut baselines = ResidentBaselines::default();
    let (a, b, c) = (Uuid::from_u128(1), Uuid::from_u128(2), Uuid::from_u128(3));
    baselines.set_baseline(baseline("b.md", "b"), b);
    baselines.set_baseline(baseline("c.md", "c"), c);
    assert_eq!(baselines.lineage_for(&HashSet::from([c, a, b]), "none.md"), Some(b));
    assert_eq!(baselines.lineage_for(&HashSet::from([a]), "none.md"), None);
}
