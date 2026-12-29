// codechi:test rit
//! commands/models/tests/install.rs — installs that place a package: the runtime skip, the port's runtimes,
//! the placement and keys, the no-op reinstall and the upgrade step.

use std::path::{Path, PathBuf};

use model_runtime_kit::InstalledModelPackage;
use serde_json::Value;

use super::finders_and_stub_judge::finders_and_stub_judge;
use super::support::{extractor_files, leftovers, manifest_json, manifest_with_defaults, manifest_with_runtime, receipt, setup, WEIGHTS_ID};
use crate::commands::models::{install_shipped_defaults, installer, status_lines, InstallOutcome, ModelsManifest};

#[test]
fn rust_skips_a_coreai_package() {
    let entry = ModelsManifest::from_slice(&manifest_with_runtime("coreai")).unwrap().packages.remove(0);
    assert_eq!(installer(Path::new("/unused")).install(&entry, None),
        InstallOutcome::Skipped { id: "p".into(),
            reason: "the package is for the coreai runtime; this port installs onnx or candle".into() });
}

#[test]
fn install_defaults_walks_finder_extractor_judge_base_then_every_adapter() {
    let manifest = ModelsManifest::from_slice(&manifest_with_defaults(&[
        ("a1", "adapter", "coreai", true),
        ("j", "judge", "coreai", true),
        ("b", "base", "coreai", true),
        ("not-default", "adapter", "coreai", false),
        ("f", "finder", "coreai", true),
        ("a2", "adapter", "coreai", true),
        ("e", "extractor", "coreai", true),
    ])).unwrap();
    assert_eq!(installer(Path::new("/unused")).install_defaults(&manifest),
        ["f", "e", "j", "b", "a1", "a2"].map(|id| InstallOutcome::Skipped { id: id.into(),
            reason: "the package is for the coreai runtime; this port installs onnx or candle".into() }));
}

#[test]
fn port_runtimes_are_onnx_and_candle() {
    assert_eq!(installer(Path::new("/unused")).runtimes,
        vec!["onnx".to_string(), "candle".to_string()]);
}

#[test]
fn an_install_places_the_package_writes_its_keys_keeps_the_others_and_status_shows_the_weights_id() {
    let s = setup("install", &extractor_files(Some(&receipt(WEIGHTS_ID))), None, WEIGHTS_ID);
    let outcome = s.installer.install(&s.entry, None);
    let target = s.settings.join("models/kgf-tiny-q4");
    assert_eq!(outcome, InstallOutcome::Installed { id: "kgf-tiny-q4".into(), directory: target.clone(), weights_id: WEIGHTS_ID.into() });
    let config: Value = serde_json::from_slice(&std::fs::read(s.settings.join("config.json")).unwrap()).unwrap();
    assert_eq!(config["daemon"]["stats_store"], "/kept");
    assert_eq!(config["fact_extraction"]["provider"], "tiny");
    assert_eq!(config["fact_extraction"]["onnx_asset"], target.display().to_string());
    assert_eq!(config["fact_extraction"]["tokenizer"], target.join("tokenizer.json").display().to_string());
    assert!(config["fact_extraction"].get("gguf").is_none());
    let record = InstalledModelPackage::read(&target).unwrap().unwrap();
    assert_eq!(record.weights_id, WEIGHTS_ID);
    record.verify(&target).unwrap();
    assert_eq!(status_lines(&s.settings), vec![format!("  kgf-tiny-q4 (extractor, onnx): weights {WEIGHTS_ID}")]);
    assert!(leftovers(&s.settings.join("models")).is_empty());
}

#[test]
fn a_reinstall_of_the_same_tarball_is_a_no_op() {
    let s = setup("reinstall", &extractor_files(Some(&receipt(WEIGHTS_ID))), None, WEIGHTS_ID);
    assert!(matches!(s.installer.install(&s.entry, None), InstallOutcome::Installed { .. }));
    let target = s.settings.join("models/kgf-tiny-q4");
    let config = std::fs::read(s.settings.join("config.json")).unwrap();
    let modified = std::fs::metadata(target.join("prefill_b.onnx.data")).unwrap().modified().unwrap();
    assert_eq!(s.installer.install(&s.entry, None), InstallOutcome::Unchanged { id: "kgf-tiny-q4".into() });
    assert_eq!(std::fs::read(s.settings.join("config.json")).unwrap(), config);
    assert_eq!(std::fs::metadata(target.join("prefill_b.onnx.data")).unwrap().modified().unwrap(), modified);
}

