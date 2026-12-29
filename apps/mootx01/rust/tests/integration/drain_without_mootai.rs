#![cfg(unix)]

extern crate sqlcipher;

use genius_locus_kit::{EstateCoordinator, EstatePreferenceKey, EstatePreferenceValue};
use genius_locus_kit_migrations::MigrationChainExt;
use locus_kit::{drawer_operational::CaptureChannel, drawer_store::DrawerStore,
    drawer_store_sqlite::SqliteDrawerStore, estate_types::{LatticeAnchor, OwnerCredentials}, frames::CaptureFrame};
use std::os::unix::fs::PermissionsExt;
use std::process::{Command, Stdio};
use std::sync::Arc;

#[test]
fn drain_without_mootai_reports_owed_lanes() {
    let mut failures = Vec::new();
    for (label, preference, present, expected_notices) in [
        ("On", EstatePreferenceValue::On, false, 1),
        ("Off", EstatePreferenceValue::Off, false, 0),
        ("Mootai present", EstatePreferenceValue::Off, true, 0),
    ] {
        let scratch = tempfile::tempdir().unwrap();
        let root = scratch.path().canonicalize().unwrap();
        for dir in ["bin", "estate", "home", "data", "config", "cache", "tmp"] {
            std::fs::create_dir(root.join(dir)).unwrap();
        }
        let binary = root.join("bin/mootx01");
        std::fs::copy(env!("CARGO_BIN_EXE_mootx01"), &binary).unwrap();
        if present {
            let mootai = root.join("bin/mootai");
            std::fs::write(&mootai, "#!/bin/sh\nprintf '%s\n' \"$1\" >> \"$0.launches\"\nexit 1\n").unwrap();
            std::fs::set_permissions(mootai, std::fs::Permissions::from_mode(0o755)).unwrap();
            let classifier = root.join("classifier");
            std::fs::create_dir(&classifier).unwrap();
            for name in ["model.onnx", "tokenizer.json"] {
                std::fs::write(classifier.join(name), format!("fixture {name}")).unwrap();
            }
            std::fs::write(classifier.join("model.onnx.export-receipt.json"),
                r#"{"schema_version":1,"measured_peak_bytes":300000000,"runs":3,"method":"m"}"#).unwrap();
            std::fs::write(root.join("estate/config.json"), serde_json::json!({
                "recall_compression": {"enabled": true, "model": "mbert"},
                "fact_extraction": {"classifier_onnx_asset": classifier.join("model.onnx"), "classifier_version": "v1"},
                "fdc_scoring": {"enabled": true, "profile_id": "p", "policy_revision": "r",
                    "minimum_score": 0.5, "quality_rank": 1}
            }).to_string()).unwrap();
        }

        let db = root.join("estate/estate.sqlite");
        let new = genius_locus_kit::estate_database_classifier::sqlite_file(&db).unwrap().unwrap();
        let store = Arc::new(SqliteDrawerStore::from_path(db.to_str().unwrap(), 1_700_000_000_000, None, 5.0).unwrap());
        let mut coord = EstateCoordinator::new();
        let handle = coord.open(store as Arc<dyn DrawerStore>, OwnerCredentials::new("test"), 0, 100).unwrap();
        coord.create_current_layout(&handle, new, 1_700_000_000_000).unwrap();
        coord.provision_preference(&handle, EstatePreferenceKey::FactExtraction, preference, 1_700_000_000_000).unwrap();
        if present {
            coord.capture(&handle, CaptureFrame::new("A circuit analysis note.", CaptureChannel::Typed,
                "facts", LatticeAnchor::udc("500"), "test", "test-v1"), 1_700_000_000_000).unwrap();
        }
        drop(coord);

        let stderr_path = root.join("stderr");
        let status = Command::new(binary)
            .args(["drain", "--db"]).arg(root.join("estate"))
            .current_dir(&root).env_clear()
            .env("HOME", root.join("home")).env("XDG_DATA_HOME", root.join("data"))
            .env("XDG_CONFIG_HOME", root.join("config")).env("XDG_CACHE_HOME", root.join("cache"))
            .env("TMPDIR", root.join("tmp")).env("PATH", "/usr/bin:/bin")
            .stdin(Stdio::null()).stdout(Stdio::null())
            .stderr(Stdio::from(std::fs::File::create(&stderr_path).unwrap()))
            .status().unwrap();
        let stderr = std::fs::read_to_string(stderr_path).unwrap();
        let gate = stderr.lines().filter(|line| *line == "mootx01 drain: no mootai beside the current executable; recall compression stays off, and the lattice-score and fact-extraction lanes stay owed").count();
        let absence = stderr.lines().filter(|line| line.contains("no mootai beside the current executable")).count();
        let notices = stderr.lines().filter(|line| line.contains("no extractor is available, so signal 14 is inactive")).count();
        let signal = stderr.lines().any(|line| line.contains("signal 14"));
        let lattice_error = stderr.lines().any(|line| line.contains("lattice-score settle error"));
        let fact_error = stderr.lines().any(|line| line.contains("fact extraction settle error"));
        let recall_attempt = stderr.lines().any(|line| line.starts_with("recall compression unavailable:"));
        // Present row: the stub exits 1 without serving, so the lattice scorer's first request (a captured drawer
        // gives the lattice-score pass work) launches `serve` and fails, which prints the settle error. In this
        // fixture recall compression is unavailable (its build prints `recall compression unavailable:` and its
        // scorer refuses calls without launching), so only the lattice scorer writes a launch line.
        let launches = std::fs::read_to_string(root.join("bin/mootai.launches")).unwrap_or_default();
        let lattice_attempt = launches.lines().any(|line| line == "serve");
        if !status.success() || gate != usize::from(!present) || absence != usize::from(!present) || notices != expected_notices
            || (expected_notices == 0 && signal) || lattice_error != present || fact_error || recall_attempt != present
            || lattice_attempt != present
        {
            failures.push(format!("{label}: FAIL status={status}, gate={gate}, absence={absence}, notices={notices}, signal={signal}, lattice_error={lattice_error}, fact_error={fact_error}, recall_attempt={recall_attempt}, lattice_attempt={lattice_attempt}, launches={launches:?}\nstderr:\n{stderr}"));
        } else {
            eprintln!("{label}: PASS");
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
