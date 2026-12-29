// codechi:test zut
//! Keying gate for `open_raw` (request openraw-keyhex).
//!
//! `open_raw` refuses a `Some(key)` whose length is not 32 bytes before
//! `sqlite_open_v2` runs, so a wrong-length key never creates a database
//! file. Rust takes bytes, not text, and `key_hex` emits only lowercase hex,
//! so the keying PRAGMA cannot carry a quote. Every test works in its own
//! temp directory and never touches a real estate path.

use super::*;
use std::path::PathBuf;

/// A fresh, empty directory unique to `tag`. Same shape as `tests/support.rs::tmp_dir`.
fn tmp_dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("estate-open-raw-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// The exact refusal `open_raw` returns for a key whose length is not 32 bytes.
/// Built directly, so the expected value does not depend on the `sqlite_error`
/// helper that `open_raw` uses.
fn wrong_length_refusal() -> MigrationError {
    MigrationError::Sqlite {
        step: "keying".into(),
        detail: "the key is not a 32-byte raw key".into(),
    }
}

/// A key of `len` bytes counting up from 0x40. Its hex is distinctive, so a
/// substring check against it means something.
fn patterned_key(len: usize) -> Vec<u8> {
    (0..len).map(|i| 0x40u8 + i as u8).collect()
}

/// A 31-byte and a 33-byte key are each refused with the keying error. The
/// refused path is not created, and the directory gains no entry (no database,
/// journal, WAL or shared-memory sibling).
#[test]
fn wrong_length_key_is_refused_before_the_file_is_created() {
    let dir = tmp_dir("refuse-len");
    for len in [31usize, 33] {
        let path = dir.join(format!("estate-{len}.sqlite"));
        let key = patterned_key(len);
        match open_raw(&path, Some(key.as_slice())) {
            Ok(_) => panic!("a {len}-byte key must be refused, but open_raw returned a connection"),
            Err(e) => assert_eq!(e, wrong_length_refusal(), "{len}-byte key"),
        }
        assert!(!path.exists(), "a refused {len}-byte key created {}", path.display());
    }
    assert_eq!(
        std::fs::read_dir(&dir).unwrap().count(),
        0,
        "refused keys left an entry in {}",
        dir.display()
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// An empty key is refused with the same keying error, and nothing is created
/// at the path. An empty slice is not a key of any length this crate accepts.
#[test]
fn empty_key_is_refused_before_the_file_is_created() {
    let dir = tmp_dir("refuse-empty");
    let path = dir.join("estate.sqlite");
    let empty: &[u8] = &[];
    match open_raw(&path, Some(empty)) {
        Ok(_) => panic!("an empty key must be refused, but open_raw returned a connection"),
        Err(e) => assert_eq!(e, wrong_length_refusal()),
    }
    assert!(!path.exists(), "a refused empty key created {}", path.display());
    assert_eq!(
        std::fs::read_dir(&dir).unwrap().count(),
        0,
        "a refused empty key left an entry in {}",
        dir.display()
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// A 32-byte key opens a fresh path. A row written under it reads back after a
/// reopen with the same key. A reopen with a different 32-byte key cannot read
/// the row: the open may fail, or the first read on it fails.
#[test]
fn thirty_two_byte_key_round_trips_and_a_different_key_cannot_read() {
    let dir = tmp_dir("roundtrip");
    let path = dir.join("estate.sqlite");
    let key = patterned_key(32);
    // Every byte differs, so `other` is a different 32-byte key in every position.
    let other: Vec<u8> = key.iter().map(|b| b ^ 0xFF).collect();

    {
        let conn = open_raw(&path, Some(key.as_slice())).expect("a 32-byte key opens a fresh path");
        conn.execute_batch(
            "CREATE TABLE facts (id INTEGER PRIMARY KEY, body TEXT NOT NULL);
             INSERT INTO facts (id, body) VALUES (1, 'sealed-row');",
        )
        .unwrap();
    }
    assert!(path.exists(), "a 32-byte key did not create {}", path.display());

    {
        let conn = open_raw(&path, Some(key.as_slice())).expect("the same 32-byte key reopens");
        let body: String = conn
            .query_row("SELECT body FROM facts WHERE id = 1", [], |r| r.get(0))
            .expect("the same key reads the row back");
        assert_eq!(body, "sealed-row");
    }

    match open_raw(&path, Some(other.as_slice())) {
        Err(_) => {}
        Ok(conn) => {
            let read: rusqlite::Result<String> =
                conn.query_row("SELECT body FROM facts WHERE id = 1", [], |r| r.get(0));
            assert!(read.is_err(), "a different 32-byte key read the row: {read:?}");
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// `key_hex` yields exactly two lowercase hex digits per byte, for every byte
/// value. The keying PRAGMA is built from this text, so no byte can contribute
/// a quote or any other SQL character.
#[test]
fn key_hex_is_lowercase_hex_for_every_byte_value() {
    let hex = key_hex(&[0xABu8; 32]);
    assert_eq!(hex.len(), 64, "32 bytes must give 64 hex digits, got {hex}");
    assert!(
        hex.bytes().all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f')),
        "non-lowercase-hex output: {hex}"
    );
    assert_eq!(hex, "ab".repeat(32));

    for b in 0u8..=255 {
        let one = key_hex(&[b]);
        assert_eq!(one, format!("{b:02x}"), "byte {b:#04x}");
        assert!(
            one.bytes().all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f')),
            "byte {b:#04x} gave non-lowercase-hex output {one}"
        );
    }
}

/// The Display and Debug text of the refusal for a 31-byte and a 33-byte key
/// carries no hex of the key: neither the whole key's hex nor the hex of any
/// four consecutive key bytes.
#[test]
fn refusal_text_carries_no_hex_of_the_key() {
    let dir = tmp_dir("refusal-text");
    for len in [31usize, 33] {
        let path = dir.join(format!("estate-text-{len}.sqlite"));
        let key = patterned_key(len);
        let err = match open_raw(&path, Some(key.as_slice())) {
            Ok(_) => panic!("a {len}-byte key must be refused, but open_raw returned a connection"),
            Err(e) => e,
        };
        let whole = key_hex(&key);
        let texts = [err.to_string(), format!("{err:?}")];
        for text in &texts {
            assert!(!text.contains(&whole), "{len}-byte key: full key hex in {text}");
            for window in key.windows(4) {
                let fragment = key_hex(window);
                assert!(
                    !text.contains(&fragment),
                    "{len}-byte key: key fragment {fragment} in {text}"
                );
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}
