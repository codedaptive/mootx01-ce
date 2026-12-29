// codechi:test zit
// Tests of the case decision, the directory case probe and the file identity.
// Over 150 lines: the tests of the case decision, the case probe and the file identity; the conversion splits a test file only past 300 lines.

use std::fs;
use std::io;

use super::EstateBackend;
use super::EstateCatalog;
use super::EstateRecordKind;
use super::file_identity::FileIdentity;
#[cfg(windows)]
use super::file_identity::windows_file_identity;
use super::names_are_case_insensitive::case_insensitivity;
use super::names_are_case_insensitive::names_are_case_insensitive;
use super::names_are_case_insensitive::windows_case_probe_listing;
use super::test_support::*;

/// The case decision itself, independent of the volume the tests run on:
/// a swapped spelling that looks up the same file and is not listed is a
/// case-insensitive directory; two listed entries differing only in case
/// are a case-sensitive one even when they are hard links to one file; a
/// swapped spelling that looks up nothing, or a listing with no ASCII
/// letter, answers no.
#[test]
fn case_decision_reads_the_listing_and_the_identities() {
    let names = |list: &[&str]| list.iter().map(|n| n.to_string()).collect::<Vec<_>>();
    // Case-insensitive: only `Marker` is listed, `mARKER` finds the same file.
    assert!(case_insensitivity(&names(&["Marker"]), identity_of(&[("Marker", 7), ("mARKER", 7)])));
    // Hard links `sentinel` and `SENTINEL`, both listed: case-sensitive.
    assert!(!case_insensitivity(&names(&["sentinel", "SENTINEL"]), identity_of(&[("sentinel", 9), ("SENTINEL", 9)])));
    assert!(!case_insensitivity(&names(&["SENTINEL", "sentinel"]), identity_of(&[("sentinel", 9), ("SENTINEL", 9)])));
    // Case-sensitive: the swapped spelling looks up nothing.
    assert!(!case_insensitivity(&names(&["Marker"]), identity_of(&[("Marker", 7)])));
    // A different file under the swapped spelling, not listed: no.
    assert!(!case_insensitivity(&names(&["Marker"]), identity_of(&[("Marker", 7), ("mARKER", 8)])));
    // No ASCII letter to swap, or nothing listed: no answer, so no.
    assert!(!case_insensitivity(&names(&["123", "_"]), identity_of(&[("123", 3)])));
    assert!(!case_insensitivity(&[], identity_of(&[])));
}

/// A probe needs both complete identities, including the volume and every
/// identifier bit. Missing or mismatched evidence cannot license a fold.
#[test]
fn case_decision_requires_complete_identity_evidence() {
    let original = FileIdentity { device: 3, inode: u64::MAX.into() };
    let decide = |original: Option<FileIdentity>, variant: Option<FileIdentity>| {
        case_insensitivity(&["Marker".to_string()], |name| match name {
            "Marker" => original,
            "mARKER" => variant,
            _ => None,
        })
    };
    assert!(decide(Some(original), Some(original)));
    assert!(!decide(None, Some(original)));
    assert!(!decide(Some(original), None));
    assert!(!decide(None, None));
    assert!(!decide(Some(original), Some(FileIdentity { device: u64::MAX, ..original })));
    assert!(!decide(Some(original), Some(FileIdentity { inode: 7, ..original })));
}

/// Only ASCII letters are swapped; Unicode-only names give no probe, and
/// a mixed name keeps its non-ASCII spelling intact.
#[test]
fn case_decision_keeps_unicode_probe_names_exact() {
    assert!(!case_insensitivity(&["ÉİßΣ".to_string()], |_| panic!("no ASCII name to probe")));
    let identity = FileIdentity { device: 1, inode: 9 };
    assert!(case_insensitivity(&["ÉA".to_string()], |name| {
        assert!(matches!(name, "ÉA" | "Éa"), "unexpected Unicode fold: {name}");
        Some(identity)
    }));
}

/// Normal and frozen selection use the same directory-local evidence and
/// preserve the registered record without creating the absent estate.
#[test]
fn normal_and_frozen_case_selection_keep_the_registered_record() {
    let s = configuration();
    let real = registered_absent_estate(&s);
    let catalog = EstateCatalog::open().unwrap();
    let registered = catalog.record_named("work").unwrap().clone();
    let before = fs::read(EstateCatalog::catalog_path()).unwrap();
    let insensitive = real.join("mARKER").exists();
    let value = format!("{}/estates/WORK", real.display());
    let found = catalog.registered_record_selecting(&value).unwrap();
    assert_eq!(found, insensitive.then_some(&registered));
    for selected in [EstateCatalog::open_selecting(&value), EstateCatalog::open_frozen_selecting(&value)] {
        let selected = selected.unwrap();
        if insensitive {
            assert_eq!(selected.active(), &registered);
            assert_eq!(names(&selected), ["work", "default"]);
        } else {
            assert_eq!(selected.active().kind, EstateRecordKind::Transient);
        }
    }
    assert_eq!(fs::read(EstateCatalog::catalog_path()).unwrap(), before);
    assert!(!real.join("Estates").exists());
    assert!(!names_are_case_insensitive(&real.join("not-created")));
}

