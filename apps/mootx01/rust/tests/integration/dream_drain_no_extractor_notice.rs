#![cfg(unix)]

extern crate sqlcipher;

use genius_locus_kit::{EstateCoordinator, EstatePreferenceKey, EstatePreferenceValue};
use genius_locus_kit_migrations::MigrationChainExt;
use locus_kit::{drawer_store::DrawerStore, drawer_store_sqlite::SqliteDrawerStore, estate_types::OwnerCredentials};
use std::process::{Command, Stdio};
use std::sync::Arc;

#[test]
fn dream_and_drain_report_missing_extractor_once_when_enabled() {
    let mut failures = Vec::new();
    for (command, enabled) in [("dream", true), ("drain", true), ("drain", false)] {
        let scratch = tempfile::tempdir().unwrap();
        let root = scratch.path().canonicalize().unwrap();
        for dir in ["bin", "estate", "home", "data", "config", "cache", "tmp"] {
            std::fs::create_dir(root.join(dir)).unwrap();
        }
        let binary = root.join("bin/mootx01");
        std::fs::copy(env!("CARGO_BIN_EXE_mootx01"), &binary).unwrap();

        let db = root.join("estate/estate.sqlite");
        let new = genius_locus_kit::estate_database_classifier::sqlite_file(&db).unwrap().unwrap();
        let store = Arc::new(SqliteDrawerStore::from_path(db.to_str().unwrap(), 1_700_000_000_000, None, 5.0).unwrap());
        let mut coord = EstateCoordinator::new();
        let handle = coord.open(store as Arc<dyn DrawerStore>, OwnerCredentials::new("test"), 0, 100).unwrap();
        coord.create_current_layout(&handle, new, 1_700_000_000_000).unwrap();
        let preference = if enabled { EstatePreferenceValue::On } else { EstatePreferenceValue::Off };
        coord.provision_preference(&handle, EstatePreferenceKey::FactExtraction, preference, 1_700_000_000_000).unwrap();
        drop(coord);

        let stderr_path = root.join("stderr");
        let status = Command::new(binary)
            .args([command, "--db"]).arg(root.join("estate"))
            .current_dir(&root).env_clear()
            .env("HOME", root.join("home")).env("XDG_DATA_HOME", root.join("data"))
            .env("XDG_CONFIG_HOME", root.join("config")).env("XDG_CACHE_HOME", root.join("cache"))
            .env("TMPDIR", root.join("tmp")).env("PATH", "/usr/bin:/bin")
            .stdin(Stdio::null()).stdout(Stdio::null())
            .stderr(Stdio::from(std::fs::File::create(&stderr_path).unwrap()))
            .status().unwrap();
        let stderr = std::fs::read_to_string(stderr_path).unwrap();
        let notices = stderr.lines().filter(|line| line.contains("no extractor is available, so signal 14 is inactive")).count();
        let skipped = stderr.lines().any(|line| line.contains("fact extraction skipped"));
        let signal = stderr.lines().any(|line| line.contains("signal 14"));
        let label = format!("{command}/{}", if enabled { "On" } else { "Off" });
        if !status.success() || skipped || (enabled && notices != 1) || (!enabled && signal) {
            failures.push(format!("{label}: FAIL status={status}, notices={notices}, skipped={skipped}, signal={signal}\nstderr:\n{stderr}"));
        } else {
            eprintln!("{label}: PASS");
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
