// codechi:test rit
use crate::note_ir::{Block, NoteIR};
use crate::resident::{conflict_decision::ConflictDecision, resident_baselines::ResidentBaselines, synced_note::SyncedNote};
use crate::fixed_drawer::fixed_drawer;
use locus_kit::{adjectives::{AdjectiveExportability, State}, drawer::Drawer};
use std::collections::HashMap;
use uuid::Uuid;

fn lineage() -> Uuid { Uuid::from_u128(1) }
fn note(key: &str, body: &str) -> NoteIR {
    let mut note = NoteIR::new(key, vec![Block::markdown(body)], HashMap::new(), vec![], vec![], "", None, None);
    note.moot_id = Some(lineage());
    note
}
fn baseline(path: &str, text: &str) -> SyncedNote {
    SyncedNote { estate_content: "estate old".into(), vault_path: path.into(), vault_text: text.into() }
}
fn baselines(path: &str) -> ResidentBaselines {
    let mut baselines = ResidentBaselines::default();
    baselines.set_baseline(baseline(path, "vault old"), lineage());
    baselines
}
fn row(content: &str, state: State, exportability: AdjectiveExportability) -> Drawer {
    fixed_drawer("row", content, lineage(), state.raw_value() | (exportability.raw_value() << 12))
}
fn active(content: &str, exportability: AdjectiveExportability) -> Drawer {
    row(content, State::Active, exportability)
}

#[test]
fn unchanged_stale_path_is_skipped() {
    let mut b = baselines("new.md");
    b.record_stale_text("old.md", "stale");
    assert_eq!(ConflictDecision::decide(&note("old", "body"), "stale", &b, &[active("estate new", AdjectiveExportability::Public)]), ConflictDecision::Skip);
}

#[test]
fn changed_stale_path_conflicts_with_current_estate() {
    let mut b = baselines("new.md");
    b.record_stale_text("old.md", "stale");
    assert_eq!(ConflictDecision::decide(&note("old", "body"), "edited", &b, &[active("estate new", AdjectiveExportability::Public)]), ConflictDecision::StalePathConflict { lineage: lineage(), estate_content: "estate new".into() });
}

#[test]
fn stale_path_without_believed_drawer_falls_through_to_import() {
    let mut b = baselines("new.md");
    b.record_stale_text("old.md", "stale");
    assert_eq!(ConflictDecision::decide(&note("old", "body"), "stale", &b, &[]), ConflictDecision::Import);
}

#[test]
fn unchanged_synced_path_is_skipped() {
    let b = baselines("note.md");
    assert_eq!(ConflictDecision::decide(&note("note", "body"), "vault old", &b, &[active("estate new", AdjectiveExportability::Public)]), ConflictDecision::Skip);
}

#[test]
fn public_double_change_updates_baseline_and_writes_back() {
    let b = baselines("note.md");
    assert_eq!(ConflictDecision::decide(&note("note", "body"), "vault new", &b, &[active("estate new", AdjectiveExportability::Public)]), ConflictDecision::DoubleChange {
        lineage: lineage(), estate_content: "estate new".into(),
        baseline: SyncedNote { estate_content: "estate new".into(), vault_path: "note.md".into(), vault_text: "vault new".into() }, write_back: true,
    });
}

#[test]
fn private_double_change_does_not_write_back() {
    let b = baselines("note.md");
    assert_eq!(ConflictDecision::decide(&note("note", "body"), "vault new", &b, &[active("estate new", AdjectiveExportability::Private)]), ConflictDecision::DoubleChange {
        lineage: lineage(), estate_content: "estate new".into(),
        baseline: SyncedNote { estate_content: "estate new".into(), vault_path: "note.md".into(), vault_text: "vault new".into() }, write_back: false,
    });
}

#[test]
fn double_change_at_new_path_keeps_synced_vault_text() {
    let b = baselines("old.md");
    assert_eq!(ConflictDecision::decide(&note("new", "body"), "vault new", &b, &[active("estate new", AdjectiveExportability::Public)]), ConflictDecision::DoubleChange {
        lineage: lineage(), estate_content: "estate new".into(),
        baseline: SyncedNote { estate_content: "estate new".into(), vault_path: "old.md".into(), vault_text: "vault old".into() }, write_back: true,
    });
}

#[test]
fn unchanged_estate_body_imports_changed_vault_text() {
    let b = baselines("note.md");
    assert_eq!(ConflictDecision::decide(&note("note", "body"), "vault new", &b, &[active("estate old", AdjectiveExportability::Public)]), ConflictDecision::Import);
}

#[test]
fn no_baseline_imports() {
    let rows = [row("old body", State::Superseded, AdjectiveExportability::Public)];
    assert_eq!(ConflictDecision::decide(&note("note", "old body"), "text", &ResidentBaselines::default(), &rows), ConflictDecision::Import);
}