/// S-227 keeps canonically equivalent but byte-distinct absent names
/// distinct on Rust's target filesystems, for normal and frozen selection.
#[test]
fn absent_unicode_selector_names_follow_the_target_filesystem_identity() {
    let s = configuration();
    let real = registered_absent_estate(&s);
    let mut catalog = EstateCatalog::open().unwrap();
    catalog.register("cafe", &real.join("Estates/caf\u{e9}"), EstateBackend::Sqlite).unwrap();
    let registered = catalog.record_named("cafe").unwrap().clone();
    let before = fs::read(EstateCatalog::catalog_path()).unwrap();
    let exact = format!("{}/Estates/caf\u{e9}", real.display());
    let decomposed = format!("{}/Estates/cafe\u{301}", real.display());
    assert_eq!(catalog.registered_record_selecting(&exact).unwrap(), Some(&registered));
    assert_eq!(catalog.registered_record_selecting(&decomposed).unwrap(), None);
    for selected in [EstateCatalog::open_selecting(&exact), EstateCatalog::open_frozen_selecting(&exact)] {
        assert_eq!(selected.unwrap().active(), &registered);
    }
    for selected in [EstateCatalog::open_selecting(&decomposed), EstateCatalog::open_frozen_selecting(&decomposed)] {
        assert_eq!(selected.unwrap().active().kind, EstateRecordKind::Transient);
    }
    assert_eq!(fs::read(EstateCatalog::catalog_path()).unwrap(), before);
    assert!(!real.join("Estates").exists());
}

/// The Windows boundary preserves all 128 file-ID bits and all volume
/// bits; sharing only a low word does not make two files identical.
#[test]
fn windows_file_identity_preserves_the_full_identifier() {
    let zero = [0; 16];
    let original = FileIdentity::from_windows(7, zero);
    for bit in 0..128 {
        let mut different = zero;
        different[bit / 8] = 1 << (bit % 8);
        assert_ne!(original, FileIdentity::from_windows(7, different), "file-ID bit {bit}");
    }
    assert_ne!(original, FileIdentity::from_windows(7 | (1 << 63), zero));
}

/// A failed entry invalidates the whole listing. Unrepresentable names
/// are omitted, not lossily changed into a different name to probe.
#[test]
fn windows_case_probe_listing_requires_complete_exact_evidence() {
    use std::ffi::OsString;
    let failed = windows_case_probe_listing([
        Ok(OsString::from("Marker")),
        Err(io::Error::from(io::ErrorKind::PermissionDenied)),
    ]);
    assert_eq!(failed.unwrap_err().kind(), io::ErrorKind::PermissionDenied);
    let exact = windows_case_probe_listing([Ok(OsString::from("ÉA")), Ok(OsString::from("123"))]).unwrap();
    assert_eq!(exact, ["ÉA", "123"]);
    #[cfg(unix)]
    let unrepresentable = {
        use std::os::unix::ffi::OsStringExt;
        OsString::from_vec(vec![b'M', 0xff])
    };
    #[cfg(windows)]
    let unrepresentable = {
        use std::os::windows::ffi::OsStringExt;
        OsString::from_wide(&[0xd800])
    };
    #[cfg(any(unix, windows))]
    assert_eq!(windows_case_probe_listing([Ok(unrepresentable), Ok(OsString::from("Marker"))]).unwrap(), ["Marker"]);
}

/// This native gate requires independently observed insensitive lookup;
/// a setup failure is not the false-probe regression's assertion-red.
#[cfg(windows)]
#[test]
fn windows_case_probe_recognizes_a_proven_insensitive_directory() {
    let s = configuration();
    let real = registered_absent_estate(&s);
    assert!(real.join("mARKER").exists(), "native fixture must be case-insensitive");
    assert!(names_are_case_insensitive(&real), "Windows probe missed a proven case-insensitive directory");
    let value = format!("{}/estates/WORK", real.display());
    assert_eq!(EstateCatalog::open_selecting(&value).unwrap().active().kind, EstateRecordKind::Registered);
    assert_eq!(EstateCatalog::open_frozen_selecting(&value).unwrap().active().kind, EstateRecordKind::Registered);
    assert!(!real.join("Estates").exists());
}

