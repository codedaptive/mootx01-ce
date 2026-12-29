#![cfg(unix)]

extern crate sqlcipher;

use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;
use mootx01_cli::commands::ort_library::{converge_ort_library, OrtLibraryOutcome, LIBRARY_FILE_NAME};
use mootx01_cli::test_support::ScratchDir;
use serde_json::{json, Value};

#[test]
fn converge_ort_library_cases() {
    for (name, archive_present, installed_present, user_value, expected) in [
        ("archive written", true, true, false, Some(OrtLibraryOutcome::Written)),
        ("archive kept", true, true, true, Some(OrtLibraryOutcome::Kept)),
        ("dangling in-tree link kept", true, true, false, Some(OrtLibraryOutcome::Written)),
        ("installed without archive not set", false, true, false, None),
        ("no library", false, false, false, None),
    ] {
        let root = ScratchDir::new("ort-placement");
        let archive = root.join("archive");
        let archive_lib = archive.join("lib");
        let share = root.join("share");
        let target = share.join("lib");
        let settings = root.join("settings");
        if archive_present {
            fs::create_dir_all(&archive_lib).unwrap();
            fs::write(archive_lib.join("libonnxruntime.so.1.30.0"), b"new runtime").unwrap();
            fs::write(archive_lib.join("libonnxruntime_providers_shared.so"), b"provider").unwrap();
            fs::write(archive_lib.join("THIRD_PARTY_RUNTIME_NOTICES.txt"), b"notices").unwrap();
            symlink("libonnxruntime.so.1.30.0", archive_lib.join("libonnxruntime.so.1")).unwrap();
            symlink("libonnxruntime.so.1", archive_lib.join("libonnxruntime.so")).unwrap();
            if name == "dangling in-tree link kept" {
                symlink("libonnxruntime_extra.so.9", archive_lib.join("libonnxruntime_extra.so")).unwrap();
            }
        }
        if installed_present {
            fs::create_dir_all(&target).unwrap();
            fs::write(target.join("libonnxruntime.so.1.29.0"), b"old runtime").unwrap();
            fs::write(target.join("stale"), b"stale").unwrap();
            if archive_present {
                fs::write(target.join("libonnxruntime.so"), b"old link target").unwrap();
                fs::write(target.join("libonnxruntime_providers_shared.so"), b"old provider").unwrap();
            } else {
                fs::write(target.join("libonnxruntime.so"), b"installed runtime").unwrap();
            }
        }
        if user_value {
            fs::create_dir_all(&settings).unwrap();
            fs::write(settings.join("config.json"), b"{ \"recall_compression\": { \"ort_library\": \"user\" } }\n").unwrap();
        }
        assert_eq!(LIBRARY_FILE_NAME, "libonnxruntime.so");
        let result = converge_ort_library(archive_present.then_some(archive.as_path()), &share, &settings);
        assert_eq!(result.unwrap(), expected, "{name}");
        if archive_present {
            let mut entries: Vec<_> = fs::read_dir(&target).unwrap().map(|e| e.unwrap().file_name()).collect();
            entries.sort();
            let mut expected_entries = vec!["THIRD_PARTY_RUNTIME_NOTICES.txt", "libonnxruntime.so", "libonnxruntime.so.1", "libonnxruntime.so.1.29.0", "libonnxruntime.so.1.30.0", "libonnxruntime_providers_shared.so", "stale"];
            if name == "dangling in-tree link kept" {
                expected_entries.push("libonnxruntime_extra.so");
                expected_entries.sort();
                let extra = target.join("libonnxruntime_extra.so");
                assert!(fs::symlink_metadata(&extra).unwrap().file_type().is_symlink(), "{name}");
                assert_eq!(fs::read_link(extra).unwrap(), Path::new("libonnxruntime_extra.so.9"), "{name}");
            }
            assert_eq!(entries, expected_entries, "{name}");
            assert_eq!(fs::canonicalize(target.join("libonnxruntime.so")).unwrap(), fs::canonicalize(target.join("libonnxruntime.so.1.30.0")).unwrap(), "{name}");
            for (link, destination) in [("libonnxruntime.so", "libonnxruntime.so.1"), ("libonnxruntime.so.1", "libonnxruntime.so.1.30.0")] {
                assert!(fs::symlink_metadata(target.join(link)).unwrap().file_type().is_symlink(), "{name}: {link}");
                assert_eq!(fs::read_link(target.join(link)).unwrap(), Path::new(destination), "{name}");
            }
            for (file, bytes) in [("libonnxruntime.so.1.30.0", &b"new runtime"[..]), ("libonnxruntime_providers_shared.so", &b"provider"[..]), ("THIRD_PARTY_RUNTIME_NOTICES.txt", &b"notices"[..]), ("libonnxruntime.so.1.29.0", &b"old runtime"[..]), ("stale", &b"stale"[..])] {
                assert_eq!(fs::read(target.join(file)).unwrap(), bytes, "{name}: {file}");
            }
        }
        let config = settings.join("config.json");
        if user_value {
            assert_eq!(fs::read(config).unwrap(), b"{ \"recall_compression\": { \"ort_library\": \"user\" } }\n", "{name}");
        } else if expected.is_some() {
            let value: Value = serde_json::from_slice(&fs::read(config).unwrap()).unwrap();
            assert_eq!(value, json!({"recall_compression": {"ort_library": target.join("libonnxruntime.so").to_str().unwrap()}}), "{name}");
        } else {
            assert!(!config.exists(), "{name}");
        }
    }
}

