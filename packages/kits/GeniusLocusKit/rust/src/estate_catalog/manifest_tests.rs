// codechi:test zit
// Tests of the estate manifest and the symbolic-linked estate directory refusals.
// Over 150 lines: the tests of the estate manifest and the linked-directory refusals; the conversion splits a test file only past 300 lines.

use std::fs;
use std::path::Path;
use std::path::PathBuf;

use crate::estate_format::EstateFormatVersion;
use super::EstateBackend;
use super::EstateCatalog;
use super::EstateCatalogError;
use super::EstateManifest;
use super::EstateManifestEncryption;
use super::EstateRecord;
use super::EstateRecordKind;
use super::test_support::*;

#[test]
fn estate_manifest_round_trips_inside_the_estate_directory() {
    let s = configuration();
    let record = EstateRecord::with("barnone", s.dir.join("foo/bar/barnone"), EstateRecordKind::Transient, EstateBackend::Sqlite);
    let written = EstateManifest::new("barnone", 44, EstateFormatVersion::CURRENT,
                                      EstateManifestEncryption::Plaintext, "2026-09-08T00:00:00Z");
    EstateCatalog::write_manifest(&written, &record).unwrap();
    assert!(record.manifest_path().exists());
    assert!(record.manifest_path().ends_with("foo/bar/barnone/estate.json"));
    let read = EstateCatalog::read_manifest(&record).unwrap();
    assert_eq!(read, written);
    assert_eq!(read.file_version, EstateManifest::CURRENT_FILE_VERSION);
    assert_eq!(read.format_version, EstateFormatVersion::CURRENT);
    // The file carries sorted keys, with formatVersion as an object.
    let text = fs::read_to_string(record.manifest_path()).unwrap();
    let value: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(value["formatVersion"], serde_json::json!({
        "major": EstateFormatVersion::CURRENT.major,
        "minor": EstateFormatVersion::CURRENT.minor,
    }));
    let keys: Vec<&str> = value.as_object().unwrap().keys().map(String::as_str).collect();
    assert_eq!(keys, ["created", "encryption", "fileVersion", "formatVersion", "name", "schemaVersion"]);
    // Nothing else appears in the estate directory or its parent.
    let entries = |p: &Path| -> Vec<String> {
        fs::read_dir(p).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect()
    };
    assert_eq!(entries(&record.directory), ["estate.json"]);
    assert_eq!(entries(record.directory.parent().unwrap()), ["barnone"]);
    fs::write(record.manifest_path(), r#"{"fileVersion":1,"name":"barnone","schemaVersion":44,"formatVersion":{"major":1,"minor":8},"encryption":"off","created":"2026-09-08T00:00:00Z"}"#).unwrap();
    assert_eq!(EstateCatalog::read_manifest(&record).unwrap().encryption, EstateManifestEncryption::Off);
    assert_eq!(serde_json::to_string(&EstateManifestEncryption::Off).unwrap(), "\"off\"");
}

#[test]
fn estate_manifest_refuses_missing_foreign_and_renamed() {
    let s = configuration();
    let record = EstateRecord::new("a", s.dir.join("a"));
    let refused = |r: Result<EstateManifest, EstateCatalogError>| matches!(r, Err(EstateCatalogError::UnreadableEstateManifest { .. }));
    assert!(refused(EstateCatalog::read_manifest(&record)), "missing");
    let cfg = EstateManifest::new("a", 1, EstateFormatVersion::CURRENT, EstateManifestEncryption::Encrypted, "2026-09-08T00:00:00Z");
    EstateCatalog::write_manifest(&cfg, &record).unwrap();
    let renamed = EstateRecord::new("b", &record.directory);
    assert!(refused(EstateCatalog::read_manifest(&renamed)), "renamed");
    assert!(matches!(EstateCatalog::write_manifest(&cfg, &renamed),
                     Err(EstateCatalogError::UnreadableEstateManifest { .. })), "foreign write");
}

/// Only a manifest file that exists with zero bytes is empty; an absent one is not.
#[test]
fn manifest_is_empty_answers_by_file() {
    let s = configuration();
    let record = EstateRecord::new("a", s.dir.join("a"));
    fs::create_dir_all(&record.directory).unwrap();
    assert!(!EstateCatalog::manifest_is_empty(&record), "absent");
    fs::write(record.manifest_path(), "").unwrap();
    assert!(EstateCatalog::manifest_is_empty(&record), "zero-byte");
    fs::write(record.manifest_path(), "{}").unwrap();
    assert!(!EstateCatalog::manifest_is_empty(&record), "non-empty");
}

/// Twin of Swift transientAttachTreatsAZeroLengthManifestAsNone.
#[cfg(unix)]
#[test]
fn transient_attach_treats_a_zero_length_manifest_as_none() {
    let s = configuration();
    EstateCatalog::create().unwrap();
    let dir = s.dir.join("tmp/scratch");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("estate.json"), "").unwrap();
    let dir_value = path_string(&dir);
    let attached = EstateCatalog::open_selecting(&dir_value);
    assert!(matches!(&attached, Ok(catalog) if catalog.active().name == "scratch"), "{attached:?}");

    let elsewhere = s.dir.join("elsewhere.sqlite");
    fs::write(&elsewhere, "x").unwrap();
    std::os::unix::fs::symlink(&elsewhere, dir.join("estate.sqlite")).unwrap();
    let refused = EstateCatalog::open_selecting(&dir_value).map(|_| ());
    assert!(refused_because(&refused, "symbolic link"), "{refused:?}");
}

