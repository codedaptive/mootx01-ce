// codechi:test zut
//! R-78: create refuses over an encrypted estate
//!
//! Ruling R-78: when db.key and its backup are both
//! missing, a new install key is created only if no estate in the key directory
//! is encrypted. Two things block: an estate manifest `estate.json` that records
//! `"encryption": "encrypted"`, and an estate database (a `*.sqlite` entry) that
//! classifies `Ciphertext`. Only the `.sqlite` suffix names an estate database:
//! a `.sqlite3` or `.db` entry does not block, whatever its bytes. Other entries
//! do not block, and a sidecar such as `-wal` is never a candidate (the
//! database's classification reads it, R-55). Inside `create_install_key` the
//! order is: key path, then backup record (both keep their existing errors),
//! then the scan, then the folder, key and record writes. Every R-78 refusal
//! writes nothing.

use crate::*;
use super::support::*;
use crate::test_support::{entry_names, setup};

/// A manifest recording `encrypted` refuses the create, with no database file
/// present: the manifest alone is evidence. The error names `estate.json`,
/// renders the R-78 text verbatim, and nothing is written.
#[test]
fn create_refuses_when_the_manifest_records_encrypted_and_writes_nothing() {
    let (keys, folder, backup) = setup("r78-manifest");
    std::fs::write(keys.join("estate.json"), manifest("encrypted")).unwrap();
    let before = entry_names(&keys);

    let err = create_refusal(&keys, &backup);
    assert_eq!(err, encrypted_refusal(&keys, &folder, "estate.json"));

    let path = install_key_path(&keys).display().to_string();
    let record = record_path(&folder, &keys).display().to_string();
    assert_eq!(
        err.to_string(),
        format!(
            "the estate key at {path} and its backup at {record} are both missing, and estate.json \
             in the same directory is an encrypted estate. MOOTx01 will not make a new key: a new \
             key cannot open estates encrypted with the old one. Nothing was written. Restore db.key \
             (32 bytes, owner-only) to {path} from your own copy, or restore the backup to {record}, \
             then start again."
        )
    );
    assert_eq!(entry_names(&keys), before, "the key directory gained no entry");
    assert_nothing_written(&keys, &folder);
}

/// The verbatim R-78 text, pinned from a constructed value (P-1, as for the
/// other `MigrationError` texts in error_text.rs).
#[test]
fn install_key_missing_for_encrypted_estate_text_renders_the_full_message() {
    let err = MigrationError::InstallKeyMissingForEncryptedEstate {
        path: "/k/db.key".to_string(),
        backup: "/b/0dbd0cd0df43b013".to_string(),
        estate: "estate.sqlite".to_string(),
    };
    assert_eq!(
        err.to_string(),
        "the estate key at /k/db.key and its backup at /b/0dbd0cd0df43b013 are both missing, and \
         estate.sqlite in the same directory is an encrypted estate. MOOTx01 will not make a new \
         key: a new key cannot open estates encrypted with the old one. Nothing was written. \
         Restore db.key (32 bytes, owner-only) to /k/db.key from your own copy, or restore the \
         backup to /b/0dbd0cd0df43b013, then start again."
    );
}

/// An estate database that classifies `Ciphertext` refuses the create even
/// when the manifest beside it records `plaintext`: the bytes decide. The
/// manifest sorts first but does not block, so the database is named.
#[test]
fn create_refuses_over_a_ciphertext_estate_database() {
    let (keys, folder, backup) = setup("r78-database");
    std::fs::write(keys.join("estate.json"), manifest("plaintext")).unwrap();
    let database = keys.join("estate.sqlite");
    std::fs::write(&database, ciphertext_bytes()).unwrap();

    assert_eq!(create_refusal(&keys, &backup), encrypted_refusal(&keys, &folder, "estate.sqlite"));
    assert_eq!(std::fs::read(&database).unwrap(), ciphertext_bytes(), "the estate is untouched");
    assert_nothing_written(&keys, &folder);
}

/// moot-mgr keeps flat `<uuid>.sqlite` estates in one directory with no
/// manifest. Such a file that classifies `Ciphertext` refuses the create.
#[test]
fn create_refuses_over_a_flat_ciphertext_estate_without_a_manifest() {
    let (keys, folder, backup) = setup("r78-flat");
    let name = "6f1c2a90-3b7e-4d1a-9c55-0e2f8b7a4d10.sqlite";
    std::fs::write(keys.join(name), ciphertext_bytes()).unwrap();

    assert_eq!(create_refusal(&keys, &backup), encrypted_refusal(&keys, &folder, name));
    assert_nothing_written(&keys, &folder);
}

/// Each ciphertext `.sqlite` store refuses the create and is named: the R-78
/// candidates are the production `.sqlite` stores, here GeniusLocusKit's queue
/// and a CorpusKit import shard. The error names the file, the file is left as
/// found, and nothing is written.
#[test]
fn create_refuses_over_a_ciphertext_queue_or_import_shard_sqlite_file() {
    for (index, name) in ["estate.queue.sqlite", "import-shard-estate-w0.sqlite"].iter().enumerate() {
        let (keys, folder, backup) = setup(&format!("r78-store-{index}"));
        std::fs::write(keys.join(name), ciphertext_bytes()).unwrap();

        assert_eq!(create_refusal(&keys, &backup), encrypted_refusal(&keys, &folder, name));
        assert_eq!(std::fs::read(keys.join(name)).unwrap(), ciphertext_bytes(), "{name} untouched");
        assert_nothing_written(&keys, &folder);
    }
}
