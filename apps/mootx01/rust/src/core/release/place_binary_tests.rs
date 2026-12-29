// codechi:test zit
//! Every `place_binary` test is Unix-only.
#![cfg(unix)]

use super::*;
use crate::test_support::ScratchDir;

#[cfg(unix)]
#[test]
fn place_binary_installs_and_symlinks() {
    let home = ScratchDir::new("mootx01-place");
    std::fs::create_dir_all(&home).unwrap();
    let new = home.join("new-binary");
    std::fs::write(&new, b"#!/bin/sh\necho hi\n").unwrap();
    let installed = place_binary(&new, &home).unwrap();
    assert_eq!(installed, home.join(".mootx01/bin/mootx01"));
    assert!(installed.exists());
    let link = home.join(".local/bin/mootx01");
    assert_eq!(std::fs::read_link(&link).unwrap(), installed);
    // Replace again (simulates upgrading a present binary).
    std::fs::write(&new, b"#!/bin/sh\necho v2\n").unwrap();
    place_binary(&new, &home).unwrap();
    assert_eq!(std::fs::read(&installed).unwrap(), b"#!/bin/sh\necho v2\n");
}

// Verify that place_binary creates the sibling `mootx01-botLink` symlink with a
// RELATIVE target ("mootx01", not an absolute path), matching Installer+PlaceBinary.swift placeBinary step 5.
#[cfg(unix)]
#[test]
fn place_binary_creates_botlink_symlink() {
    let home = ScratchDir::new("mootx01-botlink");
    std::fs::create_dir_all(&home).unwrap();
    let new = home.join("new-binary");
    std::fs::write(&new, b"#!/bin/sh\necho hi\n").unwrap();
    place_binary(&new, &home).unwrap();

    // Symlink must exist in the same directory as the binary.
    let botlink = home.join(".mootx01/bin/mootx01-botLink");
    assert!(
        std::fs::symlink_metadata(&botlink).is_ok(),
        "mootx01-botLink symlink must exist after place_binary"
    );
    // Target must be RELATIVE — the literal string "mootx01", not an absolute path.
    let dest = std::fs::read_link(&botlink).unwrap();
    assert_eq!(
        dest,
        std::path::Path::new("mootx01"),
        "mootx01-botLink must point to the relative target \"mootx01\""
    );
}

// Idempotency: calling place_binary a second time must succeed and leave the
// botLink symlink pointing correctly to "mootx01".
#[cfg(unix)]
#[test]
fn place_binary_botlink_idempotent() {
    let home = ScratchDir::new("mootx01-botlink-idem");
    std::fs::create_dir_all(&home).unwrap();
    let new = home.join("new-binary");
    std::fs::write(&new, b"#!/bin/sh\necho v1\n").unwrap();
    place_binary(&new, &home).unwrap();

    // Second call — simulates an upgrade over an existing install.
    std::fs::write(&new, b"#!/bin/sh\necho v2\n").unwrap();
    place_binary(&new, &home).unwrap();

    let botlink = home.join(".mootx01/bin/mootx01-botLink");
    assert!(
        std::fs::symlink_metadata(&botlink).is_ok(),
        "mootx01-botLink must still exist after second place_binary call"
    );
    let dest = std::fs::read_link(&botlink).unwrap();
    assert_eq!(
        dest,
        std::path::Path::new("mootx01"),
        "mootx01-botLink must still point to \"mootx01\" after idempotent replace"
    );
}

// G-5 dangling-symlink guard: if a dangling mootx01-botLink symlink already
// exists (pointing to a nonexistent target), place_binary must detect it via
// symlink_metadata (NOT Path::exists()) and replace it with the correct link.
// A Path::exists()-based guard would return false for the dangling link and
// skip the remove step, leaving the dangling entry in place.
#[cfg(unix)]
#[test]
fn place_binary_replaces_dangling_botlink() {
    let home = ScratchDir::new("mootx01-botlink-dangle");
    // Pre-create bin_dir with a dangling symlink pointing at a nonexistent target.
    let bin_dir = home.join(".mootx01/bin");
    std::fs::create_dir_all(&bin_dir).unwrap();
    let botlink = bin_dir.join("mootx01-botLink");
    std::os::unix::fs::symlink("no-such-target", &botlink).unwrap();
    // Confirm it is genuinely dangling: symlink_metadata succeeds, exists() does not.
    assert!(
        std::fs::symlink_metadata(&botlink).is_ok(),
        "pre-condition: dangling symlink must be visible via symlink_metadata"
    );
    assert!(
        !botlink.exists(),
        "pre-condition: dangling symlink target must not exist so Path::exists() returns false"
    );

    let new = home.join("new-binary");
    std::fs::write(&new, b"#!/bin/sh\necho hi\n").unwrap();
    // place_binary must succeed and overwrite the dangling entry.
    place_binary(&new, &home).unwrap();

    let dest = std::fs::read_link(&botlink).unwrap();
    assert_eq!(
        dest,
        std::path::Path::new("mootx01"),
        "mootx01-botLink must point to \"mootx01\" after replacing dangling symlink"
    );
}

#[test]
fn place_binary_places_mootai_beside_new_binary() {
    let home = ScratchDir::new("mootx01-place-mootai");
    let archive = home.join("archive");
    std::fs::create_dir_all(&archive).unwrap();
    let new = archive.join("mootx01");
    std::fs::write(&new, b"#!/bin/sh\necho mootx01\n").unwrap();
    std::fs::write(archive.join("mootai"), b"#!/bin/sh\necho mootai\n").unwrap();
    place_binary(&new, &home).unwrap();
    assert_eq!(
        std::fs::read(home.join(".mootx01/bin/mootai")).unwrap(),
        b"#!/bin/sh\necho mootai\n"
    );
}
