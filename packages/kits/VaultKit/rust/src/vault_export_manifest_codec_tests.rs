// codechi:test zit
use crate::{VaultExportManifest, VaultKitError};

fn adapter_error(input: &str, expected: &str) {
    match VaultExportManifest::decode(input.as_bytes()) {
        Err(VaultKitError::AdapterError(message)) => assert_eq!(message, expected),
        other => panic!("expected AdapterError for {input}, got {other:?}"),
    }
}

#[test]
fn merge_base_without_manifest_is_empty_version_two() {
    let base = VaultExportManifest::merge_base(None).unwrap();
    assert_eq!(base.version, Some(2));
    assert_eq!(base.exported_at, "");
    assert_eq!(base.note_count, 0);
    assert!(base.files.is_empty());
    assert_eq!(base.encoded(), br#"{"exportedAt":"","files":{},"noteCount":0,"version":2}"#);
}

#[test]
fn merge_base_keeps_version_two_and_legacy_manifests() {
    let current = br#"{"version":2,"exportedAt":"x","noteCount":1,"files":{"a.md":{"sha256":"h"}}}"#;
    assert_eq!(VaultExportManifest::merge_base(Some(current)).unwrap().note_count, 1);
    let legacy = br#"{"exportedAt":"x","noteCount":0,"files":{}}"#;
    assert_eq!(VaultExportManifest::merge_base(Some(legacy)).unwrap().version, None);
}

#[test]
fn merge_base_refuses_newer_version() {
    let newer = br#"{"version":3,"exportedAt":"x","noteCount":0,"files":{}}"#;
    match VaultExportManifest::merge_base(Some(newer)) {
        Err(VaultKitError::AdapterError(message)) => {
            assert_eq!(message, "The export manifest has version 3, newer than 2, so it is left unchanged")
        }
        other => panic!("expected AdapterError, got {other:?}"),
    }
}

#[test]
fn missing_or_mistyped_known_fields_are_typed_errors() {
    adapter_error(r#"{"version":2,"noteCount":0,"files":{}}"#, "The export manifest's exportedAt is missing or not a string");
    adapter_error(r#"{"version":2,"exportedAt":1,"noteCount":0,"files":{}}"#, "The export manifest's exportedAt is missing or not a string");
    adapter_error(r#"{"version":"2","exportedAt":"x","noteCount":0,"files":{}}"#, "The export manifest's version is not an integer");
    adapter_error(
        r#"{"version":2,"exportedAt":"x","noteCount":1,"files":{"a.md":{"sha256":"h","drawerID":5}}}"#,
        "An export manifest entry's drawerID is not a string",
    );
}

#[test]
fn absent_note_count_is_the_number_of_files() {
    let manifest = VaultExportManifest::decode(br#"{"version":2,"exportedAt":"x","files":{"a.md":{"sha256":"h"}}}"#).unwrap();
    assert_eq!(manifest.note_count, 1);
}

#[test]
fn null_drawer_id_decodes_as_none_and_is_omitted() {
    let manifest = VaultExportManifest::decode(
        br#"{"version":2,"exportedAt":"x","noteCount":1,"files":{"a.md":{"sha256":"h","drawerID":null}}}"#,
    )
    .unwrap();
    assert_eq!(manifest.files["a.md"].drawer_id, None);
    assert_eq!(manifest.encoded(), br#"{"exportedAt":"x","files":{"a.md":{"sha256":"h"}},"noteCount":1,"version":2}"#);
}

#[test]
fn surrogate_pair_and_control_escapes_round_trip_canonically() {
    let input = r#"{"version":2,"exportedAt":"\ud83d\ude00 \u00e9 \b\f\r \u001f","noteCount":0,"files":{}}"#;
    let expected = "{\"exportedAt\":\"\u{1F600} \u{e9} \\b\\f\\r \\u001f\",\"files\":{},\"noteCount\":0,\"version\":2}";
    assert_eq!(VaultExportManifest::decode(input.as_bytes()).unwrap().encoded(), expected.as_bytes());
}
