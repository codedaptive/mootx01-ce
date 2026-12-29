// codechi:test rit
use crate::error::*;
use persistence_kit::StorageError;

/// `open_refusal` maps the outer initialization refusal from `sqlite_open_v2`.
/// ESTATEENCRYPTION_SPEC § 7 requires unchanged propagation: callers need the
/// original rc and typed source, not a missing-file or ordinary open error.
/// SQLITE_NOMEM (7) and SQLITE_MISUSE (21) prove the mapping preserves the
/// recorded code rather than substituting one diagnostic for every refusal.
#[test]
fn open_refusal_preserves_the_typed_initialisation_refusal() {
    use std::error::Error;

    for rc in [7, 21] {
        let expected = StorageError::SqliteInitializeFailed { rc }.to_string();
        let got = open_refusal(StorageError::SqliteInitializeFailed { rc });
        assert!(matches!(
            &got,
            VaultKitError::SqliteInitializeRefused(StorageError::SqliteInitializeFailed {
                rc: actual
            }) if *actual == rc
        ));

        let text = got.to_string();
        assert_eq!(text, expected, "the refusal text must pass through verbatim");
        assert!(!text.starts_with("VaultKit"), "no VaultKit prefix: {text}");
        assert!(!text.starts_with("chroma.sqlite3"), "no foreign-file prefix: {text}");
        assert!(!text.starts_with("knowledge_graph.sqlite3"), "no foreign-file prefix: {text}");
        assert!(!text.starts_with("cannot open"), "no open-failure prefix: {text}");
        assert!(!text.contains("not found"), "the refusal is not a missing-file error: {text}");

        let source = got.source().expect("the original refusal is the source");
        assert!(matches!(
            source.downcast_ref::<StorageError>(),
            Some(StorageError::SqliteInitializeFailed { rc: actual }) if *actual == rc
        ));
    }
}

/// `ExportTargetExists` prints the fixed prefix then the target path as given,
/// and has no source: it is a refusal, not a wrapped failure.
#[test]
fn export_target_exists_names_the_target() {
    use std::error::Error;

    let refusal = VaultKitError::ExportTargetExists("/vault/out/export.json".to_string());

    assert_eq!(refusal.to_string(), "VaultKit export target already exists: /vault/out/export.json");
    assert!(refusal.source().is_none());
}

/// Each of the five shared vector rows (one per Swift `VaultKitError` case)
/// gives the text its Rust twin prints for that row's arguments; Swift's
/// description test reads the same rows. Rust-only variants have no row.
#[test]
fn vault_kit_error_display_matches_shared_vectors() {
    use serde_json::Value;
    use std::{collections::BTreeSet, path::PathBuf};

    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../Tests/VaultKitTests/Fixtures/vault_kit_error_text_vectors.json");
    let fixture: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    assert_eq!(fixture["schema"], 1);
    let mut seen = BTreeSet::new();
    let mut failures = Vec::new();
    for row in fixture["rows"].as_array().unwrap() {
        if !row["ports"].as_array().unwrap().iter().any(|p| p == "rust") {
            continue;
        }
        let name = row["case"].as_str().unwrap();
        let a = &row["args"];
        let s = |key: &str| a[key].as_str().unwrap().to_owned();
        let error = match name {
            "unsupportedFormatVersion" => {
                VaultKitError::UnsupportedFormatVersion(a["version"].as_i64().unwrap())
            }
            "adapterError" => VaultKitError::AdapterError(s("message")),
            "seedFileInvalid" => VaultKitError::SeedFileInvalid(s("message")),
            "exportTargetExists" => VaultKitError::ExportTargetExists(s("path")),
            "exportBrickedEstate" => VaultKitError::ExportBrickedEstate {
                drawer_count: usize::try_from(a["drawerCount"].as_u64().unwrap()).unwrap(),
                reason: s("reason"),
            },
            other => panic!("unknown row {other}"),
        };
        seen.insert(name);
        let expected = row["text"].as_str().unwrap();
        let actual = error.to_string();
        if actual != expected {
            failures.push(format!("{name} {a}: expected {expected:?}, got {actual:?}"));
        }
    }
    let expected = BTreeSet::from([
        "unsupportedFormatVersion",
        "adapterError",
        "seedFileInvalid",
        "exportTargetExists",
        "exportBrickedEstate",
    ]);
    assert_eq!(seen, expected, "Rust variant coverage");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
