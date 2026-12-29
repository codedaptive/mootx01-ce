// codechi:test zit
// Tests of selecting a registered record by its canonical directory.
// Over 150 lines: the tests of selecting a registered record by its canonical directory; the conversion splits a test file only past 300 lines.

use std::fs;
use std::path::Path;

use super::EstateBackend;
use super::EstateCatalog;
use super::EstateCatalogError;
use super::EstateRecordKind;
use super::test_support::*;

/// S-139 item 1 (K-693): a registered encrypted estate whose database file
/// is absent, named by its directory, selects its REGISTERED record, so the
/// open takes the registered posture rather than the transient one (which
/// would create a plaintext file in the registered estate). The plain path,
/// a `..` form and a path through a linked volume all resolve by canonical
/// path. The selection adds no record and writes nothing.
#[test]
fn registered_directory_with_absent_database_selects_the_registered_record() {
    let s = configuration();
    let record = registered_encrypted_estate(&s, None);
    let catalog_before = fs::read(EstateCatalog::catalog_path()).unwrap();
    let mut values = vec![
        path_string(&record.directory),
        format!("{}/other/../research", s.dir.join("volumes/big").display()),
    ];
    #[cfg(unix)]
    {
        let link = s.dir.join("linked-volume");
        std::os::unix::fs::symlink(s.dir.join("volumes/big"), &link).unwrap();
        values.push(format!("{}/research", link.display()));
    }
    for value in &values {
        let selected = EstateCatalog::open_selecting(value).unwrap();
        assert_eq!(selected.active(), &record, "{value}");
        assert_eq!(selected.active().kind, EstateRecordKind::Registered, "{value}");
        assert_eq!(names(&selected), ["research", "default"], "{value}");
        assert_eq!(selected.active().selector_argument(), "research");
    }
    assert!(!record.database_path().exists());
    assert_eq!(fs::read(EstateCatalog::catalog_path()).unwrap(), catalog_before);
}

/// A registered estate whose file carries no plaintext SQLite header
/// (ciphertext bytes) is selected as its registered record by directory.
#[test]
fn registered_directory_without_plaintext_header_selects_the_registered_record() {
    let s = configuration();
    let ciphertext: Vec<u8> = (0..4096u32).map(|i| (i.wrapping_mul(131).wrapping_add(7)) as u8).collect();
    let record = registered_encrypted_estate(&s, Some(&ciphertext));
    let selected = EstateCatalog::open_selecting(&path_string(&record.directory)).unwrap();
    assert_eq!(selected.active(), &record);
    assert_eq!(selected.active().kind, EstateRecordKind::Registered);
    assert_eq!(selected.records().len(), 2);
    assert_eq!(fs::read(record.database_path()).unwrap(), ciphertext);
}

/// A registered estate named by its directory (through a symbolic link or
/// not) is found as its record; a genuine transient path and a bare
/// unregistered name are not. `open_selecting` asks this question before
/// any transient attach and attaches only where it answers none.
#[test]
fn registered_record_resolves_by_canonical_directory() {
    let s = configuration();
    let real = s.dir.join("volumes/big");
    fs::create_dir_all(real.join("research")).unwrap();
    let mut catalog = EstateCatalog::create().unwrap();
    catalog.register("research", &real.join("research"), EstateBackend::Sqlite).unwrap();
    // By name.
    assert_eq!(catalog.registered_record_selecting("research").unwrap().map(|r| r.name.as_str()), Some("research"));
    assert_eq!(catalog.registered_record_selecting("nowhere").unwrap(), None);
    // By directory, plain and with a `..` in the value.
    let direct = format!("{}/research", real.display());
    assert_eq!(catalog.registered_record_selecting(&direct).unwrap().map(|r| r.name.as_str()), Some("research"));
    let dotted = format!("{}/other/../research", real.display());
    assert_eq!(catalog.registered_record_selecting(&dotted).unwrap().map(|r| r.name.as_str()), Some("research"));
    // Through a symbolic link to the volume.
    #[cfg(unix)]
    {
        let link = s.dir.join("linked-volume");
        std::os::unix::fs::symlink(&real, &link).unwrap();
        let via_link = format!("{}/research", link.display());
        assert_eq!(catalog.registered_record_selecting(&via_link).unwrap().map(|r| r.name.as_str()), Some("research"));
        assert_eq!(catalog.record_at_directory(&link.join("research")).map(|r| r.name.as_str()), Some("research"));
    }
    // An unregistered directory, and a registered directory's sibling: none.
    assert_eq!(catalog.registered_record_selecting(&format!("{}/scratch", real.display())).unwrap(), None);
    assert_eq!(catalog.record_at_directory(&real.join("research2")), None);
    // A transient record in the array is never matched by directory.
    let attached = EstateCatalog::open_selecting(&format!("{}/scratch", real.display())).unwrap();
    assert_eq!(attached.active().kind, EstateRecordKind::Transient);
    assert_eq!(attached.record_at_directory(&real.join("scratch")), None);
    // A malformed value is a selector error, not "none".
    assert!(matches!(catalog.registered_record_selecting("a/.."), Err(EstateCatalogError::InvalidName(_))));
}

