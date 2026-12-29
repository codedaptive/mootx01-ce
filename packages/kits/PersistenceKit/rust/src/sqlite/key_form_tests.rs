// codechi:test zit
//! Unit tests: key forms.

//! `attach_shard` writes the key into the ATTACH statement, so a key in
//! any form but 64 ASCII hex bytes is refused before SQL, never attached
//! as `KEY ''` (plaintext) in its place.
use super::*;

const VALID: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
use crate::encryption::RAW_KEY_REFUSAL as REFUSAL;

fn malformed() -> Vec<(&'static str, String)> {
    vec![
        ("fullwidth digits", "\u{FF10}".repeat(64)),
        ("63 hex characters", VALID[..63].to_string()),
        ("65 hex characters", format!("{VALID}a")),
        ("64 non-hex characters", "g".repeat(64)),
        ("quote injection", format!("00'\"; DROP TABLE t; --{}", "0".repeat(37))),
        ("hex plus a combining accent", format!("{}e\u{301}", &VALID[..63])),
    ]
}

#[test]
fn attach_shard_refuses_a_malformed_key_instead_of_attaching_plaintext() {
    let scratch = crate::test_scratch::ScratchDir::new("pk_key_form_attach");
    let shard = scratch.path().join("shard.sqlite");
    let shard_path = shard.to_string_lossy().into_owned();
    crate::sqlite_open_v2(&shard, rusqlite::OpenFlags::default())
        .expect("SQLite initialization must succeed")
        .unwrap().execute_batch("CREATE TABLE sentinel (id TEXT)").unwrap();
    let conn = crate::sqlite_open_v2(":memory:", rusqlite::OpenFlags::default())
        .expect("SQLite initialization must succeed")
        .unwrap();
    for (name, key) in malformed() {
        let text = match attach_shard(&conn, &shard_path, Some(&key)) {
            Ok(()) => panic!("{name}: the shard was attached"),
            Err(e) => e.to_string(),
        };
        assert!(text.contains(REFUSAL), "{name}: {text}");
        assert!(!text.contains(&key), "{name}: the refusal must not echo the key");
    }
    // Nothing was left attached, and no key still attaches plaintext.
    for none in [None, Some("")] {
        attach_shard(&conn, &shard_path, none).expect("no key attaches plaintext");
        conn.execute_batch("DETACH DATABASE shard").unwrap();
    }
}
