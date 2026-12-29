// codechi:test rit
//! An encrypted SQLite estate wires semantic recall through the DrawerStore's
//! shared, already-keyed storage.

use std::collections::BTreeMap;

use crate::test_support;
use test_support::SelectedV2Session;

use aria_mcp::{
    estate_registry::{EstateOpening, EstateRegistry},
};
use serving_lib::JsonValue;

use crate::scratch;
use scratch::ScratchDir;

use super::support::is_success;

// ---------------------------------------------------------------------------
// 5. Encrypted estate wires semantic recall via shared DrawerStore storage
// ---------------------------------------------------------------------------

/// Prove that an encrypted SQLite estate (db.key sibling present) wires
/// semantic recall — Corpus + VectorStore share the DrawerStore's already-keyed
/// `Storage` connection, which `EstateRegistry` hands to GLK `wire_glk_substores`.
///
/// This guards the Windows-ARM NOTADB case: a SECOND `SqliteStorage` handle on
/// the encrypted file fails to apply `PRAGMA key` on Windows ARM, returning
/// NOTADB on the first SQL executed by `Corpus::open_many`. Sharing the
/// DrawerStore's storage (which already received `PRAGMA key`) with all
/// sub-stores avoids the second connection entirely.
///
/// On macOS the two-handle path also works (both handles receive the key via
/// `resolve_install_encryption`), so this test verifies the shared-storage path
/// is equally correct on macOS — one connection, all tables, same schema.
#[test]
fn sqlite_encrypted_estate_semantic_lanes_lit() {
    // The config override sets a process fallback read by every registry constructor.
    if crate::reexec::run_in_child() {
        return;
    }

    use persistence_kit::ensure_install_key;

    // Create a per-estate scratch directory so the db.key sibling is estate-local.
    // `resolve_install_encryption` reads the key from the PARENT dir of the
    // estate.sqlite file — exactly the layout `ensure_install_key` writes.
    let dir = ScratchDir::new("aria_mcp_enc_estate");
    genius_locus_kit::EstateCatalog::set_configuration_directory_override(Some(dir.path().to_path_buf()));
    let path = dir.join("estate.sqlite").to_string_lossy().into_owned();

    let backup_scratch = ScratchDir::new("aria_mcp_enc_estate_backup");
    let backup = persistence_kit::InstallKeyBackup::Directory(backup_scratch.join("backup"));
    ensure_install_key(dir.path(), &backup).expect("ensure_install_key must succeed");

    let session = SelectedV2Session::new(
        EstateRegistry::new_sqlite_with(
            &path,
            "test-owner-enc",
            EstateOpening { install_key_backup: Some(backup.clone()), ..EstateOpening::REGISTERED },
            persistence_kit::EstateEncryptionConfig::plaintext(),
        )
        .expect("new_sqlite_with must succeed on an encrypted estate"),
    );

    // Verify the Corpus is registered — semantic recall lanes are live.
    {
        let coord = session.coord.lock().unwrap();
        assert!(
            coord.has_corpus(&session.default.handle),
            "encrypted SQLite estate must have a Corpus registered (shared-storage wiring)"
        );
    }

    // Impatient capture → immediate BM25 search via the shared encrypted storage.
    let capture_args = args![
        "content" => "the barn owl hunts at dusk over open fields",
        "subject" => "the barn owl hunts at dusk over open fields",
        "location" => "memories/birds",
        "impatient" => true,
    ];
    let capture_result = session.call("moot_file_memory", &capture_args)
        .expect("moot_file_memory dispatch must not fail on encrypted estate");
    assert!(
        is_success(&capture_result),
        "impatient moot_file_memory must succeed on encrypted estate; got: {capture_result:?}"
    );

    let search_args = args![
        "query" => "barn owl dusk",
        "scoring" => "rrf",
    ];
    let search_result = session.call("moot_memory_search", &search_args)
        .expect("moot_memory_search dispatch must not fail on encrypted estate");
    assert!(
        is_success(&search_result),
        "moot_memory_search must succeed on encrypted estate; got: {search_result:?}"
    );

    let rows = search_result["structuredContent"]["data"]["results"]
        .as_array()
        .expect("selected-v2 search rows");
    assert!(rows.iter().any(|row| row["subject"].as_str().unwrap_or("").contains("barn owl")),
        "search result must contain captured subject; got: {search_result}");
}