#[cfg(unix)]
#[test]
fn transient_attach_refuses_a_rogue_manifest() {
    let s = configuration();
    EstateCatalog::create().unwrap();
    let dir = s.dir.join("tmp/scratch");
    fs::create_dir_all(&dir).unwrap();
    let manifest = dir.join("estate.json");
    let dir_value = path_string(&dir);
    let refused = |r: Result<EstateCatalog, EstateCatalogError>, needle: &str| match r {
        Err(EstateCatalogError::UnreadableEstateManifest { detail, .. }) => detail.contains(needle),
        _ => false,
    };

    // A manifest for a different estate: refused.
    fs::write(&manifest, sample_manifest_json("other", "")).unwrap();
    assert!(refused(EstateCatalog::open_selecting(&dir_value), "other"));
    // The right name but an extra key that could redirect: refused.
    fs::write(&manifest, sample_manifest_json("scratch", r#","path":"/elsewhere""#)).unwrap();
    assert!(refused(EstateCatalog::open_selecting(&dir_value), "path"));
    // A correct manifest: attached.
    fs::write(&manifest, sample_manifest_json("scratch", "")).unwrap();
    assert_eq!(EstateCatalog::open_selecting(&dir_value).unwrap().active().name, "scratch");
    // A database that is a symlink to somewhere else: refused, manifest or not.
    let elsewhere = s.dir.join("elsewhere.sqlite");
    fs::write(&elsewhere, "x").unwrap();
    std::os::unix::fs::symlink(&elsewhere, dir.join("estate.sqlite")).unwrap();
    assert!(refused(EstateCatalog::open_selecting(&dir_value), "symbolic link"));
    fs::remove_file(&manifest).unwrap();
    assert!(refused(EstateCatalog::open_selecting(&dir_value), "symbolic link"));
}

/// `verify_files_stay_inside` refuses a record whose directory is a symbolic
/// link, and the error names the link. The check runs on the record's
/// directory itself, not on the directory it resolves to.
#[cfg(unix)]
#[test]
fn symlinked_estate_directory_is_refused_by_verify_files_stay_inside() {
    let s = configuration();
    let link = symlinked_estate_fixture(&s);
    let record = EstateRecord::new("work", &link);
    assert_eq!(EstateCatalog::verify_files_stay_inside(&record), Err(EstateCatalogError::UnreadableEstateManifest {
        path: record.manifest_path(),
        detail: format!("'{}' is a symbolic link, not an estate directory", link.display()),
    }));
}

/// The manifest reads through the link and names the right estate, so the
/// only thing that refuses it is the directory check that runs last.
#[cfg(unix)]
#[test]
fn symlinked_estate_directory_is_refused_by_read_manifest() {
    let s = configuration();
    let link = symlinked_estate_fixture(&s);
    let outcome = EstateCatalog::read_manifest(&EstateRecord::new("work", &link)).map(|_| ());
    assert!(refused_because(&outcome, SYMLINK_DIRECTORY_REFUSAL), "read_manifest: {outcome:?}");
}

/// A transient attach through the link is refused before anything opens.
#[cfg(unix)]
#[test]
fn symlinked_estate_directory_is_refused_by_open_selecting() {
    let s = configuration();
    let link = symlinked_estate_fixture(&s);
    let outcome = EstateCatalog::open_selecting(&path_string(&link)).map(|_| ());
    assert!(refused_because(&outcome, SYMLINK_DIRECTORY_REFUSAL), "open_selecting: {outcome:?}");
}

/// `lstat` on `link/` follows the link, so a check that keeps a trailing
/// separator would not see the link. `EstateRecord::with` strips the separator,
/// so this record is built from the public fields to keep it.
#[cfg(unix)]
#[test]
fn symlinked_estate_directory_with_trailing_separator_is_refused() {
    let s = configuration();
    let link = symlinked_estate_fixture(&s);
    let trailing = format!("{}/", link.display());
    let record = EstateRecord {
        name: "work".into(),
        directory: PathBuf::from(&trailing),
        kind: EstateRecordKind::Transient,
        backend: EstateBackend::Sqlite,
    };
    // The detail names the link without the separator: it is built from the
    // lexical path, which `components()` leaves without a trailing separator.
    let verified = EstateCatalog::verify_files_stay_inside(&record);
    assert_eq!(verified, Err(EstateCatalogError::UnreadableEstateManifest {
        path: record.manifest_path(),
        detail: format!("'{}' is a symbolic link, not an estate directory", link.display()),
    }));
    let attached = EstateCatalog::open_selecting(&trailing).map(|_| ());
    assert!(refused_because(&attached, SYMLINK_DIRECTORY_REFUSAL), "open_selecting: {attached:?}");
}

/// A symbolic link to a directory with no manifest is refused at attach. The
/// attach then takes the no-manifest branch, which runs the same directory check.
#[cfg(unix)]
#[test]
fn symlinked_directory_without_manifest_is_refused_at_attach() {
    let s = configuration();
    fs::create_dir_all(s.dir.join("empty/work")).unwrap();
    fs::create_dir_all(s.dir.join("links")).unwrap();
    let link = s.dir.join("links/work");
    std::os::unix::fs::symlink(s.dir.join("empty/work"), &link).unwrap();
    let outcome = EstateCatalog::open_selecting(&path_string(&link)).map(|_| ());
    assert!(refused_because(&outcome, SYMLINK_DIRECTORY_REFUSAL), "open_selecting: {outcome:?}");
}

/// The real directory still attaches and verifies while its link exists. A
/// directory that does not exist is not refused by the link rule.
#[cfg(unix)]
#[test]
fn real_estate_directory_beside_its_link_still_attaches() {
    let s = configuration();
    symlinked_estate_fixture(&s);
    let real = s.dir.join("real/work");
    let attached = EstateCatalog::open_selecting(&path_string(&real)).unwrap();
    assert_eq!(attached.active().name, "work");
    assert_eq!(attached.active().kind, EstateRecordKind::Transient);
    assert_eq!(EstateCatalog::verify_files_stay_inside(&EstateRecord::new("work", &real)), Ok(()));
    assert_eq!(EstateCatalog::verify_files_stay_inside(&EstateRecord::new("work", s.dir.join("missing/work"))), Ok(()));
}
