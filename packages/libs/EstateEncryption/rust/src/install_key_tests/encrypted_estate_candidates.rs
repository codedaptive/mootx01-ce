// codechi:test zut
//! R-78: which entries are estate-database candidates, and which never block the first key.

use crate::*;
use super::support::*;
use crate::test_support::setup;
use std::path::Path;

#[cfg(unix)]
use std::os::unix::fs::symlink;

/// A plaintext SQLite file as far as the classifier reads it: the 16-byte
/// magic, then zero padding to a page-sized length.
fn plaintext_bytes() -> Vec<u8> {
    let mut bytes = PLAINTEXT_SQLITE_MAGIC.to_vec();
    bytes.resize(4096, 0);
    bytes
}

/// A create that the directory's contents must not block: it returns a key.
/// The panic on a refusal names the case and the error, never the key bytes.
fn assert_create_not_blocked(keys: &Path, backup: &InstallKeyBackup, case: &str) {
    match create_install_key(keys, backup) {
        Ok(key) => assert_eq!(key.len(), INSTALL_KEY_BYTE_COUNT, "{case}"),
        Err(e) => panic!("{case} must not block the create: {e}"),
    }
}

/// Entries that are neither a manifest nor an estate database never block,
/// whatever their bytes (R-78): Finder's `.DS_Store`, a README, a
/// non-SQLite `a.db`, `Thumbs.db`, a name ending `-journal`, an orphaned
/// `estate.sqlite-wal`, and a subdirectory.
#[test]
fn create_keys_a_directory_whose_stray_entries_hold_non_sqlite_bytes() {
    let (keys, folder, backup) = setup("r78-strays");
    for name in [".DS_Store", "README.md", "a.db", "Thumbs.db", "notes-journal", "estate.sqlite-wal"] {
        std::fs::write(keys.join(name), ciphertext_bytes()).unwrap();
    }
    std::fs::create_dir(keys.join("archive")).unwrap();

    assert_key_created(&keys, &folder, &backup);
    assert_eq!(std::fs::read(keys.join("a.db")).unwrap(), ciphertext_bytes(), "untouched");
}

/// A `.sqlite3` or `.db` file holding ciphertext bytes does not block the first
/// key: R-78 (b) names only `.sqlite`. `x.sqlite3`, `a.db`, and a `Thumbs.db` of
/// another program are not candidates, so the scan does not name them, and each
/// file is left as found.
#[test]
fn create_keys_a_directory_whose_sqlite3_and_db_files_hold_ciphertext() {
    for (index, name) in ["x.sqlite3", "a.db", "Thumbs.db"].iter().enumerate() {
        let (keys, _folder, backup) = setup(&format!("r78-not-sqlite-{index}"));
        std::fs::write(keys.join(name), ciphertext_bytes()).unwrap();

        assert_eq!(encrypted_estate_in(&keys).unwrap(), None, "{name} is not a candidate");
        assert_create_not_blocked(&keys, &backup, name);
        assert_eq!(std::fs::read(keys.join(name)).unwrap(), ciphertext_bytes(), "{name} untouched");
    }
}

/// The geometry-normalization sibling `<stem>.geo_normalize_tmp.sqlite3` is named
/// by a `.sqlite3` suffix, which is not a candidate. Ciphertext bytes under that
/// name do not block the first key, and the file is left as found.
#[test]
fn create_keys_a_directory_whose_geometry_sibling_holds_ciphertext() {
    let (keys, _folder, backup) = setup("r78-geo-sibling");
    std::fs::write(keys.join("estate.geo_normalize_tmp.sqlite3"), ciphertext_bytes()).unwrap();

    assert_create_not_blocked(&keys, &backup, "estate.geo_normalize_tmp.sqlite3");
    assert_eq!(
        std::fs::read(keys.join("estate.geo_normalize_tmp.sqlite3")).unwrap(),
        ciphertext_bytes(),
        "untouched"
    );
}

/// A stale `estate.sqlite.encrypting` holding ciphertext bytes, with no store
/// beside it, does not block the first key. The name ends in `.encrypting`, not
/// `.sqlite`, and it is `migrate`'s working copy, which the next run removes
/// and regenerates.
#[test]
fn create_keys_a_directory_whose_stale_encrypting_copy_holds_ciphertext() {
    let (keys, _folder, backup) = setup("r78-stale-encrypting");
    std::fs::write(keys.join("estate.sqlite.encrypting"), ciphertext_bytes()).unwrap();

    assert_create_not_blocked(&keys, &backup, "estate.sqlite.encrypting");
    assert_eq!(
        std::fs::read(keys.join("estate.sqlite.encrypting")).unwrap(),
        ciphertext_bytes(),
        "untouched"
    );
}

