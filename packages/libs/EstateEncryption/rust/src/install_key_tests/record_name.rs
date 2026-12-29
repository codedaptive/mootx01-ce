// codechi:test zut
//! FNV-1a-64 record naming

use crate::*;
use std::path::Path;
// Only the /private/tmp case (macOS) names its own temp root with the counter.
#[cfg(target_os = "macos")]
use {crate::test_support::COUNTER, std::sync::atomic::Ordering};
#[cfg(target_os = "macos")]
use std::path::PathBuf;

#[test]
fn fnv1a64_known_vectors() {
    assert_eq!(fnv1a64_hex(b""), "cbf29ce484222325");
    assert_eq!(fnv1a64_hex(b"a"), "af63dc4c8601ec8c");
    // Fixed vector: record names are the on-disk lookup key, so this value must not change.
    assert_eq!(
        install_key_backup_record_name(Path::new("/estates")).unwrap(),
        "0dbd0cd0df43b013"
    );
    // Standardized, not resolved: `.`, `..` and a trailing separator do not
    // change the name.
    assert_eq!(
        install_key_backup_record_name(Path::new("/estates/")).unwrap(),
        "0dbd0cd0df43b013"
    );
    assert_eq!(
        install_key_backup_record_name(Path::new("/x/../estates/.")).unwrap(),
        "0dbd0cd0df43b013"
    );
    assert_eq!(
        install_key_backup_record_name(Path::new("/estates/./")).unwrap(),
        "0dbd0cd0df43b013"
    );
}

/// The record name is a LEXICAL fold of the path: whether the directory exists
/// cannot change it. `/private/tmp` is the Darwin case that matters: a
/// standardizer that checks the filesystem would drop the leading `/private`
/// only for a path that exists.
#[test]
fn record_name_of_a_nonexistent_private_tmp_path_matches_the_hash_vector() {
    for given in [
        "/private/tmp/nonexistent-ee-install-key-r12/estates",
        "/private/tmp/nonexistent-ee-install-key-r12/./x/../estates/",
    ] {
        assert_eq!(
            install_key_backup_record_name(Path::new(given)).unwrap(),
            "d2bab5cb5443c042",
            "{given}"
        );
    }
    assert_eq!(
        standardized_directory(Path::new("/private/tmp/nonexistent-ee-install-key-r12/estates"))
            .unwrap(),
        "/private/tmp/nonexistent-ee-install-key-r12/estates"
    );
}

/// K-6 under `/private/tmp` on macOS: create, delete the key directory, load.
/// The record written at create must be the one load looks for, although the
/// directory existed at create and not at load.
#[cfg(target_os = "macos")]
#[test]
fn a_key_under_private_tmp_is_recreated_after_its_directory_is_removed() {
    let root = PathBuf::from(format!(
        "/private/tmp/ee-install-key-private-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    let _ = std::fs::remove_dir_all(&root);
    let keys = root.join("estates");
    std::fs::create_dir_all(&keys).unwrap();
    let backup = InstallKeyBackup::Directory(root.join("backup"));

    let key = create_install_key(&keys, &backup).unwrap();
    std::fs::remove_dir_all(&keys).unwrap();
    let loaded = load_install_key(&keys, &backup);
    let _ = std::fs::remove_dir_all(&root);

    let loaded = loaded.unwrap();
    assert_eq!(loaded.source, InstallKeySource::RecreatedFromBackup);
    assert_eq!(loaded.key, key);
}
