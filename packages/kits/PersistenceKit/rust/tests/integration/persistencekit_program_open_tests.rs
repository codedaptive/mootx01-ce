use crate::common::ScratchDir;
use crate::persistencekit_program_support::{run, run_raw};
use serde_json::json;

#[test]
fn persistencekit_program_open_creates_wal_store() {
    let scratch = ScratchDir::new("pk_program_open");
    let path = scratch.file("store.sqlite");
    assert_eq!(run(json!({"op":"open","path":path})), (0, json!({"result":{"path":path}})));
    assert!(std::path::Path::new(&path).is_file());
    let mode: String = persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::default()).unwrap().unwrap()
        .query_row("PRAGMA journal_mode", [], |row| row.get(0)).unwrap();
    assert_eq!(mode, "wal");
}

#[test]
fn persistencekit_program_open_refuses_ciphertext_and_key() {
    for kind in ["ciphertext", "key"] {
        let scratch = ScratchDir::new("pk_program_refusal");
        let path = scratch.file("store.sqlite");
        if kind == "ciphertext" {
            std::fs::write(&path, vec![0xa5; 4096]).unwrap();
        } else {
            std::fs::write(scratch.path().join(persistence_kit::INSTALL_KEY_FILE), b"key").unwrap();
        }
        let (code, answer) = run(json!({"op":"open","path":path}));
        assert_eq!(code, 1, "{kind}");
        assert_eq!(answer["error"]["case"], "InvalidConfiguration", "{kind}");
        if kind == "key" { assert!(!std::path::Path::new(&path).exists()); }
    }
}

#[test]
fn persistencekit_program_open_refuses_malformed_requests() {
    let scratch = ScratchDir::new("pk_program_invalid");
    let path = scratch.file("store.sqlite");
    for request in [
        "not json".to_owned(),
        json!({"op":"unknown","path":path}).to_string(),
        json!({"op":"open","path":path,"extra":1}).to_string(),
        json!({"op":"open"}).to_string(),
    ] {
        let (code, answer) = run_raw(&request);
        assert_eq!(code, 1, "{request}");
        assert_eq!(answer["error"]["case"], "InvalidQuery", "{request}");
    }
}