/// S-139 item 1: a registered estate whose DIRECTORY is absent, named
/// through a symbolic link to its existing parent, selects its registered
/// record: the longest existing prefix is resolved and the absent tail
/// appended. An unregistered sibling still attaches a transient. The
/// selection creates nothing.
#[cfg(unix)]
#[test]
fn registered_absent_directory_through_a_linked_parent_selects_the_registered_record() {
    let s = configuration();
    let real = registered_absent_estate(&s);
    let link = s.dir.join("linked-volume");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let value = format!("{}/Estates/Work", link.display());
    let selected = EstateCatalog::open_selecting(&value).unwrap();
    assert_eq!(selected.active().kind, EstateRecordKind::Registered, "{value}");
    assert_eq!(names(&selected), ["work", "default"], "{value}");
    let catalog = EstateCatalog::open().unwrap();
    assert_eq!(catalog.registered_record_selecting(&value).unwrap().map(|r| r.name.as_str()), Some("work"));
    let other = EstateCatalog::open_selecting(&format!("{}/Estates/Other", real.display())).unwrap();
    assert_eq!(other.active().kind, EstateRecordKind::Transient);
    assert!(!real.join("Estates").exists());
}

/// A case variant of a registered estate's absent directory selects the
/// registered record where the scratch volume looks names up
/// case-insensitively (macOS APFS by default), and attaches a transient
/// where it does not (Linux ext4 by default). The test asks the volume
/// itself, independently of the code under test: whether a case variant of
/// an existing directory exists. A tail that differs by more than case is
/// never the registered record.
#[test]
fn case_variant_of_an_absent_directory_follows_the_volume_case_rule() {
    let s = configuration();
    let real = registered_absent_estate(&s);
    let insensitive = s.dir.join("VOLUMES/big").exists();
    for value in [format!("{}/estates/WORK", real.display()),
                  format!("{}/VOLUMES/big/ESTATES/work", s.dir.display())] {
        let selected = EstateCatalog::open_selecting(&value).unwrap();
        if insensitive {
            assert_eq!(selected.active().kind, EstateRecordKind::Registered, "{value}");
            assert_eq!(names(&selected), ["work", "default"], "{value}");
        } else {
            assert_eq!(selected.active().kind, EstateRecordKind::Transient, "{value}");
        }
    }
    let longer = EstateCatalog::open_selecting(&format!("{}/Estates/Work2", real.display())).unwrap();
    assert_eq!(longer.active().kind, EstateRecordKind::Transient);
    assert!(!real.join("Estates").exists());
}

/// The case fold covers ASCII letters only: a variant that also differs in
/// the case of a non-ASCII letter (`café` / `CAFÉ`) is another name to the
/// comparison on every volume, and attaches a transient. And a dangling
/// symbolic link where the absent tail begins leads to a directory whose
/// case rule the prefix's directory does not tell, so the tail behind it
/// compares exactly: the registered spelling selects, a case variant does
/// not. Both hold on a case-insensitive scratch volume, where the fold
/// would otherwise match.
#[cfg(unix)]
#[test]
fn the_case_fold_is_ascii_only_and_stops_at_a_dangling_link() {
    let s = configuration();
    let real = registered_absent_estate(&s);
    let link = real.join("lnk");
    std::os::unix::fs::symlink(s.dir.join("nowhere/missing"), &link).unwrap();
    let mut catalog = EstateCatalog::open().unwrap();
    catalog.register("cafe", &real.join("Estates/caf\u{e9}"), EstateBackend::Sqlite).unwrap();
    catalog.register("linked", &link.join("Work"), EstateBackend::Sqlite).unwrap();
    let catalog = EstateCatalog::open().unwrap();
    let named = |value: String| catalog.registered_record_selecting(&value).unwrap().map(|r| r.name.clone());
    assert_eq!(named(format!("{}/Estates/caf\u{e9}", real.display())), Some("cafe".to_string()));
    let non_ascii = format!("{}/Estates/CAF\u{c9}", real.display());
    assert_eq!(named(non_ascii.clone()), None);
    assert_eq!(EstateCatalog::open_selecting(&non_ascii).unwrap().active().kind, EstateRecordKind::Transient);
    assert_eq!(named(format!("{}/lnk/Work", real.display())), Some("linked".to_string()));
    let behind_link = format!("{}/lnk/WORK", real.display());
    assert_eq!(named(behind_link.clone()), None);
    // The transient attach behind a link may itself be refused; either way
    // the registered record is not selected.
    let selected = EstateCatalog::open_selecting(&behind_link);
    assert!(!matches!(&selected, Ok(c) if c.active().kind == EstateRecordKind::Registered), "{behind_link}");
}

/// An existing prefix directory with no name to probe gives no case
/// answer, and no answer compares the absent tail exactly: a case variant
/// attaches a transient on every volume, and no parent is asked in its
/// place.
#[test]
fn an_absent_tail_compares_exactly_without_a_case_answer() {
    let s = configuration();
    let empty = s.dir.join("Empty");
    fs::create_dir_all(&empty).unwrap();
    let mut catalog = EstateCatalog::create().unwrap();
    catalog.register("work", &empty.join("Work"), EstateBackend::Sqlite).unwrap();
    let catalog = EstateCatalog::open().unwrap();
    let exact = format!("{}/Work", empty.display());
    assert_eq!(catalog.registered_record_selecting(&exact).unwrap().map(|r| r.name.as_str()), Some("work"));
    let variant = format!("{}/WORK", empty.display());
    assert_eq!(catalog.registered_record_selecting(&variant).unwrap(), None);
    assert_eq!(EstateCatalog::open_selecting(&variant).unwrap().active().kind, EstateRecordKind::Transient);
}

/// A relative directory is compared from the working directory, as the
/// absolute path it names, so it finds the record registered there.
#[test]
fn a_relative_directory_compares_from_the_working_directory() {
    let _s = configuration();
    let mut catalog = EstateCatalog::create().unwrap();
    let relative = Path::new("estate-catalog-relative-absent/Work");
    catalog.register("rel", &std::env::current_dir().unwrap().join(relative), EstateBackend::Sqlite).unwrap();
    assert_eq!(catalog.record_at_directory(relative).map(|r| r.name.as_str()), Some("rel"));
    assert!(!Path::new("estate-catalog-relative-absent").exists());
}
