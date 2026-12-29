// codechi:test rit
use std::path::PathBuf;
use std::process::Command;

use serde_json::Value;

use super::support::{entry_for, extractor_files, leftovers, receipt, setup, tarball_of, WEIGHTS_ID};
use crate::commands::models::{status_lines, InstallOutcome};

#[test]
fn a_sha256_mismatch_is_refused_and_nothing_is_placed() {
    let wrong = "0".repeat(64);
    let s = setup("mismatch", &extractor_files(Some(&receipt(WEIGHTS_ID))), Some(&wrong), WEIGHTS_ID);
    let InstallOutcome::Refused { reason, .. } = s.installer.install(&s.entry, None) else { panic!("refused") };
    assert!(reason.contains("differs from the manifest's"), "{reason}");
    assert!(!s.settings.join("models/kgf-tiny-q4").exists());
    assert!(leftovers(&s.settings.join("models")).is_empty());
}

#[test]
fn an_unsafe_or_linked_tar_member_is_refused() {
    let s = setup("unsafe", &extractor_files(Some(&receipt(WEIGHTS_ID))), None, WEIGHTS_ID);
    let source = s.root.join("linked");
    std::fs::create_dir_all(&source).unwrap();
    std::fs::write(source.join("prefill_b.onnx"), b"prefill").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink("/etc/hosts", source.join("tokenizer.json")).unwrap();
    let linked = s.root.join("linked.tar.gz");
    assert!(Command::new("tar").arg("-czf").arg(&linked).arg("-C").arg(&source).arg(".").status().unwrap().success());
    let mut entry = s.entry.clone();
    entry.url = format!("file://{}", linked.display());
    entry.sha256 = crate::core::release::sha256_hex(&linked).unwrap();
    let InstallOutcome::Refused { reason, .. } = s.installer.install(&entry, None) else { panic!("refused") };
    assert!(reason.contains("not a regular file or directory"), "{reason}");
    let absolute = s.root.join("absolute.tar.gz");
    assert!(Command::new("tar").arg("-czPf").arg(&absolute).arg(source.join("prefill_b.onnx")).status().unwrap().success());
    entry.url = format!("file://{}", absolute.display());
    entry.sha256 = crate::core::release::sha256_hex(&absolute).unwrap();
    let InstallOutcome::Refused { reason, .. } = s.installer.install(&entry, None) else { panic!("refused") };
    assert!(reason.contains("absolute"), "{reason}");
    assert!(!s.settings.join("models/kgf-tiny-q4").exists());
}

#[test]
fn an_invalid_package_is_refused_and_removed() {
    let mut files = extractor_files(Some(&receipt(WEIGHTS_ID)));
    files.retain(|(name, _)| name != "decode_b.onnx");
    let s = setup("invalid", &files, None, WEIGHTS_ID);
    let InstallOutcome::Refused { reason, .. } = s.installer.install(&s.entry, None) else { panic!("refused") };
    assert_eq!(reason, "the package does not validate: the extractor package is refused (assetMismatch)");
    assert!(!s.settings.join("models/kgf-tiny-q4").exists());
    assert!(leftovers(&s.settings.join("models")).is_empty());
    let config: Value = serde_json::from_slice(&std::fs::read(s.settings.join("config.json")).unwrap()).unwrap();
    assert!(config["fact_extraction"].get("onnx_asset").is_none());
    assert!(config["fact_extraction"].get("gguf").is_none());
}