#[test]
fn reinstall_with_different_weights_id_places_again() {
    let s = setup("reinstall-weights", &extractor_files(None), None, WEIGHTS_ID);
    assert!(matches!(s.installer.install(&s.entry, None), InstallOutcome::Installed { .. }));
    let weights = "tiny-entry/q4-s42/last@8bb38b85313bb46a1d96648fbb6dfcb109d0e96780d9bf4f2894fea10fab9aac";
    let mut entry = s.entry.clone();
    entry.weights_id = weights.into();
    let target = s.settings.join("models/kgf-tiny-q4");
    assert_eq!(s.installer.install(&entry, None), InstallOutcome::Installed {
        id: "kgf-tiny-q4".into(), directory: target.clone(), weights_id: weights.into() });
    let record = InstalledModelPackage::read(&target).unwrap().unwrap();
    assert_eq!(record.weights_id, weights);
    assert!(leftovers(&s.settings.join("models")).is_empty());
}

#[test]
fn the_upgrade_step_installs_the_shipped_defaults_and_passes_without_a_manifest() {
    let s = setup("upgrade", &extractor_files(Some(&receipt(WEIGHTS_ID))), None, WEIGHTS_ID);
    let executable = s.root.join("prefix/bin/mootx01");
    std::fs::create_dir_all(executable.parent().unwrap()).unwrap();
    std::fs::write(&executable, b"").unwrap();
    assert_eq!(install_shipped_defaults(&s.installer, &executable), (true, vec!["✓ model packages: no models manifest".to_string()]));
    let share = s.root.join("prefix/share/mootx01");
    std::fs::create_dir_all(&share).unwrap();
    let (path, pins) = (PathBuf::from(s.entry.url.trim_start_matches("file://")), s.entry.files.clone());
    std::fs::write(share.join("models.json"), manifest_json("kgf-tiny-q4", &path, &s.entry.sha256, &pins, WEIGHTS_ID)).unwrap();
    let (ok, lines) = install_shipped_defaults(&s.installer, &executable);
    assert!(ok, "{lines:?}");
    assert!(lines[0].starts_with("✓ kgf-tiny-q4: installed at "), "{lines:?}");
    assert!(s.settings.join("models/kgf-tiny-q4/model-package.json").exists());
}

#[test]
fn judge_without_finder() {
    let s = setup("judge-without-finder", &extractor_files(Some(&receipt(WEIGHTS_ID))), None, WEIGHTS_ID);
    let (_, judge) = finders_and_stub_judge(&s.root, Some("on"));
    let outcomes = s.installer.install_defaults(&ModelsManifest { packages: vec![judge, s.entry] });
    assert_eq!(outcomes.iter().map(InstallOutcome::succeeded).collect::<Vec<_>>(), [true, false], "{outcomes:?}");
    assert_eq!(outcomes[1], InstallOutcome::Refused { id: "kgf-judge".into(),
        reason: "the package does not validate: a judge package needs the finder package installed first".into() });
    let config: Value = serde_json::from_slice(&std::fs::read(s.settings.join("config.json")).unwrap()).unwrap();
    let fact = config["fact_extraction"].as_object().unwrap();
    assert!(!fact.contains_key("judge_package"), "{config}");
    assert!(!fact.contains_key("judge"), "{config}");
    assert!(!s.settings.join("models/kgf-judge").exists());
}

#[test]
fn already_installed_judge_needs_its_selector() {
    let s = setup("judge-selector", &extractor_files(Some(&receipt(WEIGHTS_ID))), None, WEIGHTS_ID);
    let (finders_entry, judge_entry) = finders_and_stub_judge(&s.root, None);
    assert!(matches!(s.installer.install(&finders_entry, None), InstallOutcome::Installed { .. }));
    assert!(matches!(s.installer.install(&judge_entry, None), InstallOutcome::Installed { .. }));
    let refused = InstallOutcome::Refused { id: "kgf-judge".into(),
        reason: "a judge package needs the finder package installed first".into() };
    let unchanged = InstallOutcome::Unchanged { id: "kgf-judge".into() };
    let judge_path = s.settings.join("models/kgf-judge").display().to_string();
    for (name, selector, expected, judge_package) in [
        ("no selector", None, refused.clone(), None),
        ("missing selector", Some(s.root.join("no-such-finders")), refused, None),
        ("selector present", Some(s.settings.join("models/kgf-finders")), unchanged, Some(judge_path)),
    ] {
        let mut config: Value = serde_json::from_slice(&std::fs::read(s.settings.join("config.json")).unwrap()).unwrap();
        let fact_extraction = config["fact_extraction"].as_object_mut().unwrap();
        fact_extraction.remove("judge_package");
        fact_extraction.remove("selector_package");
        if let Some(selector) = &selector { fact_extraction.insert("selector_package".into(), selector.display().to_string().into()); }
        std::fs::write(s.settings.join("config.json"), serde_json::to_vec(&config).unwrap()).unwrap();
        assert_eq!(s.installer.install(&judge_entry, None), expected, "{name}");
        let config: Value = serde_json::from_slice(&std::fs::read(s.settings.join("config.json")).unwrap()).unwrap();
        assert_eq!(config["fact_extraction"].get("judge_package").and_then(Value::as_str), judge_package.as_deref(), "{name}");
    }
}
