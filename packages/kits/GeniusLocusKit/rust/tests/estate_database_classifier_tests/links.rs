// codechi:test rit
use std::os::unix::fs::{symlink, PermissionsExt};

use genius_locus_kit::estate_database_classifier::sqlite_file;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;

use crate::scratch::ScratchDir;

use super::support::{assert_storage_refusal, DB, NOW};

#[test]
fn a_link_to_a_directory_is_refused_with_no_token() {
    let scratch = ScratchDir::new("classify-sqlite-link-dir");
    let target = scratch.path().join("elsewhere");
    std::fs::create_dir(&target).expect("target directory");
    let path = scratch.path().join(DB);
    symlink(&target, &path).expect("link");
    assert_storage_refusal(sqlite_file(&path), "is a symbolic link");
    assert_eq!(std::fs::read_dir(&target).expect("list").count(), 0, "nothing was written");
}

#[test]
fn a_dangling_link_is_refused_and_its_target_is_not_created() {
    let scratch = ScratchDir::new("classify-sqlite-link-dangling");
    let target = scratch.path().join("missing.sqlite");
    let path = scratch.path().join(DB);
    symlink(&target, &path).expect("link");
    assert_storage_refusal(sqlite_file(&path), "is a symbolic link");
    assert!(!target.exists(), "the link's target was not created");
}

/// A link to a regular file, an estate or a zero-length one, is refused
/// too: PersistenceKit opens no database through a link, so it is neither
/// new nor opened, and no estate is created through a link (R-46).
#[test]
fn a_link_to_a_regular_file_is_refused_never_new() {
    let scratch = ScratchDir::new("classify-sqlite-link-file");
    let estate = scratch.path().join("estate-target.sqlite");
    drop(SqliteDrawerStore::from_path(&estate.display().to_string(), NOW, None, 5.0).expect("open the estate"));
    let to_estate = scratch.path().join("to-estate.sqlite");
    symlink(&estate, &to_estate).expect("link");
    assert_storage_refusal(sqlite_file(&to_estate), "is a symbolic link");
    let empty = scratch.path().join("empty-target.sqlite");
    std::fs::write(&empty, b"").expect("zero-length target");
    let to_empty = scratch.path().join("to-empty.sqlite");
    symlink(&empty, &to_empty).expect("link");
    assert_storage_refusal(sqlite_file(&to_empty), "is a symbolic link");
    assert_eq!(std::fs::metadata(&empty).expect("stat").len(), 0, "the target is still empty");
}

#[test]
fn an_unsearchable_parent_is_refused_never_new() {
    let scratch = ScratchDir::new("classify-sqlite-unsearchable");
    let parent = scratch.path().join("locked");
    std::fs::create_dir(&parent).expect("parent");
    std::fs::set_permissions(&parent, std::fs::Permissions::from_mode(0o000)).expect("chmod 000");
    let outcome = sqlite_file(&parent.join(DB));
    std::fs::set_permissions(&parent, std::fs::Permissions::from_mode(0o700)).expect("restore");
    assert_storage_refusal(outcome, "cannot inspect");
}
