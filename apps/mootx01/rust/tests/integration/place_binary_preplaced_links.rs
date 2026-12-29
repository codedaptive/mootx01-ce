#![cfg(unix)]

extern crate sqlcipher;

use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;

use mootx01_cli::core::release::place_binary;

#[test]
fn place_binary_accepts_postinstall_links() {
    let home = std::env::temp_dir().join(format!("mootx01-preplaced-{}", uuid::Uuid::new_v4()));
    let target = home.join(".mootx01/bin/mootx01");
    let entry = home.join(".local/bin/mootx01");
    let botlink = home.join(".mootx01/bin/mootx01-botLink");
    fs::create_dir_all(target.parent().unwrap()).unwrap();
    fs::create_dir_all(entry.parent().unwrap()).unwrap();
    fs::write(&target, b"placed binary\n").unwrap();
    symlink(&target, &entry).unwrap();
    symlink("mootx01", &botlink).unwrap();

    assert_eq!(place_binary(&entry, &home).unwrap(), target);
    assert_eq!(fs::read(&target).unwrap(), b"placed binary\n");
    assert_eq!(fs::canonicalize(&entry).unwrap(), fs::canonicalize(&target).unwrap());
    assert_eq!(fs::read_link(&botlink).unwrap(), Path::new("mootx01"));

    fs::remove_dir_all(&home).unwrap();
}
