// codechi:test rit
use crate::note_ir::{Block, NoteIR};
use crate::resident::startup_classification::StartupClassification;
use crate::fixed_drawer::fixed_drawer;
use locus_kit::{adjectives::State, drawer::Drawer};
use std::collections::HashMap;
use uuid::Uuid;

fn note(body: &str) -> NoteIR {
    NoteIR::new("note", vec![Block::markdown(body)], HashMap::new(), vec![], vec![], "", None, None)
}

fn row(lineage: Uuid, content: &str, state: State) -> Drawer {
    fixed_drawer("row", content, lineage, state.raw_value())
}

#[test]
fn shared_startup_classification_vectors() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../Tests/VaultKitTests/Fixtures/resident/startup_classification.json"))).unwrap();
    let lineage = Uuid::from_u128(1);
    for case in fixture["cases"].as_array().unwrap() {
        let rows: Vec<_> = case["rows"].as_array().unwrap().iter().map(|r| {
            let state = if r["state"] == "superseded" { State::Superseded } else { State::Active };
            let mut drawer = row(lineage, r["content"].as_str().unwrap(), state);
            if r["tombstoned"].as_bool().unwrap() { drawer.tombstoned_at = Some(1); }
            drawer
        }).collect();
        let expected = match case["classification"].as_str().unwrap() {
            "importNormally" => StartupClassification::ImportNormally,
            "awaitExport" => StartupClassification::AwaitExport,
            other => panic!("unknown classification {other}"),
        };
        assert_eq!(StartupClassification::of(&note(case["body"].as_str().unwrap()), lineage, &rows), expected, "{}", case["name"]);
    }
}

#[test]
fn superseded_match_with_a_tombstone_timestamp_is_excluded() {
    let lineage = Uuid::from_u128(1);
    let mut stamped = row(lineage, "old", State::Superseded);
    stamped.tombstoned_at = Some(1);
    assert_eq!(StartupClassification::of(&note("old"), lineage, &[stamped]), StartupClassification::ImportNormally);
}

#[test]
fn other_lineage_is_ignored() {
    let rows = [row(Uuid::from_u128(2), "old", State::Superseded)];
    assert_eq!(StartupClassification::of(&note("old"), Uuid::from_u128(1), &rows), StartupClassification::ImportNormally);
}
