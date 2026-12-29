//! ExchangeAdapter write-side tests that write real export files in a temp directory:
//! `from_ir` / `to_ir` round trips, the export name taken from the destination filename,
//! and nested directory creation with deterministic bytes. The fixture-only decode and
//! encode tests are the unit program's `exchange_adapter.rs`.

use std::path::Path;

use vault_kit::{Block, FactIR, ExchangeAdapter, NoteIR, VaultAdapter};

use crate::common;
use common::TempPath;

/// Path of the shared golden fixture, relative to the crate manifest.
const FIXTURE_PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../Tests/VaultKitTests/Fixtures/exchange_export_golden.json"
);

/// A fresh export directory, removed when the calling test ends. The caller
/// writes its export file inside it through `path()`.
fn temp_export_dir() -> TempPath {
    TempPath::dir("vk-export-01")
}

#[test]
fn round_trip_to_ir_from_ir_golden_fixture() {
    let adapter = ExchangeAdapter::new();
    let notes = adapter.to_ir(Path::new(FIXTURE_PATH)).expect("to_ir");
    let export_dir = temp_export_dir();
    let out = export_dir.path().join("golden-palace.json");
    adapter.from_ir(&notes, &out).expect("from_ir");
    let reread = adapter.to_ir(&out).expect("re-read");
    assert_eq!(reread, notes);
}

#[test]
fn round_trip_generated_format_representable_notes() {
    let adapter = ExchangeAdapter::new();
    // Format-representable fields only; includes unicode, slashes, and
    // quotes in content.
    let mut rich = NoteIR::new(
        "gen-001",
        vec![Block::markdown("Slash /path/ and \"quotes\" and ünïcödé ✓")],
        std::collections::HashMap::new(),
        Vec::new(),
        vec!["a".to_string(), "b".to_string()],
        "x/y",
        None,
        None,
    );
    let mut fact2 = FactIR::new("s2", "p2", "o2");
    fact2.valid_from = Some("2024-01-02T03:04:05.000Z".to_string());
    fact2.valid_to = Some("2025-01-02T03:04:05.000Z".to_string());
    fact2.confidence = Some(0.5);
    rich.facts = vec![FactIR::new("s", "p", "o"), fact2];
    rich.path_components = vec!["x".to_string(), "y".to_string()];
    rich.scope.insert("userId".to_string(), "u-1".to_string());
    rich.scope.insert("agentId".to_string(), "ag-2".to_string());
    rich.kind = "journal".to_string();
    let flat = NoteIR::new(
        "gen-000-flat",
        vec![Block::markdown("flat legacy shape")],
        std::collections::HashMap::new(),
        Vec::new(),
        Vec::new(),
        "",
        None,
        None,
    );
    let generated = vec![rich, flat];

    let export_dir = temp_export_dir();
    let out = export_dir.path().join("generated.json");
    adapter.from_ir(&generated, &out).expect("from_ir");
    let reread = adapter.to_ir(&out).expect("re-read");
    // to_ir returns sorted by stable_source_key; compare same order.
    let mut expected = generated;
    expected.sort_by(|a, b| a.stable_source_key.cmp(&b.stable_source_key));
    assert_eq!(reread, expected);
}

#[test]
fn from_ir_derives_name_from_destination_filename() {
    let adapter = ExchangeAdapter::new();
    let export_dir = temp_export_dir();
    let out = export_dir.path().join("my-estate.json");
    let note = NoteIR::new(
        "n1",
        vec![Block::markdown("x")],
        std::collections::HashMap::new(),
        Vec::new(),
        Vec::new(),
        "",
        None,
        None,
    );
    adapter.from_ir(&[note], &out).expect("from_ir");
    let decoded = adapter
        .decode(&std::fs::read(&out).expect("read"))
        .expect("decode");
    assert_eq!(decoded.name, "my-estate");
}

#[test]
fn from_ir_creates_directories_and_is_deterministic() {
    let adapter = ExchangeAdapter::new();
    let notes = adapter.to_ir(Path::new(FIXTURE_PATH)).expect("to_ir");
    let export_dir = temp_export_dir();
    let out = export_dir.path().join("deep/nested/palace.json");
    adapter.from_ir(&notes, &out).expect("from_ir");
    let first = std::fs::read(&out).expect("read");
    std::fs::remove_file(&out).expect("remove first export");
    // Same notes in reversed order: identical bytes (canonical sort).
    let reversed: Vec<NoteIR> = notes.into_iter().rev().collect();
    adapter.from_ir(&reversed, &out).expect("from_ir again");
    let second = std::fs::read(&out).expect("re-read");
    assert_eq!(first, second);
}

