// codechi:test zit
use std::path::{Path, PathBuf};

use super::super::*;
use super::support::*;

pub(super) fn placed(home: &Path) {
    std::fs::create_dir_all(home.join(".mootx01/bin")).unwrap();
    std::fs::write(home.join(".mootx01/bin/mootx01"), b"binary").unwrap();
    std::fs::create_dir_all(home.join(".local/bin")).unwrap();
    std::fs::write(home.join(".local/bin/other-tool"), b"kept").unwrap();
    #[cfg(unix)]
    {
        std::fs::write(home.join(".local/bin/mootx01"), b"#!/bin/sh\n").unwrap();
        std::os::unix::fs::symlink(home.join("gone/moot-mgr"), home.join(".local/bin/moot-mgr")).unwrap();
    }
}

fn nothing(_: &Path) {}

fn plain_file(home: &Path) {
    std::fs::write(home.join(".mootx01"), b"not a tree").unwrap();
}

#[cfg(unix)]
fn dangling_tree_link(home: &Path) {
    std::os::unix::fs::symlink(home.join("gone-tree"), home.join(".mootx01")).unwrap();
}

#[cfg(unix)]
fn directory_wrappers(home: &Path) {
    std::fs::create_dir_all(home.join(".mootx01/bin")).unwrap();
    for wrapper in [".local/bin/mootx01", ".local/bin/moot-mgr"] {
        std::fs::create_dir_all(home.join(wrapper)).unwrap();
        std::fs::write(home.join(wrapper).join("inside"), b"kept").unwrap();
    }
}

type Row = (&'static str, fn(&Path), &'static [&'static str], &'static [&'static str], &'static [&'static str]);

#[test]
fn remove_placed_binary_removes_the_tree_and_wrappers_and_keeps_local_bin() {
    let wrappers_and_tree: &[&str] = &[".mootx01", ".local/bin/mootx01", ".local/bin/moot-mgr"];
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut rows: Vec<Row> = vec![
        ("placed tree and both wrappers, one a dangling link", placed, &[".local/bin/other-tool"], wrappers_and_tree, &[]),
        (".mootx01 is a plain file", plain_file, &[], wrappers_and_tree, &[]),
        ("nothing installed", nothing, &[], wrappers_and_tree, &[]),
    ];
    #[cfg(unix)]
    {
        let unix_rows: [Row; 2] = [
            ("dangling symlink at .mootx01", dangling_tree_link, &[".mootx01"], &[], &[]),
            (
                "directories at both wrapper paths",
                directory_wrappers,
                &[".local/bin/mootx01/inside", ".local/bin/moot-mgr/inside"],
                &[".mootx01"],
                &[".local/bin/mootx01", ".local/bin/moot-mgr"],
            ),
        ];
        rows.extend(unix_rows);
    }
    let mut failures = Vec::new();
    for (name, setup, kept, gone, left) in rows {
        let home = tmp_home("remove-placed-binary");
        setup(&home);
        let expected_left: Vec<PathBuf> = left.iter().map(|path| home.join(path)).collect();
        match remove_placed_binary(&home.join(".mootx01")) {
            Ok(actual) if actual == expected_left => {}
            Ok(actual) => failures.push(format!("{name}: left {actual:?}")),
            Err(e) => failures.push(format!("{name}: {e}")),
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
