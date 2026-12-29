// codechi:test zit

use super::*;


#[test]
fn g6_activate_runs_the_deferred_setup() {
    let scratch = ScratchDir::new("adm_g6");
    let (path, backup) = plaintext_rollback_fixture(&scratch);
    let before = bytes(&path);

    let storage = admitted(config(&path, &backup, EstateEncryptionConfig::plaintext()));
    storage.open_existing(&schema()).expect("register the kit read-only");
    let early = storage.row_store().insert(ITEMS, row("early", "refused"));
    assert!(is_backend_error(&early), "a write before activate is BackendError: {early:?}");
    assert_eq!(bytes(&path), before, "the refused write left the file unchanged");

    storage.activate().expect("activate");
    assert_eq!(header_18_19(&path), WAL_HEADER, "activate switched the file to WAL (02 02)");
    let mode: String = persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
        .expect("raw read-only open")
        .expect("raw read-only connection")
        .query_row("PRAGMA journal_mode", [], |r| r.get(0))
        .expect("read journal_mode");
    assert_eq!(mode, "wal", "journal_mode is wal after activate");

    storage.row_store().insert(ITEMS, row("late", "accepted")).expect("a write after activate succeeds");
    assert_eq!(val(&storage, "late").as_deref(), Some("accepted"));

    storage.open(&persistence_kit::SchemaDeclaration::new("admission_fk_probe", 0, vec![])).expect("the probe kit records version 0");
    let probe = crate::admitted::sqlite(&storage, &foreign_key_probe());
    assert!(
        matches!(&probe, Err(e) if format!("{e:?}").contains("FOREIGN KEY")),
        "foreign_keys is on after activate: the orphan child insert must fail, got {probe:?}"
    );
}


