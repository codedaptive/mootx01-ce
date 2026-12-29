// codechi:test zit
// Tests of remove_manifest against the inspected record: lexically equal
// directories match.

use std::fs;
use std::path::Component;
use std::path::Path;
use std::path::PathBuf;

use super::EstateBackend;
use super::EstateCatalog;
use super::EstateCatalogNames;
use super::lexical_directory_key::lexical_directory_key;
use super::remove_manifest_test_support::*;
use super::test_support::*;

/// The inspected directory carries `.` and `..` components that resolve
/// lexically to the registered directory. The field is set by hand, past the
/// constructor's normalisation, so the comparison's own normalisation is what
/// is tested. The call matches and removes only the manifest.
#[test]
fn remove_manifest_bound_lexical_directory_equivalence() {
    let s = configuration();
    let catalog = catalog_registering("work", &s.dir.join("databases/work"), EstateBackend::Sqlite);
    let held = registered(&catalog, "work");
    EstateCatalog::write_manifest(&dated_manifest("work", "2026-09-08T00:00:00Z"), &held).unwrap();
    fs::write(held.queue_path(), "queue").unwrap();
    let mut inspected = held.clone();
    inspected.directory = s.dir.join("databases/missing/../work/.");
    let receiver = EstateCatalog::load().unwrap();
    let listed_before = listing(&held.directory);
    let sentinel = write_sentinel(&s);
    let before = capture(&[held.queue_path(), EstateCatalog::catalog_path(), sentinel]);

    let outcome = receiver.remove_manifest(&inspected);

    let only_the_manifest: Vec<String> =
        listed_before.into_iter().filter(|n| n != EstateCatalogNames::MANIFEST).collect();
    assert_eq!(listing(&held.directory), only_the_manifest, "more than the manifest changed");
    assert_captured_unchanged(&before);
    assert!(outcome.is_ok(), "{outcome:?}");
}

/// The inspected directory is the registered one with one, then three, `..`
/// components placed directly after its absolute root. Lexically a `..` at the
/// root names the root, so each spelling names the registered directory and
/// the call removes only the manifest. Each case recreates the manifest; the
/// queue file, the catalog file and the sentinel stay byte-identical, and no
/// database is created. The lexical table after the loop pins the removal's
/// rules directly: a leading relative `..` stays, a rooted `..` clamps at the
/// root, and only a normal component is cancelled by a `..`.
#[test]
fn remove_manifest_bound_above_root_directory_equivalence() {
    let s = configuration();
    let catalog = catalog_registering("work", &s.dir.join("databases/work"), EstateBackend::Sqlite);
    let held = registered(&catalog, "work");
    let receiver = EstateCatalog::load().unwrap();
    let sentinel = write_sentinel(&s);

    // `directory` with `parents` `..` components inserted directly after its
    // root. A Windows prefix and root stay in front, the rest follows.
    let above_root = |directory: &Path, parents: usize| -> PathBuf {
        let mut raw = PathBuf::new();
        let mut rest = directory.components().peekable();
        while let Some(part) = rest.next_if(|c| matches!(c, Component::Prefix(_) | Component::RootDir)) {
            raw.push(part.as_os_str());
        }
        for _ in 0..parents {
            raw.push("..");
        }
        for part in rest {
            raw.push(part.as_os_str());
        }
        raw
    };

    for parents in [1, 3] {
        EstateCatalog::write_manifest(&dated_manifest("work", "2026-09-08T00:00:00Z"), &held).unwrap();
        fs::write(held.queue_path(), "queue").unwrap();
        let listed_before = listing(&held.directory);
        let before = capture(&[held.queue_path(), EstateCatalog::catalog_path(), sentinel.clone()]);
        let mut expected = held.clone();
        expected.directory = above_root(held.directory.as_path(), parents);

        let outcome = receiver.remove_manifest(&expected);

        assert!(outcome.is_ok(), "{parents} `..` above the root: {outcome:?}");
        assert!(!held.manifest_path().exists(), "{parents} `..` above the root: the manifest was kept");
        let only_the_manifest: Vec<String> =
            listed_before.into_iter().filter(|n| n != EstateCatalogNames::MANIFEST).collect();
        assert_eq!(listing(&held.directory), only_the_manifest, "more than the manifest changed");
        assert_captured_unchanged(&before);
        assert!(!held.database_path().exists(), "the call created a database");
    }

    #[cfg(unix)]
    let lexical_cases: &[(&str, &str)] = &[
        ("../../a", "../../a"),
        ("./../a", "../a"),
        ("a/../../b", "../b"),
        ("a/../../../b", "../../b"),
        ("../a/..", ".."),
        ("a/..", ""),
        ("a/./b/../c", "a/c"),
        ("/../a", "/a"),
        ("/../../tmp/work", "/tmp/work"),
        ("/a/b/../../../c", "/c"),
        ("/", "/"),
    ];
    #[cfg(windows)]
    let lexical_cases: &[(&str, &str)] = &[
        (r"C:\..\work", r"C:\work"),
        (r"C:\a\..\..\..\work", r"C:\work"),
        (r"C:..\work", r"C:..\work"),
    ];
    for (input, want) in lexical_cases {
        assert_eq!(lexical_directory_key(Path::new(input)), PathBuf::from(want), "lexical case {input}");
    }
}
