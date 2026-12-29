// codechi:test rit
use crate::{VaultExportManifest, VaultExportManifestEntry};
use serde_json::Value;
use std::collections::BTreeMap;

const TIME: i64 = 1_700_000_000;

fn fixture() -> Value {
    serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../Tests/VaultKitTests/Fixtures/resident/export_manifest_v2_golden.json"
    )))
    .unwrap()
}

fn decode(input: &str) -> VaultExportManifest {
    VaultExportManifest::decode(input.as_bytes()).unwrap()
}

#[test]
fn canonical_key_merge_shared_fixture() {
    let fixture = fixture();
    let vector = &fixture["canonicalKeyMerge"];
    let stamps: BTreeMap<_, _> = vector["stamps"].as_object().unwrap().iter().map(|(path, stamp)| {
        (path.clone(), VaultExportManifestEntry::new(
            VaultExportManifestEntry::sha256_hex(stamp["text"].as_str().unwrap()),
            stamp["drawerID"].as_str().map(str::to_owned),
        ))
    }).collect();
    let result = VaultExportManifest::decode(vector["input"].as_str().unwrap().as_bytes())
        .map(|manifest| manifest.merging(&stamps, vector["stampedAtEpochSeconds"].as_i64().unwrap()).encoded());
    assert_eq!(result.ok().as_deref(), Some(vector["expected"].as_str().unwrap().as_bytes()));
}

#[test]
fn canonical_batch_merging_collapses_equivalent_stamps() {
    let stamps = BTreeMap::from([
        ("cafe\u{301}.md".to_owned(), VaultExportManifestEntry::new("x".into(), None)),
        ("caf\u{e9}.md".to_owned(), VaultExportManifestEntry::new("y".into(), None)),
    ]);
    let cases = [
        ("empty", VaultExportManifest::empty(), "{\"exportedAt\":\"2023-11-14T22:13:20Z\",\"files\":{\"cafe\u{301}.md\":{\"sha256\":\"y\"}},\"noteCount\":1,\"version\":2}"),
        ("existing", decode("{\"version\":2,\"exportedAt\":\"old\",\"noteCount\":1,\"files\":{\"caf\u{e9}.md\":{\"sha256\":\"old\"}}}"), "{\"exportedAt\":\"2023-11-14T22:13:20Z\",\"files\":{\"caf\u{e9}.md\":{\"sha256\":\"y\"}},\"noteCount\":1,\"version\":2}"),
    ];
    for (name, base, expected) in cases {
        assert_eq!(String::from_utf8(base.merging(&stamps, TIME).encoded()).unwrap(), expected, "{name}");
    }
}

#[test]
fn golden_merge() {
    let vector = fixture();
    let stamps: BTreeMap<_, _> = vector["stamps"].as_object().unwrap().iter().map(|(path, stamp)| {
        (path.clone(), VaultExportManifestEntry::new(
            VaultExportManifestEntry::sha256_hex(stamp["text"].as_str().unwrap()),
            stamp["drawerID"].as_str().map(str::to_owned),
        ))
    }).collect();
    let empty = VaultExportManifest::empty();
    assert_eq!(empty.version, Some(2));
    assert_eq!(empty.exported_at, "");
    assert_eq!(empty.note_count, 0);
    assert!(empty.files.is_empty());
    assert_eq!(empty.merging(&stamps, vector["stampedAtEpochSeconds"].as_i64().unwrap()).encoded(), vector["expected"].as_str().unwrap().as_bytes());
    assert_eq!(VaultExportManifest::RELATIVE_PATH, ".moot/export-manifest.json");
    assert_eq!(VaultExportManifest::SCHEMA_VERSION, 2);
}

#[test]
fn stamped_entry_replaced_whole() {
    let input = r#"{"version":2,"exportedAt":"old","noteCount":1,"files":{"a.md":{"sha256":"old","drawerID":"old-row","extra":true}}}"#;
    let stamps = BTreeMap::from([("a.md".to_owned(), VaultExportManifestEntry::new("new".to_owned(), None))]);
    let expected = r#"{"exportedAt":"2023-11-14T22:13:20Z","files":{"a.md":{"sha256":"new"}},"noteCount":1,"version":2}"#;
    assert_eq!(decode(input).merging(&stamps, TIME).encoded(), expected.as_bytes());
}

#[test]
fn unstamped_entry_preserves_all_keys() {
    let input = r#"{"version":2,"exportedAt":"old","noteCount":1,"files":{"a.md":{"sha256":"old","drawerID":"old-row","extra":true}}}"#;
    let stamps = BTreeMap::from([("b.md".to_owned(), VaultExportManifestEntry::new("new".to_owned(), None))]);
    let expected = r#"{"exportedAt":"2023-11-14T22:13:20Z","files":{"a.md":{"drawerID":"old-row","extra":true,"sha256":"old"},"b.md":{"sha256":"new"}},"noteCount":2,"version":2}"#;
    assert_eq!(decode(input).merging(&stamps, TIME).encoded(), expected.as_bytes());
}

#[test]
fn top_level_unknown_survives_merge() {
    let input = r#"{"version":2,"exportedAt":"old","noteCount":0,"files":{},"future":{"nested":[true,null,3]}}"#;
    let expected = r#"{"exportedAt":"2023-11-14T22:13:20Z","files":{},"future":{"nested":[true,null,3]},"noteCount":0,"version":2}"#;
    assert_eq!(decode(input).merging(&BTreeMap::new(), TIME).encoded(), expected.as_bytes());
}

#[test]
fn legacy_entries_dropped() {
    let input = r#"{"exportedAt":"old","noteCount":1,"files":{"old.md":{"sha256":"old"}},"future":true}"#;
    let legacy = decode(input);
    assert_eq!(legacy.version, None);
    let stamps = BTreeMap::from([("new.md".to_owned(), VaultExportManifestEntry::new("new".to_owned(), None))]);
    let expected = r#"{"exportedAt":"2023-11-14T22:13:20Z","files":{"new.md":{"sha256":"new"}},"future":true,"noteCount":1,"version":2}"#;
    assert_eq!(legacy.merging(&stamps, TIME).encoded(), expected.as_bytes());
}
