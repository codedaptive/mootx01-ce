#[cfg(unix)]
use std::os::unix::fs::{symlink, PermissionsExt};
#[cfg(unix)]
use crate::common::TempPath;
#[cfg(unix)]
use vault_kit::{Block, ExchangeAdapter, NoteIR, VaultAdapter};

#[cfg(unix)]
fn note() -> NoteIR {
    NoteIR::new(
        "n1",
        vec![Block::markdown("hello")],
        std::collections::HashMap::new(),
        Vec::new(),
        Vec::new(),
        "",
        None,
        None,
    )
}

#[cfg(unix)]
#[test]
fn old_fixed_stage_name_link_is_not_followed() {
    let base = TempPath::dir("exchange-old-stage-link");
    let dir = base.path().join("export-dir");
    std::fs::create_dir(&dir).unwrap();
    let outside = base.path().join("outside");
    std::fs::write(&outside, b"original").unwrap();
    let stage = dir.join("export.json.tmp");
    symlink(&outside, &stage).unwrap();
    let target = dir.join("export.json");

    ExchangeAdapter::new().from_ir(&[note()], &target).unwrap();

    assert_eq!(std::fs::read(&outside).unwrap(), b"original");
    assert!(std::fs::symlink_metadata(&target).unwrap().file_type().is_file());
    // Canonical form: keys sorted, compact, default-valued entry keys
    // omitted, `name` from the destination's file stem.
    assert_eq!(
        std::fs::read(&target).unwrap(),
        br#"{"entries":[{"content":"hello","id":"n1"}],"name":"export"}"#,
    );
    assert!(std::fs::symlink_metadata(&stage).unwrap().file_type().is_symlink());
    assert_eq!(std::fs::read_link(&stage).unwrap(), outside);
}

#[cfg(unix)]
#[test]
fn exported_file_is_owner_only() {
    let dir = TempPath::dir("exchange-export-mode");
    let target = dir.path().join("export.json");

    ExchangeAdapter::new().from_ir(&[note()], &target).unwrap();

    assert_eq!(std::fs::symlink_metadata(&target).unwrap().permissions().mode() & 0o777, 0o600);
    let names: Vec<_> = std::fs::read_dir(dir.path()).unwrap()
        .map(|entry| entry.unwrap().file_name()).collect();
    assert_eq!(names, ["export.json"]);
}

#[cfg(unix)]
#[test]
fn link_at_stage_path_is_refused() {
    let base = TempPath::dir("exchange-stage-link");
    let dir = base.path().join("export-dir");
    std::fs::create_dir(&dir).unwrap();
    let outside = base.path().join("outside");
    std::fs::write(&outside, b"original").unwrap();
    let stage = dir.join("export.json.S.tmp");
    symlink(&outside, &stage).unwrap();
    let target = dir.join("export.json");

    assert!(vault_kit::test_seams::stage_and_rename(&target, b"{}", &stage).is_err());

    assert_eq!(std::fs::read(&outside).unwrap(), b"original");
    assert!(std::fs::symlink_metadata(&target).is_err());
    assert!(std::fs::symlink_metadata(&stage).unwrap().file_type().is_symlink());
    assert_eq!(std::fs::read_link(&stage).unwrap(), outside);
}

#[cfg(unix)]
#[test]
fn link_at_target_is_refused_and_stage_removed() {
    for (link, entry_point) in [
        ("live", "from_ir"),
        ("live", "stage_and_rename"),
        ("dangling", "from_ir"),
        ("dangling", "stage_and_rename"),
    ] {
        let base = TempPath::dir("exchange-target-link");
        let dir = base.path().join("export-dir");
        std::fs::create_dir(&dir).unwrap();
        let outside = base.path().join("outside");
        if link == "live" {
            std::fs::write(&outside, b"original").unwrap();
        }
        let target = dir.join("export.json");
        symlink(&outside, &target).unwrap();
        let stage = dir.join("export.json.S.tmp");

        let result = match entry_point {
            "from_ir" => ExchangeAdapter::new().from_ir(&[note()], &target),
            _ => vault_kit::test_seams::stage_and_rename(&target, b"{}", &stage),
        };
        match result {
            Err(vault_kit::VaultKitError::ExportTargetExists(path)) => {
                assert_eq!(path, target.display().to_string(), "{link}, {entry_point}");
            }
            other => panic!("{link}, {entry_point}: expected ExportTargetExists, got {other:?}"),
        }
        if link == "live" {
            assert_eq!(std::fs::read(&outside).unwrap(), b"original", "{link}, {entry_point}");
        } else {
            assert!(std::fs::symlink_metadata(&outside).is_err(), "{link}, {entry_point}");
        }
        assert!(std::fs::symlink_metadata(&target).unwrap().file_type().is_symlink(), "{link}, {entry_point}");
        assert_eq!(std::fs::read_link(&target).unwrap(), outside, "{link}, {entry_point}");
        let names: Vec<_> = std::fs::read_dir(&dir).unwrap()
            .map(|item| item.unwrap().file_name()).collect();
        assert_eq!(names, ["export.json"], "{link}, {entry_point}");
    }
}