/// Names that do not end, by raw bytes and case-sensitively, in `.sqlite` are not
/// candidates, so their bytes are never read: an upper-case name, a longer
/// extension, SQLite sidecars, and a backup copy. Ciphertext under each still
/// lets the create proceed.
#[test]
fn create_keys_a_directory_whose_non_candidate_names_hold_ciphertext() {
    let names = [
        "ESTATE.SQLITE",
        "x.sqlitex",
        "x.sqlite-wal",
        "x.sqlite-journal",
        "x.sqlite-shm",
        "x.sqlite.bak",
    ];
    for (index, name) in names.iter().enumerate() {
        let (keys, _folder, backup) = setup(&format!("r78-non-candidate-{index}"));
        std::fs::write(keys.join(name), ciphertext_bytes()).unwrap();

        assert_create_not_blocked(&keys, &backup, name);
        let after = std::fs::read(keys.join(name)).unwrap();
        assert_eq!(after, ciphertext_bytes(), "{name} untouched");
    }
}

/// Database candidates that do not classify `Ciphertext` never block: a plaintext
/// `x.sqlite`, a zero-length `x.sqlite` alone, and a directory named `x.sqlite`.
/// The directory reads `Absent` and the empty file reads `Empty`.
#[test]
fn create_keys_a_directory_whose_database_candidates_are_plaintext_empty_or_directories() {
    let (keys, _folder, backup) = setup("r78-plaintext-candidate");
    std::fs::write(keys.join("x.sqlite"), plaintext_bytes()).unwrap();
    assert_create_not_blocked(&keys, &backup, "x.sqlite");
    assert_eq!(std::fs::read(keys.join("x.sqlite")).unwrap(), plaintext_bytes(), "untouched");

    let (keys, _folder, backup) = setup("r78-empty-candidate");
    std::fs::write(keys.join("x.sqlite"), b"").unwrap();
    assert_create_not_blocked(&keys, &backup, "x.sqlite (zero length)");

    let (keys, _folder, backup) = setup("r78-directory-candidate");
    std::fs::create_dir(keys.join("x.sqlite")).unwrap();
    assert_create_not_blocked(&keys, &backup, "x.sqlite (directory)");
}

/// A link named `x.sqlite` is a candidate, and the classifier follows it only to
/// classify it. A dangling link, a link to a directory and a link to a zero-length
/// file each classify `Ciphertext` and refuse the first key, naming the link. Each
/// link stays a link and its target is left as found. Unix only: the cases make
/// symbolic links.
#[cfg(unix)]
#[test]
fn create_refuses_over_a_dangling_directory_or_empty_link_named_sqlite() {
    let (keys, folder, backup) = setup("r78-link-dangling");
    symlink(keys.join("does-not-exist"), keys.join("x.sqlite")).unwrap();
    assert_eq!(create_refusal(&keys, &backup), encrypted_refusal(&keys, &folder, "x.sqlite"));
    assert_eq!(std::fs::read_link(keys.join("x.sqlite")).unwrap(), keys.join("does-not-exist"));
    assert_nothing_written(&keys, &folder);

    let (keys, folder, backup) = setup("r78-link-directory");
    std::fs::create_dir(keys.join("target-dir")).unwrap();
    symlink(keys.join("target-dir"), keys.join("x.sqlite")).unwrap();
    assert_eq!(create_refusal(&keys, &backup), encrypted_refusal(&keys, &folder, "x.sqlite"));
    assert_eq!(std::fs::read_link(keys.join("x.sqlite")).unwrap(), keys.join("target-dir"));
    assert!(keys.join("target-dir").is_dir(), "the target directory is left as found");
    assert_nothing_written(&keys, &folder);

    let (keys, folder, backup) = setup("r78-link-empty");
    std::fs::write(keys.join("target.bin"), b"").unwrap();
    symlink(keys.join("target.bin"), keys.join("x.sqlite")).unwrap();
    assert_eq!(create_refusal(&keys, &backup), encrypted_refusal(&keys, &folder, "x.sqlite"));
    assert_eq!(std::fs::read_link(keys.join("x.sqlite")).unwrap(), keys.join("target.bin"));
    assert_eq!(std::fs::read(keys.join("target.bin")).unwrap(), Vec::<u8>::new(), "left empty");
    assert_nothing_written(&keys, &folder);
}

