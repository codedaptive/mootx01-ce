// codechi:test rit
use std::collections::{BTreeMap, HashSet};

use crate::manifest_drift::ManifestDrift;
use vault_kit::{VaultExportManifest, VaultExportManifestEntry};

fn fixture(version: Option<i64>) -> (VaultExportManifest, BTreeMap<String, String>) {
    let mut manifest = VaultExportManifest::empty();
    manifest.version = version;
    for (path, hash) in [
        ("z-deleted.md", "old-z"),
        ("z-modified.md", "old-z"),
        ("a-deleted.md", "old-a"),
        ("unchanged.md", "same"),
        ("m-deleted.md", "old-m"),
        ("a-modified.md", "old-a"),
    ] {
        manifest.files.insert(path.into(), VaultExportManifestEntry::new(hash.into(), None));
    }
    let mut current = BTreeMap::new();
    for (path, hash) in [
        ("z-added.md", "new-z"),
        ("z-modified.md", "new-z"),
        ("unchanged.md", "same"),
        ("a-added.md", "new-a"),
        ("a-modified.md", "new-a"),
    ] {
        current.insert(path.into(), hash.into());
    }
    (manifest, current)
}

#[test]
fn added_paths_are_absent_from_manifest_and_sorted() {
    let (manifest, current) = fixture(Some(2));
    assert_eq!(ManifestDrift::new(&manifest, &current).added, vec!["a-added.md", "z-added.md"]);
}

#[test]
fn modified_paths_have_different_hashes_and_are_sorted() {
    let (manifest, current) = fixture(Some(2));
    assert_eq!(ManifestDrift::new(&manifest, &current).modified, vec!["a-modified.md", "z-modified.md"]);
}

#[test]
fn deleted_paths_are_absent_from_current_and_sorted() {
    let (manifest, current) = fixture(Some(2));
    assert_eq!(ManifestDrift::new(&manifest, &current).deleted, vec!["a-deleted.md", "m-deleted.md", "z-deleted.md"]);
}

#[test]
fn version_two_candidates_are_added_and_modified_only() {
    let (manifest, current) = fixture(Some(2));
    assert_eq!(ManifestDrift::new(&manifest, &current).candidate_paths, HashSet::from([
        "a-added.md".to_owned(), "z-added.md".to_owned(),
        "a-modified.md".to_owned(), "z-modified.md".to_owned(),
    ]));
}

#[test]
fn legacy_candidates_include_every_current_path() {
    let (manifest, current) = fixture(None);
    assert_eq!(ManifestDrift::new(&manifest, &current).candidate_paths, HashSet::from([
        "a-added.md".to_owned(), "z-added.md".to_owned(),
        "a-modified.md".to_owned(), "z-modified.md".to_owned(),
        "unchanged.md".to_owned(),
    ]));
}

#[test]
fn matching_hash_is_not_added_modified_or_deleted() {
    let (manifest, current) = fixture(Some(2));
    let drift = ManifestDrift::new(&manifest, &current);
    assert!(!drift.added.iter().chain(&drift.modified).chain(&drift.deleted).any(|path| path == "unchanged.md"));
}
