// codechi:test rit
// MARK: - S-100: a frozen handle writes no vector sidecar

use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::Storage;
use std::sync::Arc;
use substrate_types::Fingerprint256;
use synapsekit::VectorStore;
use uuid::Uuid;

use super::support::{open_bare, open_bare_frozen, open_stored, open_stored_frozen, NOW_MS};

// A sidecar path under the system temp directory, unique per call. The file is
// removed when the guard drops, so a failing test leaves nothing behind.
struct SidecarFile(std::path::PathBuf);

impl Drop for SidecarFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

// A sidecar-enabled VectorStore holding one unflushed write. `add_vector` is the
// write-behind path: it updates the resident array and marks the sidecar dirty
// without writing the file, so the next `flush()` has something to write. The
// caller reads the write count after this setup, because the store's first use
// can write the sidecar by itself.
fn dirty_sidecar_store() -> (Arc<VectorStore>, SidecarFile) {
    let path = std::env::temp_dir().join(format!("glk-s100-sidecar-{}.vec", Uuid::new_v4()));
    let guard = SidecarFile(path.clone());
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    storage.open(&VectorStore::schema_declaration()).expect("open vector schema");
    let vs = Arc::new(VectorStore::new(storage, Some(path)));
    vs.add_vector(
        "s100-item",
        &Fingerprint256::new(0xAAAA, 0xBBBB, 0xCCCC, 0xDDDD),
        "s100-model",
        "1",
        NOW_MS,
    )
    .expect("add_vector");
    (vs, guard)
}

// S-100, storage-backed branch: a frozen estate rebuilds its matrix tier in memory
// and writes no vector sidecar, even though the store is dirty.
#[test]
fn rebuild_frozen_stored_does_not_flush_sidecar() {
    let (mut coord, h) = open_stored_frozen();
    let (vs, _sidecar) = dirty_sidecar_store();
    coord.register_vector_store(&h, Arc::clone(&vs));
    let before = vs.sidecar_write_count();

    coord.rebuild_derived_accelerators(&h, NOW_MS).expect("frozen rebuild");

    assert!(coord.matrix_tier(&h).is_some(), "frozen rebuild still installs the tier in memory");
    assert_eq!(
        vs.sidecar_write_count(),
        before,
        "frozen rebuild must not flush the dirty vector sidecar"
    );
}

// S-100, bare branch: the same contract when the estate has no storage.
#[test]
fn rebuild_frozen_bare_does_not_flush_sidecar() {
    let (mut coord, h) = open_bare_frozen();
    let (vs, _sidecar) = dirty_sidecar_store();
    coord.register_vector_store(&h, Arc::clone(&vs));
    let before = vs.sidecar_write_count();

    coord.rebuild_derived_accelerators(&h, NOW_MS).expect("frozen bare rebuild");

    assert!(coord.matrix_tier(&h).is_some(), "frozen bare rebuild still installs the tier in memory");
    assert_eq!(
        vs.sidecar_write_count(),
        before,
        "frozen bare rebuild must not flush the dirty vector sidecar"
    );
}

// Control for the S-100 tests, storage-backed branch: an unfrozen rebuild over the
// same dirty store writes the sidecar, so the write count does show a flush.
#[test]
fn rebuild_unfrozen_stored_flushes_sidecar() {
    let (mut coord, h) = open_stored();
    let (vs, _sidecar) = dirty_sidecar_store();
    coord.register_vector_store(&h, Arc::clone(&vs));
    let before = vs.sidecar_write_count();

    coord.rebuild_derived_accelerators(&h, NOW_MS).expect("unfrozen rebuild");

    assert!(
        vs.sidecar_write_count() > before,
        "unfrozen rebuild must flush the dirty vector sidecar"
    );
}

// Control for the S-100 tests, bare branch: the same observation on a bare estate,
// so the frozen bare test cannot pass merely because the count never moves.
#[test]
fn rebuild_unfrozen_bare_flushes_sidecar() {
    let (mut coord, h) = open_bare();
    let (vs, _sidecar) = dirty_sidecar_store();
    coord.register_vector_store(&h, Arc::clone(&vs));
    let before = vs.sidecar_write_count();

    coord.rebuild_derived_accelerators(&h, NOW_MS).expect("unfrozen bare rebuild");

    assert!(
        vs.sidecar_write_count() > before,
        "unfrozen bare rebuild must flush the dirty vector sidecar"
    );
}