#[test]
fn converge_ort_library_refuses_escaping_links() {
    let mut failed = Vec::new();
    for name in ["absolute target", "parent escape", "installed escaping library", "dir-link chain escape", "lib is a link"] {
        let result = std::panic::catch_unwind(|| {
            let root = ScratchDir::new("ort-escaping-link");
            let archive = root.join("archive");
            let archive_lib = archive.join("lib");
            let share = root.join("share");
            let target = share.join("lib");
            let settings = root.join("settings");
            if name == "lib is a link" {
                fs::create_dir_all(archive.join("real-lib")).unwrap();
                symlink("real-lib", &archive_lib).unwrap();
            } else {
                fs::create_dir_all(&archive_lib).unwrap();
            }
            fs::write(archive_lib.join("libonnxruntime.so.1.30.0"), b"runtime").unwrap();
            if name == "dir-link chain escape" {
                fs::create_dir_all(archive_lib.join("a/b")).unwrap();
                fs::write(archive.join("y"), b"outside lib").unwrap();
                fs::write(root.join("y"), b"outside archive").unwrap();
                symlink("..", archive_lib.join("a/b/d")).unwrap();
                symlink("d/../../../y", archive_lib.join("a/b/x")).unwrap();
                symlink("libonnxruntime.so.1.30.0", archive_lib.join("libonnxruntime.so")).unwrap();
            } else if name == "lib is a link" {
                symlink("libonnxruntime.so.1.30.0", archive_lib.join("libonnxruntime.so.1")).unwrap();
                symlink("libonnxruntime.so.1", archive_lib.join("libonnxruntime.so")).unwrap();
            } else if name == "parent escape" {
                fs::create_dir_all(&share).unwrap();
                fs::write(archive.join("outside.so"), b"outside").unwrap();
                fs::write(share.join("outside.so"), b"outside").unwrap();
                symlink("../outside.so", archive_lib.join("libonnxruntime.so")).unwrap();
            } else {
                let outside = root.join("outside.so");
                fs::write(&outside, b"outside").unwrap();
                if name == "absolute target" {
                    symlink(&outside, archive_lib.join("libonnxruntime.so")).unwrap();
                } else {
                    fs::create_dir_all(&target).unwrap();
                    symlink(&outside, target.join("libonnxruntime.so")).unwrap();
                }
            }
            assert!(converge_ort_library(Some(&archive), &share, &settings).is_err(), "{name}");
            assert!(!settings.join("config.json").exists(), "{name}");
            if name != "installed escaping library" {
                assert!(!target.exists(), "{name}");
            }
        });
        if result.is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}
