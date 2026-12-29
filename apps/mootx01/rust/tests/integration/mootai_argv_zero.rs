// Proves `mootx01 dream` and `serve` launch mootai from beside the executable the kernel started, never from
// argv[0] (absolute path to a decoy, or a bare name beside a decoy working directory). Fact extraction is Off, so
// the launch comes from the lattice scorer: the estate's config.json turns on fdc_scoring over a fixture
// classifier, and one captured drawer owes lattice scoring. Swift twin:
// Tests/Integration/MootFactExtractorActivationIntegrationTests/MootAIArgvZeroTests.swift.
#![cfg(unix)]

extern crate sqlcipher;

use genius_locus_kit::{EstateCoordinator, EstatePreferenceKey, EstatePreferenceValue};
use genius_locus_kit_migrations::MigrationChainExt;
use locus_kit::{
    drawer_operational::CaptureChannel,
    drawer_store::DrawerStore,
    drawer_store_sqlite::SqliteDrawerStore,
    estate_types::{LatticeAnchor, OwnerCredentials},
    frames::CaptureFrame,
};
use std::os::unix::{fs::PermissionsExt, process::CommandExt};
use std::process::{Command, Stdio};
use std::sync::Arc;

#[test]
fn mootai_never_trusts_argv_zero() {
    let mut failures = Vec::new();
    for (command, case) in [("dream", "absolute"), ("dream", "bare"), ("serve", "absolute"), ("serve", "bare")] {
        let scratch = tempfile::tempdir().unwrap();
        let root = scratch.path().canonicalize().unwrap();
        for dir in ["real", "decoy", "estate", "classifier", "home", "data", "config", "cache", "tmp"] {
            std::fs::create_dir(root.join(dir)).unwrap();
        }
        let real = root.join("real/mootx01");
        let decoy = root.join("decoy/mootx01");
        std::fs::copy(env!("CARGO_BIN_EXE_mootx01"), &real).unwrap();
        std::fs::write(&decoy, b"not an executable").unwrap();
        for name in ["real", "decoy"] {
            let script = root.join(name).join("mootai");
            std::fs::write(&script, format!("#!/bin/sh\necho {name} >> '{}'\n", root.join("launched").display())).unwrap();
            std::fs::set_permissions(script, std::fs::Permissions::from_mode(0o755)).unwrap();
        }

        let estate = root.join("estate");
        let classifier = root.join("classifier");
        for name in ["model.onnx", "tokenizer.json"] {
            std::fs::write(classifier.join(name), format!("fixture {name}")).unwrap();
        }
        std::fs::write(classifier.join("model.onnx.export-receipt.json"),
            r#"{"schema_version":1,"measured_peak_bytes":300000000,"runs":3,"method":"m"}"#).unwrap();
        std::fs::write(estate.join("config.json"), serde_json::json!({
            "fact_extraction": {"classifier_onnx_asset": classifier.join("model.onnx"), "classifier_version": "v1"},
            "fdc_scoring": {"enabled": true, "profile_id": "p", "policy_revision": "r", "minimum_score": 0.5, "quality_rank": 1},
            "duties": {"fact_extraction_cadence_seconds": 1}}).to_string()).unwrap();

        let db = estate.join("estate.sqlite");
        let new = genius_locus_kit::estate_database_classifier::sqlite_file(&db).unwrap().unwrap();
        let store = Arc::new(SqliteDrawerStore::from_path(db.to_str().unwrap(), 1_700_000_000_000, None, 5.0).unwrap());
        let mut coord = EstateCoordinator::new();
        let handle = coord.open(store as Arc<dyn DrawerStore>, OwnerCredentials::new("test"), 0, 100).unwrap();
        coord.create_current_layout(&handle, new, 1_700_000_000_000).unwrap();
        coord.provision_preference(&handle, EstatePreferenceKey::FactExtraction, EstatePreferenceValue::Off, 1_700_000_000_000).unwrap();
        coord.capture(&handle, CaptureFrame::new("Jack's birthday is June 20th.", CaptureChannel::Typed,
            "facts", LatticeAnchor::udc("000"), "test", "test-v1"), 1_700_000_000_000).unwrap();
        drop(coord);

        let arg0 = if case == "absolute" { decoy.as_os_str() } else { std::ffi::OsStr::new("mootx01") };
        let stderr = root.join("stderr");
        let mut cmd = Command::new(&real);
        cmd.arg0(arg0).args([command, "--db"]).arg(&estate)
            .current_dir(root.join("decoy")).env_clear()
            .env("HOME", root.join("home")).env("XDG_DATA_HOME", root.join("data"))
            .env("XDG_CONFIG_HOME", root.join("config")).env("XDG_CACHE_HOME", root.join("cache"))
            .env("TMPDIR", root.join("tmp")).env("PATH", "/usr/bin:/bin")
            .env("MOOTX01_BRAIN_TICK_MS", "100")
            .stdin(Stdio::null()).stdout(Stdio::null())
            .stderr(Stdio::from(std::fs::File::create(&stderr).unwrap()));
        if command == "serve" { cmd.args(["--http", "0"]); }
        let mut child = cmd.spawn().unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        loop {
            if child.try_wait().unwrap().is_some() || std::time::Instant::now() >= deadline
                || (command == "serve" && !std::fs::read_to_string(root.join("launched")).unwrap_or_default().is_empty()) { break; }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        let _ = child.kill();
        child.wait().unwrap();
        let launched = std::fs::read_to_string(root.join("launched")).unwrap_or_default();
        if !launched.lines().any(|line| line == "real") || launched.lines().any(|line| line == "decoy") {
            failures.push(format!("{command}/{case}: launched={launched:?}; stderr={}", std::fs::read_to_string(stderr).unwrap_or_default()));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