#[test]
fn receiptless_extractor_installs() {
    for (case, receipt) in [
        ("missing-receipt", None),
        ("no-weights-id", Some(r#"{"schema_version":1,"prefill_tokens":1024,"measured_peak_bytes":4007839856}"#)),
        ("unparsable-receipt", Some("not json")),
    ] {
        let s = setup(case, &extractor_files(receipt), None, WEIGHTS_ID);
        let target = s.settings.join("models/kgf-tiny-q4");
        assert_eq!(s.installer.install(&s.entry, None), InstallOutcome::Installed {
            id: "kgf-tiny-q4".into(), directory: target.clone(), weights_id: WEIGHTS_ID.into(),
        }, "{case}");
        assert!(target.is_dir(), "{case}");
        let config: Value = serde_json::from_slice(&std::fs::read(s.settings.join("config.json")).expect(case)).expect(case);
        assert_eq!(config["fact_extraction"]["onnx_asset"], target.display().to_string(), "{case}");
        assert!(leftovers(&s.settings.join("models")).is_empty(), "{case}");
    }
}

#[test]
fn a_receipt_weights_id_other_than_the_manifests_is_refused() {
    let other = WEIGHTS_ID.replace("best", "last");
    let s = setup("weights", &extractor_files(Some(&receipt(&other))), None, WEIGHTS_ID);
    let InstallOutcome::Refused { reason, .. } = s.installer.install(&s.entry, None) else { panic!("refused") };
    assert!(reason.contains("differs from the manifest's"), "{reason}");
    assert!(!s.settings.join("models/kgf-tiny-q4").exists());
}

#[test]
fn a_read_only_directory_in_a_tarball_leaves_nothing_behind() {
    let s = setup("readonly", &extractor_files(Some(&receipt(WEIGHTS_ID))), None, WEIGHTS_ID);
    let source = s.root.join("ro-source");
    std::fs::create_dir_all(source.join("ro")).unwrap();
    for (name, bytes) in extractor_files(Some(&receipt(WEIGHTS_ID))) { std::fs::write(source.join(name), bytes).unwrap(); }
    std::fs::write(source.join("ro/x"), b"x").unwrap();
    #[cfg(unix)]
    { use std::os::unix::fs::PermissionsExt; std::fs::set_permissions(source.join("ro"), std::fs::Permissions::from_mode(0o555)).unwrap(); }
    let (tarball, mut pins) = tarball_of(&s.root, "ro", &source);
    pins.retain(|p| p.path != "ro/x");
    // Refused (ro/x is unlisted) with nothing left in models/.
    let InstallOutcome::Refused { reason, .. } = s.installer.install(&entry_for("kgf-tiny-q4", "extractor", &tarball, pins), None)
        else { panic!("refused") };
    assert!(reason.contains("ro/x, which its record does not list"), "{reason}");
    assert!(leftovers(&s.settings.join("models")).is_empty(), "{:?}", leftovers(&s.settings.join("models")));
    // Listed, it installs; a reinstall from another tarball leaves no moved-aside copy.
    let (_, all) = tarball_of(&s.root, "ro2", &source);
    assert!(matches!(s.installer.install(&entry_for("kgf-tiny-q4", "extractor", &tarball, all.clone()), None), InstallOutcome::Installed { .. }));
    std::fs::write(source.join("tokenizer.json"), b"{ }").unwrap();
    let (changed, changed_pins) = tarball_of(&s.root, "ro3", &source);
    assert!(matches!(s.installer.install(&entry_for("kgf-tiny-q4", "extractor", &changed, changed_pins), None), InstallOutcome::Installed { .. }));
    assert!(leftovers(&s.settings.join("models")).is_empty(), "{:?}", leftovers(&s.settings.join("models")));
    #[cfg(unix)]
    { use std::os::unix::fs::PermissionsExt; std::fs::set_permissions(source.join("ro"), std::fs::Permissions::from_mode(0o755)).unwrap(); }
}

#[test]
fn a_tarball_past_its_pinned_bytes_is_refused_before_it_is_copied() {
    let s = setup("cap", &extractor_files(Some(&receipt(WEIGHTS_ID))), None, WEIGHTS_ID);
    let source = s.root.join("big-source");
    std::fs::create_dir_all(&source).unwrap();
    for (name, bytes) in extractor_files(Some(&receipt(WEIGHTS_ID))) { std::fs::write(source.join(name), bytes).unwrap(); }
    // An unlisted 3 MiB file of incompressible bytes makes the tarball larger than its pins allow.
    let mut state = 0x9E37_79B9_7F4A_7C15u64;
    let noise: Vec<u8> = (0..3u32 << 20).map(|_| { state ^= state << 13; state ^= state >> 7; state ^= state << 17; state as u8 }).collect();
    std::fs::write(source.join("noise.bin"), noise).unwrap();
    let (tarball, mut pins) = tarball_of(&s.root, "big", &source);
    pins.retain(|p| p.path != "noise.bin");
    let InstallOutcome::Refused { reason, .. } = s.installer.install(&entry_for("kgf-tiny-q4", "extractor", &tarball, pins), None)
        else { panic!("refused") };
    assert!(reason.contains("more than its pinned files allow"), "{reason}");
    assert!(leftovers(&s.settings.join("models")).is_empty());
}

#[test]
fn a_key_that_cannot_be_written_restores_the_earlier_package() {
    let s = setup("rollback", &extractor_files(Some(&receipt(WEIGHTS_ID))), None, WEIGHTS_ID);
    assert!(matches!(s.installer.install(&s.entry, None), InstallOutcome::Installed { .. }));
    let target = s.settings.join("models/kgf-tiny-q4");
    let earlier = std::fs::read(target.join(model_runtime_kit::INSTALLED_PACKAGE_FILE)).unwrap();
    std::fs::write(s.settings.join("config.json"), b"[1]").unwrap();
    let source = s.root.join("next-source");
    std::fs::create_dir_all(&source).unwrap();
    for (name, bytes) in extractor_files(Some(&receipt(WEIGHTS_ID))) { std::fs::write(source.join(name), bytes).unwrap(); }
    std::fs::write(source.join("tokenizer.json"), b"{ }").unwrap();
    let (tarball, pins) = tarball_of(&s.root, "next", &source);
    let InstallOutcome::Refused { reason, .. } = s.installer.install(&entry_for("kgf-tiny-q4", "extractor", &tarball, pins), None)
        else { panic!("refused") };
    assert_eq!(reason, "config.json is not a JSON object");
    assert_eq!(std::fs::read(s.settings.join("config.json")).unwrap(), b"[1]", "neither key is written");
    assert_eq!(std::fs::read(target.join(model_runtime_kit::INSTALLED_PACKAGE_FILE)).unwrap(), earlier);
    assert_eq!(std::fs::read(target.join("tokenizer.json")).unwrap(), b"{}");
    assert!(leftovers(&s.settings.join("models")).is_empty());
}

#[cfg(unix)]
#[test]
fn a_symlinked_tarball_is_refused_as_in_swift() {
    let s = setup("tarlink", &extractor_files(Some(&receipt(WEIGHTS_ID))), None, WEIGHTS_ID);
    let tarball = PathBuf::from(s.entry.url.trim_start_matches("file://"));
    let link = s.root.join("link.tar.gz");
    std::os::unix::fs::symlink(&tarball, &link).unwrap();
    let mut entry = s.entry.clone();
    entry.url = format!("file://{}", link.display());
    let InstallOutcome::Refused { reason, .. } = s.installer.install(&entry, None) else { panic!("refused") };
    assert!(reason.ends_with("link.tar.gz is not a regular file"), "{reason}");
}

#[test]
fn an_earlier_package_that_cannot_be_restored_is_kept_where_the_reason_names_it() {
    let mut s = setup("restore", &extractor_files(Some(&receipt(WEIGHTS_ID))), None, WEIGHTS_ID);
    assert!(matches!(s.installer.install(&s.entry, None), InstallOutcome::Installed { .. }));
    // Placing the new package fails, and so does putting the earlier one back.
    s.installer.rename = Box::new(|from, to| {
        let name = from.file_name().unwrap().to_string_lossy().into_owned();
        if name.starts_with(".staging-") || name.starts_with(".replaced-") {
            return Err(std::io::Error::other(format!("refused rename to {}", to.display())));
        }
        std::fs::rename(from, to)
    });
    let source = s.root.join("next-source");
    std::fs::create_dir_all(&source).unwrap();
    for (name, bytes) in extractor_files(Some(&receipt(WEIGHTS_ID))) { std::fs::write(source.join(name), bytes).unwrap(); }
    std::fs::write(source.join("tokenizer.json"), b"{ }").unwrap();
    let (tarball, pins) = tarball_of(&s.root, "next", &source);
    let InstallOutcome::Refused { reason, .. } = s.installer.install(&entry_for("kgf-tiny-q4", "extractor", &tarball, pins), None)
        else { panic!("refused") };
    let kept = reason.split("is kept at ").nth(1).and_then(|rest| rest.split(':').next()).map(PathBuf::from)
        .unwrap_or_else(|| panic!("the reason names where the earlier package is kept: {reason}"));
    assert!(kept.join(model_runtime_kit::INSTALLED_PACKAGE_FILE).exists(), "{reason}");
    assert!(!s.settings.join("models/kgf-tiny-q4").exists());
    // Status shows the kept package, so its bytes are not lost from view.
    let name = kept.file_name().unwrap().to_string_lossy().into_owned();
    assert_eq!(status_lines(&s.settings), vec![format!(
        "  {name}: earlier package kgf-tiny-q4 (weights {WEIGHTS_ID}) kept after a failed install; move it back or remove it")]);
}
