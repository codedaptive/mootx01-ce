// codechi:test rit
use crate::note_ir::{Block, NoteIR};
use crate::resident::{restart_decision::RestartDecision, startup_classification::StartupClassification};
use crate::canonical_index::CanonicalIndex;
use crate::fixed_drawer::fixed_drawer;
use crate::{VaultExportManifest, VaultExportManifestEntry};
use locus_kit::adjectives::State;
use serde_json::Value;
use std::collections::HashMap;
use uuid::Uuid;

#[test]
fn restart_stamp_vectors() {
    let vectors: Value = serde_json::from_str(include_str!("../../../Tests/VaultKitTests/Fixtures/resident/restart_stamp.json")).unwrap();
    for case in vectors["cases"].as_array().unwrap() {
        let stamp = case["stamp"].as_object().map(|stamp| VaultExportManifestEntry::new(
            stamp["sha256"].as_str().unwrap().into(),
            stamp["drawerID"].as_str().map(str::to_owned),
        ));
        let s35 = match case["s35"].as_str().unwrap() {
            "importNormally" => StartupClassification::ImportNormally,
            "awaitExport" => StartupClassification::AwaitExport,
            other => panic!("unknown classification {other}"),
        };
        let expected = match case["expected"].as_str().unwrap() {
            "conflict" => RestartDecision::Conflict,
            "importNote" => RestartDecision::ImportNote,
            "awaitExport" => RestartDecision::AwaitExport,
            "unchanged" => RestartDecision::Unchanged,
            "importWithoutStamp" => RestartDecision::ImportWithoutStamp,
            other => panic!("unknown outcome {other}"),
        };
        assert_eq!(RestartDecision::decide(
            stamp.as_ref(), case["manifestVersion"].as_i64(), case["vaultText"].as_str().unwrap(),
            case["believedRowID"].as_str(), s35, case["bodyMatchesNoRow"].as_bool().unwrap(),
        ), expected, "{}", case["name"]);
    }
}

fn startup_note(body: &str) -> NoteIR {
    NoteIR::new("w/r/note", vec![Block::markdown(body)], HashMap::new(), vec![], vec![], "", None, None)
}

#[test]
fn canonical_key_restart_finds_equivalent_stamp() {
    let lineage = Uuid::from_u128(1);
    let note = NoteIR::new("café", vec![Block::markdown("abc")], HashMap::new(), vec![], vec![], "", None, None);
    let row = fixed_drawer("row", "abc", lineage, State::Active.raw_value());
    let manifest = VaultExportManifest::decode("{\"version\":2,\"exportedAt\":\"old\",\"files\":{\"cafe\u{301}.md\":{\"sha256\":\"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad\",\"drawerID\":\"row\"}}}".as_bytes()).unwrap();
    assert_eq!(RestartDecision::for_note(&note, lineage, "abc", Some(&manifest), &CanonicalIndex::new(manifest.files.keys()), &[row]), RestartDecision::Unchanged);
}

#[test]
fn canonical_key_restart_non_equivalent_key_is_not_found() {
    let lineage = Uuid::from_u128(1);
    let note = NoteIR::new("café", vec![Block::markdown("abc")], HashMap::new(), vec![], vec![], "", None, None);
    let row = fixed_drawer("row", "abc", lineage, State::Active.raw_value());
    let manifest = VaultExportManifest::decode(br#"{"version":2,"exportedAt":"old","files":{"cafe.md":{"sha256":"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","drawerID":"row"}}}"#).unwrap();
    assert_eq!(RestartDecision::for_note(&note, lineage, "abc", Some(&manifest), &CanonicalIndex::new(manifest.files.keys()), &[row]), RestartDecision::ImportNote);
}

#[test]
fn a_lineage_whose_only_row_has_a_tombstone_timestamp_imports_the_note() {
    let lineage = Uuid::from_u128(1);
    let mut tombstoned = fixed_drawer("row", "old", lineage, State::Active.raw_value());
    tombstoned.tombstoned_at = Some(1);
    assert_eq!(RestartDecision::for_note(&startup_note("new"), lineage, "new", None, &CanonicalIndex::default(), &[tombstoned]), RestartDecision::ImportNote);
}

#[test]
fn a_lineage_whose_only_row_is_in_the_tombstoned_state_imports_the_note() {
    let lineage = Uuid::from_u128(1);
    let tombstoned = fixed_drawer("row", "old", lineage, State::Tombstoned.raw_value());
    assert_eq!(RestartDecision::for_note(&startup_note("new"), lineage, "new", None, &CanonicalIndex::default(), &[tombstoned]), RestartDecision::ImportNote);
}
