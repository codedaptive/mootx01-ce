// codechi:test zut
//! R-78: how an estate manifest is read, and the manifests that refuse the create.

use crate::*;
use super::support::*;
use crate::test_support::setup;

#[cfg(unix)]
use std::{os::unix::fs::symlink, path::Path};

/// Only the top-level `"encryption"` member with the exact string value
/// `"encrypted"` records an encrypted estate. Each manifest here is read and
/// does not block; with no database beside it, the scan finds nothing.
#[test]
fn a_manifest_that_does_not_record_encrypted_does_not_block() {
    let contents: [&[u8]; 15] = [
        br#"{"encryption":"plaintext"}"#,
        br#"{"encryption":"Encrypted"}"#,
        br#"{"encryption":true}"#,
        br#"{"encryption":["encrypted"]}"#,
        br#"{"name":"encrypted"}"#,
        br#"{"inner":{"encryption":"encrypted"}}"#,
        br#"["encrypted"]"#,
        br#""encrypted""#,
        b"encryption: encrypted\n",
        b"",
        b"{\"encryption\":\"encrypted\"\xff}",
        // JSON5 forms, which neither port's `json_valid` accepts.
        br#"{encryption:"encrypted"}"#,
        br#"{"encryption":"encrypted",}"#,
        br#"{"encryption":"encrypted"/* c */}"#,
        // Duplicate members: the first one decides, in both ports.
        br#"{"encryption":"plaintext","encryption":"encrypted"}"#,
    ];
    for (index, bytes) in contents.iter().enumerate() {
        let (keys, _folder, _backup) = setup(&format!("r78-manifest-no-{index}"));
        std::fs::write(keys.join("estate.json"), bytes).unwrap();
        assert_eq!(
            encrypted_estate_in(&keys).unwrap(),
            None,
            "manifest {index} ({:?}) must not block",
            String::from_utf8_lossy(bytes)
        );
    }
}

/// Formatting does not matter: a pretty-printed manifest, a reordered one, and
/// one with only the `encryption` member all record an encrypted estate.
#[test]
fn a_manifest_recording_encrypted_blocks_whatever_its_formatting() {
    let contents = [
        manifest("encrypted"),
        "{\n  \"name\" : \"default\",\n  \"encryption\" : \"encrypted\"\n}\n".to_string(),
        r#"{"encryption":"encrypted"}"#.to_string(),
        // Duplicate members: the first one decides, in both ports.
        r#"{"encryption":"encrypted","encryption":"plaintext"}"#.to_string(),
        // SQLite reads the text up to the first NUL, in both ports.
        "{\"encryption\":\"encrypted\"}\0x".to_string(),
    ];
    for (index, text) in contents.iter().enumerate() {
        let (keys, _folder, _backup) = setup(&format!("r78-manifest-yes-{index}"));
        std::fs::write(keys.join("estate.json"), text).unwrap();
        assert_eq!(encrypted_estate_in(&keys).unwrap(), Some("estate.json".to_string()), "{text}");
    }
}

/// A manifest that cannot be read is not taken as "not encrypted": the create
/// refuses with `InstallKeyUnavailable` naming the key directory, and nothing
/// is written. Covered: a link at `estate.json` (never followed), a directory
/// there, a file over the 65536-byte limit, and (not as root) an unreadable file.
#[cfg(unix)]
#[test]
fn an_unreadable_manifest_refuses_the_create_and_writes_nothing() {
    fn refusal_detail(keys: &Path, folder: &Path, backup: &InstallKeyBackup) -> String {
        let detail = match create_refusal(keys, backup) {
            MigrationError::InstallKeyUnavailable { path, detail } => {
                assert_eq!(path, keys.display().to_string());
                detail
            }
            other => panic!("an unreadable manifest refuses as unavailable: {other:?}"),
        };
        assert_nothing_written(keys, folder);
        detail
    }

    let (keys, folder, backup) = setup("r78-manifest-link");
    let target = keys.parent().unwrap().join("elsewhere.json");
    std::fs::write(&target, manifest("encrypted")).unwrap();
    symlink(&target, keys.join("estate.json")).unwrap();
    assert_eq!(
        refusal_detail(&keys, &folder, &backup),
        "estate.json is not a regular file (links are not followed)"
    );

    let (keys, folder, backup) = setup("r78-manifest-dir");
    std::fs::create_dir(keys.join("estate.json")).unwrap();
    assert_eq!(
        refusal_detail(&keys, &folder, &backup),
        "estate.json is not a regular file (links are not followed)"
    );

    let (keys, folder, backup) = setup("r78-manifest-large");
    std::fs::write(keys.join("estate.json"), vec![b' '; 65_537]).unwrap();
    assert_eq!(
        refusal_detail(&keys, &folder, &backup),
        "estate.json is 65537 bytes, more than the 65536 an estate manifest may hold"
    );

    if running_as_root() {
        announce_skip(
            "an_unreadable_manifest_refuses_the_create_and_writes_nothing",
            "the chmod 000 manifest case is skipped: root reads a chmod 000 file, so it proves nothing as root",
        );
    } else {
        let (keys, folder, backup) = setup("r78-manifest-mode");
        let manifest_path = keys.join("estate.json");
        std::fs::write(&manifest_path, manifest("encrypted")).unwrap();
        set_mode(&manifest_path, 0o000);
        let result = create_install_key(&keys, &backup);
        set_mode(&manifest_path, 0o600);
        match result {
            Err(MigrationError::InstallKeyUnavailable { path, detail }) => {
                assert_eq!(path, keys.display().to_string());
                assert_eq!(detail, "read estate.json: Permission denied (os error 13)");
            }
            Ok(_) => panic!("an unreadable manifest must stop the create, but it returned a key"),
            Err(other) => panic!("an unreadable manifest refuses as unavailable: {other:?}"),
        }
        assert_nothing_written(&keys, &folder);
    }
}

