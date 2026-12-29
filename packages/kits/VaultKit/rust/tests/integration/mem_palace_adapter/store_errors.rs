//! A missing chroma store is an error, never an empty result. A missing knowledge-graph store reads
//! as no KG notes; a knowledge-graph store missing a table is an error naming the scan.

use crate::common::TempPath;

use vault_kit::{MemPalaceChromaAdapter, VaultAdapter};

/// Twin of Swift's knowledgeGraphPrepareFailuresNameTheScan. Real SQLite files reach
/// each private KG scan through the public adapter; diagnostics after the prefix are unpinned.
#[test]
fn knowledge_graph_prepare_failures_name_the_scan() {
    let cases = [
        ("no-kg", None, None),
        ("no-entities", Some(""), Some("prepare entities scan: ")),
        (
            "no-triples",
            Some("CREATE TABLE entities (
                id TEXT PRIMARY KEY, name TEXT, type TEXT, properties TEXT, created_at TEXT
            );"),
            Some("prepare triples scan: "),
        ),
    ];
    for (name, schema, prefix) in cases {
        let root = TempPath::dir(&format!("kg-prepare-{name}"));
        let palace = root.path().join("palace");
        std::fs::create_dir(&palace).expect("create palace directory");
        let chroma = persistence_kit::sqlite_open_v2(
            palace.join("chroma.sqlite3"),
            rusqlite::OpenFlags::default(),
        )
        .expect("SQLite initialization must succeed")
        .expect("create Chroma fixture");
        chroma
            .execute_batch(
                "CREATE TABLE collections (id TEXT PRIMARY KEY, name TEXT);
                 CREATE TABLE segments (id TEXT PRIMARY KEY, collection TEXT, scope TEXT);",
            )
            .expect("create empty Chroma tables");
        chroma.close().expect("close Chroma fixture");
        if let Some(schema) = schema {
            let kg_path = root.path().join("knowledge_graph.sqlite3");
            if schema.is_empty() {
                std::fs::write(kg_path, []).expect("write zero-byte KG fixture");
            } else {
                let kg = persistence_kit::sqlite_open_v2(
                    kg_path,
                    rusqlite::OpenFlags::default(),
                )
                .expect("SQLite initialization must succeed")
                .expect("create KG fixture");
                kg.execute_batch(schema).expect("create entities table");
                kg.close().expect("close KG fixture");
            }
        }

        let result = MemPalaceChromaAdapter::new().to_ir(root.path());
        match prefix {
            None => assert!(
                result.expect("missing KG is an empty result").is_empty(),
                "empty Chroma collections with no KG give no notes"
            ),
            Some(prefix) => match result.expect_err("missing KG table must be refused") {
                vault_kit::VaultKitError::AdapterError(message) => {
                    assert!(message.starts_with(prefix), "{name}: {message}");
                }
                other => panic!("{name} must be an AdapterError, got {other:?}"),
            },
        }
    }
}

// MARK: - Missing store

#[test]
fn missing_chroma_store_errors_not_silence() {
    // Reserved name only: the store must NOT exist for the missing-store error,
    // so this is a file reservation (not created), not a directory guard.
    let bogus = TempPath::file("no-palace", "store");
    let err = MemPalaceChromaAdapter::new()
        .to_ir(bogus.path())
        .expect_err("missing chroma store must error");
    assert!(matches!(err, vault_kit::VaultKitError::AdapterError(_)));
}