/// File and directory links, including a dangling link, have identities
/// of their own. A Windows runner needs link-creation capability here.
#[cfg(windows)]
#[test]
fn windows_file_identity_does_not_follow_a_final_reparse_point() {
    let s = configuration();
    let target = s.dir.join("target");
    fs::write(&target, b"target").unwrap();
    let directory = s.dir.join("directory");
    fs::create_dir(&directory).unwrap();
    let file_link = s.dir.join("file-link");
    let directory_link = s.dir.join("directory-link");
    let dangling = s.dir.join("dangling-link");
    std::os::windows::fs::symlink_file(&target, &file_link).expect("native file-link fixture unavailable");
    std::os::windows::fs::symlink_dir(&directory, &directory_link).expect("native directory-link fixture unavailable");
    std::os::windows::fs::symlink_dir(s.dir.join("absent"), &dangling).expect("native dangling-link fixture unavailable");
    let (target_id, _target_handle) = windows_file_identity(&target).unwrap();
    let (link_id, _link_handle) = windows_file_identity(&file_link).unwrap();
    assert_ne!(target_id, link_id);
    let (directory_id, _directory_handle) = windows_file_identity(&directory).unwrap();
    let (directory_link_id, _directory_link_handle) = windows_file_identity(&directory_link).unwrap();
    assert_ne!(directory_id, directory_link_id);
    assert!(windows_file_identity(&dangling).is_some());
}

/// Windows can give a child a different rule from its insensitive parent.
/// The fixture changes only its own empty scratch directory, never global
/// policy or privileges; unsupported setup fails rather than silently skipping.
#[cfg(windows)]
#[test]
fn windows_case_probe_respects_a_sensitive_child_and_its_hard_links() {
    use std::os::windows::{fs::OpenOptionsExt, io::AsRawHandle};
    #[link(name = "kernel32")]
    extern "system" {
        fn SetFileInformationByHandle(file: *mut std::ffi::c_void, class: i32, info: *const std::ffi::c_void, size: u32) -> i32;
    }
    let s = configuration();
    let parent = registered_absent_estate(&s);
    assert!(parent.join("mARKER").exists(), "native parent fixture must be case-insensitive");
    let child = parent.join("sensitive");
    fs::create_dir(&child).unwrap();
    // FILE_WRITE_ATTRIBUTES; BACKUP_SEMANTICS opens the directory and
    // OPEN_REPARSE_POINT prevents following a final reparse point.
    let handle = fs::OpenOptions::new().access_mode(0x0100).custom_flags(0x0220_0000).open(&child).unwrap();
    // FileCaseSensitiveInfo (23), FILE_CS_FLAG_CASE_SENSITIVE_DIR (1).
    let flags = 1u32;
    // SAFETY: this borrowed directory handle stays live; the DWORD buffer
    // has the FILE_CASE_SENSITIVE_INFO layout and is valid for the call.
    let changed = unsafe { SetFileInformationByHandle(handle.as_raw_handle(), 23, std::ptr::addr_of!(flags).cast(), 4) };
    assert_ne!(changed, 0, "native case-sensitive fixture unavailable: {}", io::Error::last_os_error());
    fs::write(child.join("Marker"), b"marker").unwrap();
    assert!(!child.join("mARKER").exists(), "fixture did not establish sensitive lookup");
    assert!(names_are_case_insensitive(&parent));
    assert!(!names_are_case_insensitive(&child));
    fs::hard_link(child.join("Marker"), child.join("mARKER")).unwrap();
    assert!(!names_are_case_insensitive(&child), "two listed hard-link spellings are not insensitive evidence");
}

/// Two hard links whose names differ only in case, in the registered
/// estate's existing parent, on a case-sensitive volume: a case variant of
/// the absent tail is a different directory and attaches a transient. Only
/// a case-sensitive volume can hold the two names, so on a case-insensitive
/// scratch volume (macOS APFS) the test returns early, saying why; the
/// listing rule itself is pinned on every volume by
/// `case_decision_reads_the_listing_and_the_identities`.
#[test]
fn hard_links_differing_in_case_do_not_make_a_case_insensitive_directory() {
    let s = configuration();
    let parent = s.dir.join("hard");
    fs::create_dir_all(&parent).unwrap();
    fs::write(parent.join("sentinel"), b"").unwrap();
    if parent.join("SENTINEL").exists() {
        eprintln!("skipped: the scratch volume is case-insensitive, so it cannot hold `sentinel` and `SENTINEL`");
        return;
    }
    fs::hard_link(parent.join("sentinel"), parent.join("SENTINEL")).unwrap();
    let mut catalog = EstateCatalog::create().unwrap();
    catalog.register("work", &parent.join("Estates/Work"), EstateBackend::Sqlite).unwrap();
    let variant = format!("{}/estates/work", parent.display());
    assert_eq!(EstateCatalog::open().unwrap().registered_record_selecting(&variant).unwrap(), None);
    assert_eq!(EstateCatalog::open_selecting(&variant).unwrap().active().kind, EstateRecordKind::Transient);
}