/// A manifest of exactly 65536 bytes is within the limit and is read.
#[test]
fn a_manifest_at_the_size_limit_is_read() {
    let (keys, _folder, _backup) = setup("r78-manifest-limit");
    let mut text = r#"{"encryption":"encrypted"}"#.as_bytes().to_vec();
    text.resize(65_536, b' ');
    std::fs::write(keys.join("estate.json"), &text).unwrap();
    assert_eq!(encrypted_estate_in(&keys).unwrap(), Some("estate.json".to_string()));
}

/// One leading UTF-8 byte-order mark is not part of the JSON: a manifest that
/// starts with one is read as if it did not, so an encrypted manifest written
/// with a BOM still blocks and a plaintext one still does not.
#[test]
fn a_manifest_with_a_leading_byte_order_mark_is_read_without_it() {
    for (encryption, expected) in [("encrypted", Some("estate.json".to_string())), ("plaintext", None)] {
        let (keys, _folder, _backup) = setup(&format!("r78-manifest-bom-{encryption}"));
        let mut bytes = b"\xEF\xBB\xBF".to_vec();
        bytes.extend_from_slice(manifest(encryption).as_bytes());
        std::fs::write(keys.join("estate.json"), &bytes).unwrap();
        assert_eq!(encrypted_estate_in(&keys).unwrap(), expected, "{encryption}");
    }
}

/// SQLite 3.39 and 3.53 were measured to read three kinds of manifest
/// differently: one whose member name holds an escape sequence
/// (`{"\u0065ncryption":"encrypted"}`), one nested deeper than 1000 levels,
/// and one whose string holds the escape `\u0000`: 3.39 stops decoding that
/// string there and reads it as encrypted, while 3.53 keeps the NUL. Each
/// refuses the create as `InstallKeyUnavailable` before SQLite reads them,
/// in both ports, and nothing is written, so the result does not depend on
/// the SQLite release linked.
#[test]
fn a_manifest_the_sqlite_versions_read_differently_refuses_the_create() {
    let deep = |levels: usize| format!("{}{}", "[".repeat(levels), "]".repeat(levels));
    let cases = [
        (
            r#"{"\u0065ncryption":"encrypted"}"#.to_string(),
            "check estate.json: a member name holds an escape sequence",
        ),
        (
            r#"{"n\u0061me" : "x", "encryption":"plaintext"}"#.to_string(),
            "check estate.json: a member name holds an escape sequence",
        ),
        (deep(1001), "check estate.json: the JSON nests deeper than 1000 levels"),
        (
            format!(r#"{{"encryption":"encrypted","x":{}}}"#, deep(1100)),
            "check estate.json: the JSON nests deeper than 1000 levels",
        ),
        (
            r#"{"encryption":"encrypted\u0000"}"#.to_string(),
            r"check estate.json: a string holds the escape \u0000",
        ),
        (
            r#"{"encryption":"encrypted\u0000x"}"#.to_string(),
            r"check estate.json: a string holds the escape \u0000",
        ),
    ];
    for (index, (text, expected)) in cases.iter().enumerate() {
        let (keys, folder, backup) = setup(&format!("r78-manifest-diverge-{index}"));
        std::fs::write(keys.join("estate.json"), text).unwrap();
        match create_refusal(&keys, &backup) {
            MigrationError::InstallKeyUnavailable { path, detail } => {
                assert_eq!(path, keys.display().to_string());
                assert_eq!(detail, *expected, "case {index}");
            }
            other => panic!("case {index} refuses as unavailable: {other:?}"),
        }
        assert_nothing_written(&keys, &folder);
    }
}

/// What the shape check passes: escapes inside member values, brackets and
/// colons inside strings, and nesting of exactly 1000 levels are read as JSON.
#[test]
fn a_manifest_with_escaped_values_or_nesting_at_the_limit_is_read() {
    let nested = |levels: usize| format!("{}{}", "[".repeat(levels), "]".repeat(levels));
    let blocks = Some("estate.json".to_string());
    let cases = [
        (r#"{"encryption":"encrypted","note":"a\"b\\c:"}"#.to_string(), blocks.clone()),
        (r#"{"note":"x\":","encryption":"encrypted"}"#.to_string(), blocks.clone()),
        // The second backslash is the escaped one, so `u0000` after it is plain text.
        (r#"{"encryption":"encrypted","x":"\\u0000"}"#.to_string(), blocks.clone()),
        (format!(r#"{{"encryption":"encrypted","note":"{}"}}"#, "[".repeat(1100)), blocks.clone()),
        // The object is level 1, so 999 arrays inside it reach 1000.
        (format!(r#"{{"encryption":"encrypted","x":{}}}"#, nested(999)), blocks.clone()),
        (nested(1000), None),
    ];
    for (index, (text, expected)) in cases.iter().enumerate() {
        let (keys, _folder, _backup) = setup(&format!("r78-manifest-shape-ok-{index}"));
        std::fs::write(keys.join("estate.json"), text).unwrap();
        assert_eq!(encrypted_estate_in(&keys).unwrap(), *expected, "case {index}");
    }
}
