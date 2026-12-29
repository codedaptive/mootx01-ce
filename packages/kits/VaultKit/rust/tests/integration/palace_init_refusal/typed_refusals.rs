//! Each refused open site returns the typed refusal and writes nothing.

use std::path::Path;
use std::sync::{Arc, Mutex};

use super::support::{
    assert_refused, estate_counts, import_mem_palace, import_palace, open_estate,
    with_refusing_seam, write_chroma_only_palace, write_kg_only_palace, FIXTURE_PALACE,
};
use crate::common::TempPath;

/// The chroma read in `import_palace` returns the typed refusal, and the refused import writes
/// nothing. The palace holds only `palace/chroma.sqlite3`, so the chroma open is the first store
/// the import reaches.
#[test]
fn import_palace_chroma_refusal_is_typed_and_writes_nothing() {
    let palace = TempPath::dir("init-refusal-palace-chroma");
    write_chroma_only_palace(palace.path());
    let (coord, handle) = open_estate();
    let coord = Arc::new(Mutex::new(coord));
    let before = estate_counts(&coord.lock().unwrap(), &handle);

    let (result, seam) = with_refusing_seam(|| import_palace(&coord, &handle, palace.path()));

    let err = result.expect_err("the chroma open must be refused by the initialise gate");
    assert_refused(&err, &seam);
    assert_eq!(
        estate_counts(&coord.lock().unwrap(), &handle),
        before,
        "a refused chroma open must add no drawer, tunnel, fact or receipt"
    );
}

/// The knowledge-graph read in `import_palace` returns the typed refusal, and the refused import
/// writes nothing. The palace holds only `knowledge_graph.sqlite3`, so the KG open is the first
/// store the import reaches.
#[test]
fn import_palace_kg_refusal_is_typed_and_writes_nothing() {
    let palace = TempPath::dir("init-refusal-palace-kg");
    write_kg_only_palace(palace.path());
    let (coord, handle) = open_estate();
    let coord = Arc::new(Mutex::new(coord));
    let before = estate_counts(&coord.lock().unwrap(), &handle);

    let (result, seam) = with_refusing_seam(|| import_palace(&coord, &handle, palace.path()));

    let err = result.expect_err("the knowledge-graph open must be refused by the initialise gate");
    assert_refused(&err, &seam);
    assert_eq!(
        estate_counts(&coord.lock().unwrap(), &handle),
        before,
        "a refused knowledge-graph open must add no drawer, tunnel, fact or receipt"
    );
}

#[test]
fn mem_palace_adapter_open_refusal_is_typed_and_writes_nothing() {
    let (coord, handle) = open_estate();
    let coord = Arc::new(Mutex::new(coord));
    let before = estate_counts(&coord.lock().unwrap(), &handle);

    let (result, seam) =
        with_refusing_seam(|| import_mem_palace(&coord, &handle, Path::new(FIXTURE_PALACE)));

    let err = result.expect_err("the adapter's chroma open must be refused by the initialise gate");
    assert_refused(&err, &seam);
    assert_eq!(
        estate_counts(&coord.lock().unwrap(), &handle),
        before,
        "a refused adapter open must add no drawer, tunnel, fact or receipt"
    );
}
