//! Controls: the fixtures import with no seam, and an ordinary foreign-file failure stays an
//! `AdapterError`.

use std::sync::{Arc, Mutex};

use vault_kit::{MemPalaceChromaAdapter, VaultAdapter, VaultKitError};

use super::support::{import_palace, open_estate, write_chroma_only_palace, write_kg_only_palace};
use crate::common::TempPath;

/// Control for the chroma refusal. The same chroma-only palace imports normally with no seam
/// installed, so the refusal in `typed_refusals.rs` comes from the seam and not from the fixture.
/// The fixture mirrors `palace_refused_batch/support.rs`, and that folder's refused-chroma tests
/// also import it first with no seam.
#[test]
fn chroma_only_palace_imports_without_the_seam() {
    let palace = TempPath::dir("init-refusal-control-chroma");
    write_chroma_only_palace(palace.path());
    let (coord, handle) = open_estate();
    let coord = Arc::new(Mutex::new(coord));

    let report = import_palace(&coord, &handle, palace.path())
        .expect("the chroma-only fixture must import with no seam installed");

    assert_eq!(report.drawers_written, 1, "the one chroma drawer is written as a new lineage");
}

/// Control for the knowledge-graph refusal. The same KG-only palace imports normally with no seam
/// installed, so the refusal in `typed_refusals.rs` comes from the seam and not from the fixture.
/// The entity becomes one drawer, as `palace_refused_batch/refused_updates.rs` also expects on its
/// first import.
#[test]
fn kg_only_palace_imports_without_the_seam() {
    let palace = TempPath::dir("init-refusal-control-kg");
    write_kg_only_palace(palace.path());
    let (coord, handle) = open_estate();
    let coord = Arc::new(Mutex::new(coord));

    let report = import_palace(&coord, &handle, palace.path())
        .expect("the KG-only fixture must import with no seam installed");

    assert_eq!(report.drawers_written, 1, "the one KG entity is written as a new lineage");
}

/// An ordinary failure on a foreign file keeps its `AdapterError` and is not the typed refusal.
/// The chroma file here is plain text. SQLite opens files lazily, so the open succeeds and the
/// first statement fails. The failure is the segment lookup's, with its existing prefix. This
/// test does not reach the open's own `cannot open ... read-only` branch.
#[test]
fn ordinary_failure_on_a_non_sqlite_chroma_file_stays_an_adapter_error() {
    let palace = TempPath::dir("init-refusal-control-not-sqlite");
    let palace_dir = palace.path().join("palace");
    std::fs::create_dir_all(&palace_dir).expect("create palace dir");
    std::fs::write(
        palace_dir.join("chroma.sqlite3"),
        "plain text, not an SQLite database. ".repeat(8),
    )
    .expect("write the foreign file");

    let err = MemPalaceChromaAdapter::new()
        .to_ir(palace.path())
        .expect_err("a non-SQLite chroma file must be refused");

    match err {
        VaultKitError::AdapterError(msg) => assert!(
            msg.starts_with("prepare segment lookup:") || msg.starts_with("read segment lookup:"),
            "the failure keeps its segment-lookup prefix: {msg}"
        ),
        other => panic!("an ordinary failure must stay an AdapterError, got {other:?}"),
    }
}