/// A link named `x.sqlite` to a plaintext database does not block: the classifier
/// reads the SQLite magic through the link. The link and its target are left as
/// they were. Unix only: the case makes a symbolic link.
#[cfg(unix)]
#[test]
fn create_keys_a_directory_whose_link_named_sqlite_points_at_plaintext() {
    let (keys, _folder, backup) = setup("r78-link-plaintext");
    std::fs::write(keys.join("plain.bin"), plaintext_bytes()).unwrap();
    symlink(keys.join("plain.bin"), keys.join("x.sqlite")).unwrap();

    assert_create_not_blocked(&keys, &backup, "x.sqlite (link to plaintext)");
    assert_eq!(std::fs::read_link(keys.join("x.sqlite")).unwrap(), keys.join("plain.bin"));
    assert_eq!(std::fs::read(keys.join("plain.bin")).unwrap(), plaintext_bytes(), "untouched");
}

/// The scan reads the key directory's own entries only (top level only), so
/// ciphertext candidates inside a subdirectory do not block, as an estate in a
/// subdirectory does not.
#[test]
fn create_keys_a_directory_whose_subdirectory_holds_ciphertext_database_candidates() {
    let (keys, _folder, backup) = setup("r78-subdir-candidates");
    let shards = keys.join("shards");
    std::fs::create_dir(&shards).unwrap();
    std::fs::write(shards.join("x.sqlite"), ciphertext_bytes()).unwrap();

    assert_create_not_blocked(&keys, &backup, "shards/");
}

/// Siblings that are neither a manifest nor a database candidate never block,
/// whatever their bytes: a vector index and its temp file, a pid file, a drain
/// lease, a marker file, the encryption aside `estate.sqlite.pre-encryption`, a
/// `db.key`-named file, Finder's `.DS_Store`, and a README with or without an
/// extension. This pins the non-store names the suffix rule must leave alone.
#[test]
fn create_keys_a_directory_whose_non_store_siblings_hold_ciphertext() {
    let (keys, folder, backup) = setup("r78-non-store");
    let names = [
        "estate.vectors.vec",
        "estate.vectors.vec.tmp",
        "estate.pid",
        "encode.drain.lease",
        "no-encrypt",
        "estate.sqlite.pre-encryption",
        "estate.db.key",
        ".DS_Store",
        "README",
        "README.md",
    ];
    for name in names {
        std::fs::write(keys.join(name), ciphertext_bytes()).unwrap();
    }

    assert_key_created(&keys, &folder, &backup);
    for name in names {
        let after = std::fs::read(keys.join(name)).unwrap();
        assert_eq!(after, ciphertext_bytes(), "{name} untouched");
    }
}

/// A plaintext estate (manifest `plaintext`, database with the SQLite magic, a
/// live `-wal` of non-SQLite bytes beside it) does not block.
#[test]
fn create_keys_a_directory_holding_a_plaintext_estate() {
    let (keys, folder, backup) = setup("r78-plaintext");
    std::fs::write(keys.join("estate.json"), manifest("plaintext")).unwrap();
    std::fs::write(keys.join("estate.sqlite"), plaintext_bytes()).unwrap();
    std::fs::write(keys.join("estate.sqlite-wal"), ciphertext_bytes()).unwrap();

    assert_key_created(&keys, &folder, &backup);
    assert_eq!(std::fs::read(keys.join("estate.sqlite")).unwrap(), plaintext_bytes(), "untouched");
}

/// A zero-length estate database is empty, not encrypted, so the first key is
/// created. A directory named like a database reads `Absent` and does not block.
#[test]
fn create_keys_a_directory_holding_an_empty_estate_database() {
    let (keys, folder, backup) = setup("r78-empty-db");
    std::fs::write(keys.join("estate.sqlite"), b"").unwrap();
    std::fs::create_dir(keys.join("old.sqlite")).unwrap();

    assert_key_created(&keys, &folder, &backup);
}

/// With nothing in the directory, the first key is created as before.
#[test]
fn create_keys_an_empty_directory() {
    let (keys, folder, backup) = setup("r78-empty");
    assert_key_created(&keys, &folder, &backup);
}
