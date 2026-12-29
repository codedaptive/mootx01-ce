// codechi:test zit
use std::path::{Path, PathBuf};

use super::super::*;
use super::remove_placed_binary::placed;
use super::support::*;

#[cfg(unix)]
fn directory_at_mootx01_wrapper(home: &Path) {
    placed(home);
    std::fs::remove_file(home.join(".local/bin/mootx01")).unwrap();
    std::fs::create_dir_all(home.join(".local/bin/mootx01")).unwrap();
    std::fs::write(home.join(".local/bin/mootx01/inside"), b"kept").unwrap();
}

type Row = (&'static str, fn(&Path), bool, &'static str, &'static [&'static str], &'static [&'static str], &'static [&'static str]);

#[test]
fn remove_install_tree_removes_the_given_tree_and_nothing_without_one() {
    #[cfg(unix)]
    let no_tree_kept: &[&str] = &[".mootx01/bin/mootx01", ".local/bin/other-tool", ".local/bin/moot-mgr", ".local/bin/mootx01"];
    #[cfg(not(unix))]
    let no_tree_kept: &[&str] = &[".mootx01/bin/mootx01", ".local/bin/other-tool"];
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut rows: Vec<Row> = vec![
        (
            "no tree",
            placed,
            false,
            "  ⓘ Found no absolute home directory; no install tree was removed.",
            no_tree_kept,
            &[],
            &[],
        ),
        (
            "placed tree",
            placed,
            true,
            "  ✓ Removed placed binaries and PATH entries.",
            &[".local/bin/other-tool"],
            &[".mootx01", ".local/bin/mootx01", ".local/bin/moot-mgr"],
            &[],
        ),
    ];
    #[cfg(unix)]
    rows.push((
        "directory at .local/bin/mootx01",
        directory_at_mootx01_wrapper,
        true,
        "  ✓ Removed placed binaries and PATH entries.",
        &[".local/bin/other-tool", ".local/bin/mootx01/inside"],
        &[".mootx01", ".local/bin/moot-mgr"],
        &[".local/bin/mootx01"],
    ));
    let mut failures = Vec::new();
    for (name, setup, tree_given, line, kept, gone, warned) in rows {
        let home = tmp_home("remove-install-tree");
        setup(&home);
        let tree: Option<PathBuf> = tree_given.then(|| home.join(".mootx01"));
        let mut err = Vec::new();
        let actual = remove_install_tree(tree.as_deref(), &mut err);
        if actual != line {
            failures.push(format!("{name}: got {actual:?}"));
        }
        let expected: String = warned.iter().map(|path| format!("warning: left {}: a directory, not a launcher mootx01 placed\n", home.join(path).display())).collect();
        if err != expected.as_bytes() {
            failures.push(format!("{name}: warnings {:?}, expected {expected:?}", String::from_utf8_lossy(&err)));
        }
        for path in kept {
            if std::fs::symlink_metadata(home.join(path)).is_err() {
                failures.push(format!("{name}: {path} was removed"));
            }
        }
        for path in gone {
            if std::fs::symlink_metadata(home.join(path)).is_ok() {
                failures.push(format!("{name}: {path} is still there"));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