#[cfg(unix)]
#[test]
fn existing_entry_at_target_is_refused_and_stage_removed() {
    for (entry, entry_point) in [
        ("file", "from_ir"),
        ("file", "stage_and_rename"),
        ("directory", "from_ir"),
        ("directory", "stage_and_rename"),
    ] {
        let dir = TempPath::dir("exchange-existing-entry");
        let target = dir.path().join("export.json");
        let stage = dir.path().join("export.json.S.tmp");
        if entry == "file" {
            std::fs::write(&target, b"original").unwrap();
            std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o644)).unwrap();
        } else {
            std::fs::create_dir(&target).unwrap();
            std::fs::write(target.join("child"), b"original").unwrap();
        }

        let result = match entry_point {
            "from_ir" => ExchangeAdapter::new().from_ir(&[note()], &target),
            _ => vault_kit::test_seams::stage_and_rename(&target, b"{}", &stage),
        };
        match result {
            Err(vault_kit::VaultKitError::ExportTargetExists(path)) => {
                assert_eq!(path, target.display().to_string(), "{entry}, {entry_point}");
            }
            other => panic!("{entry}, {entry_point}: expected ExportTargetExists, got {other:?}"),
        }
        if entry == "file" {
            assert!(std::fs::symlink_metadata(&target).unwrap().file_type().is_file());
            assert_eq!(std::fs::read(&target).unwrap(), b"original", "{entry_point}");
            assert_eq!(std::fs::metadata(&target).unwrap().permissions().mode() & 0o777, 0o644);
        } else {
            assert!(std::fs::symlink_metadata(&target).unwrap().file_type().is_dir());
            assert_eq!(std::fs::read(target.join("child")).unwrap(), b"original");
            let children: Vec<_> = std::fs::read_dir(&target).unwrap()
                .map(|item| item.unwrap().file_name()).collect();
            assert_eq!(children, ["child"]);
        }
        let names: Vec<_> = std::fs::read_dir(dir.path()).unwrap()
            .map(|item| item.unwrap().file_name()).collect();
        assert_eq!(names, ["export.json"], "{entry}, {entry_point}");
    }
}

#[cfg(unix)]
#[test]
fn falls_back_to_exclusive_create_when_links_are_unsupported() {
    for existing in [false, true] {
        let dir = TempPath::dir("exchange-link-unsupported");
        let target = dir.path().join("export.json");
        let stage = dir.path().join("export.json.S.tmp");
        std::fs::write(&stage, b"new data").unwrap();
        if existing {
            std::fs::write(&target, b"original").unwrap();
            std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o644)).unwrap();
        }

        let result = vault_kit::test_seams::publish_exclusive_with(
            b"new data", &stage, &target,
            &|_, _| Err(std::io::Error::from(std::io::ErrorKind::Unsupported)),
        );
        if existing {
            match result {
                Err(vault_kit::VaultKitError::ExportTargetExists(path)) => {
                    assert_eq!(path, target.display().to_string());
                }
                other => panic!("existing target: expected ExportTargetExists, got {other:?}"),
            }
            assert_eq!(std::fs::read(&target).unwrap(), b"original");
            assert_eq!(std::fs::metadata(&target).unwrap().permissions().mode() & 0o777, 0o644);
        } else {
            result.unwrap();
            assert_eq!(std::fs::read(&target).unwrap(), b"new data");
            assert_eq!(std::fs::metadata(&target).unwrap().permissions().mode() & 0o777, 0o600);
            assert!(!stage.exists());
        }
    }
}

#[cfg(unix)]
#[test]
fn success_writes_data_owner_only_and_leaves_no_stage() {
    let dir = TempPath::dir("exchange-stage-success");
    let target = dir.path().join("export.json");
    let stage = dir.path().join("export.json.S.tmp");

    vault_kit::test_seams::stage_and_rename(&target, b"{}", &stage).unwrap();

    assert_eq!(std::fs::read(&target).unwrap(), b"{}");
    assert_eq!(std::fs::symlink_metadata(&target).unwrap().permissions().mode() & 0o777, 0o600);
    assert!(std::fs::symlink_metadata(&stage).is_err());
}
