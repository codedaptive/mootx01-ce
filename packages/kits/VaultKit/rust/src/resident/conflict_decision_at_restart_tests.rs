// codechi:test rit
use crate::note_ir::{Block, NoteIR};
use crate::resident::{conflict_decision::ConflictDecision, synced_note::SyncedNote};
use crate::canonical_index::CanonicalIndex;
use crate::fixed_drawer::fixed_drawer;
use crate::{VaultExportManifest, VaultExportManifestEntry};
use locus_kit::{adjectives::{AdjectiveExportability, State}, drawer::Drawer};
use std::collections::HashMap;
use uuid::Uuid;

/// SHA-256 of "abc" (FIPS 180-2 example).
const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
const STAMPED_ROW: &str = "11111111-1111-1111-1111-111111111111";
const ESTATE_ROW: &str = "22222222-2222-2222-2222-222222222222";

fn lineage() -> Uuid { Uuid::from_u128(1) }

fn note(body: &str) -> NoteIR {
    let mut note = NoteIR::new("w/r/note", vec![Block::markdown(body)], HashMap::new(), vec![], vec![], "", None, None);
    note.moot_id = Some(lineage());
    note
}

fn row(id: &str, content: &str, state: State, exportability: AdjectiveExportability) -> Drawer {
    fixed_drawer(id, content, lineage(), state.raw_value() | (exportability.raw_value() << 12))
}

fn manifest(sha256: &str, drawer_id: &str) -> VaultExportManifest {
    let mut manifest = VaultExportManifest::empty();
    manifest.files.insert("w/r/note.md".into(), VaultExportManifestEntry::new(sha256.into(), Some(drawer_id.into())));
    manifest
}

#[test]
fn stamped_double_change_keeps_the_believed_row_and_names_it() {
    let rows = [row(STAMPED_ROW, "old body", State::Superseded, AdjectiveExportability::Public),
        row(ESTATE_ROW, "estate body", State::Active, AdjectiveExportability::Public)];
    let decided = ConflictDecision::at_restart(&note("vault body"), lineage(), "vault text", Some(&manifest(ABC, STAMPED_ROW)), &CanonicalIndex::new(manifest(ABC, STAMPED_ROW).files.keys()), &rows);
    assert_eq!(decided, (ConflictDecision::DoubleChange {
        lineage: lineage(),
        estate_content: "estate body".into(),
        baseline: SyncedNote { estate_content: "estate body".into(), vault_path: "w/r/note.md".into(), vault_text: "vault text".into() },
        write_back: true,
    }, Some(ESTATE_ROW.into())));
}

#[test]
fn stamped_double_change_on_a_private_row_does_not_write_back() {
    let rows = [row(ESTATE_ROW, "estate body", State::Active, AdjectiveExportability::Private)];
    let (decision, row_id) = ConflictDecision::at_restart(&note("vault body"), lineage(), "vault text", Some(&manifest(ABC, STAMPED_ROW)), &CanonicalIndex::new(manifest(ABC, STAMPED_ROW).files.keys()), &rows);
    assert!(matches!(decision, ConflictDecision::DoubleChange { write_back: false, .. }));
    assert_eq!(row_id.as_deref(), Some(ESTATE_ROW));
}

#[test]
fn stamp_with_neither_side_changed_is_skipped() {
    let rows = [row(STAMPED_ROW, "estate body", State::Active, AdjectiveExportability::Public)];
    let decided = ConflictDecision::at_restart(&note("vault body"), lineage(), "abc", Some(&manifest(ABC, STAMPED_ROW)), &CanonicalIndex::new(manifest(ABC, STAMPED_ROW).files.keys()), &rows);
    assert_eq!(decided, (ConflictDecision::Skip, None));
}

#[test]
fn stamp_with_only_the_vault_changed_imports() {
    let rows = [row(STAMPED_ROW, "estate body", State::Active, AdjectiveExportability::Public)];
    let decided = ConflictDecision::at_restart(&note("vault body"), lineage(), "vault text", Some(&manifest(ABC, STAMPED_ROW)), &CanonicalIndex::new(manifest(ABC, STAMPED_ROW).files.keys()), &rows);
    assert_eq!(decided, (ConflictDecision::Import, None));
}

#[test]
fn stamp_with_only_the_estate_changed_awaits_export() {
    let rows = [row(ESTATE_ROW, "estate body", State::Active, AdjectiveExportability::Public)];
    let decided = ConflictDecision::at_restart(&note("vault body"), lineage(), "abc", Some(&manifest(ABC, STAMPED_ROW)), &CanonicalIndex::new(manifest(ABC, STAMPED_ROW).files.keys()), &rows);
    assert_eq!(decided, (ConflictDecision::AwaitExport, None));
}

#[test]
fn no_manifest_and_a_body_matching_no_row_imports_without_stamp() {
    let rows = [row(ESTATE_ROW, "estate body", State::Active, AdjectiveExportability::Public)];
    let decided = ConflictDecision::at_restart(&note("vault body"), lineage(), "vault text", None, &CanonicalIndex::default(), &rows);
    assert_eq!(decided, (ConflictDecision::ImportWithoutStamp, None));
}

#[test]
fn no_manifest_and_a_superseded_match_awaits_export() {
    let rows = [row(STAMPED_ROW, "vault body", State::Superseded, AdjectiveExportability::Public),
        row(ESTATE_ROW, "estate body", State::Active, AdjectiveExportability::Public)];
    let decided = ConflictDecision::at_restart(&note("vault body"), lineage(), "vault text", None, &CanonicalIndex::default(), &rows);
    assert_eq!(decided, (ConflictDecision::AwaitExport, None));
}

#[test]
fn no_baseline_startup_superseded_match_awaits_export() {
    let rows = [row(STAMPED_ROW, "old body", State::Superseded, AdjectiveExportability::Public)];
    assert_eq!(ConflictDecision::at_restart(&note("old body"), lineage(), "text", None, &CanonicalIndex::default(), &rows), (ConflictDecision::AwaitExport, None));
}

#[test]
fn a_tombstoned_row_is_not_the_believed_row() {
    let mut tombstoned = row(STAMPED_ROW, "estate body", State::Active, AdjectiveExportability::Public);
    tombstoned.tombstoned_at = Some(5);
    let decided = ConflictDecision::at_restart(&note("vault body"), lineage(), "vault text", Some(&manifest(ABC, STAMPED_ROW)), &CanonicalIndex::new(manifest(ABC, STAMPED_ROW).files.keys()), &[tombstoned]);
    assert_eq!(decided, (ConflictDecision::Import, None));
}
