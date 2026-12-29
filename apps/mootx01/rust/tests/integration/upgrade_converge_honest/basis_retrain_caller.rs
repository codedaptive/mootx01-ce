use std::fs;

use aria_mcp::estate_registry::EstateRegistry;
use locus_kit::{drawer_operational::CaptureChannel, estate_types::LatticeAnchor, frames::CaptureFrame};
use mootx01_cli::commands::converge_debt_ledger::ConvergeDebtLedger;
use mootx01_cli::commands::converge_debt_recording::ConvergeDebtRecording;
use crate::support::{create_plaintext_estate, describe, run, Scratch, ESTATE};

#[test]
fn drain_reports_completed_basis_retrain() {
    let scratch = Scratch::new();
    create_plaintext_estate(&scratch);
    let path = scratch.database().to_string_lossy().into_owned();
    let (registry, _) = EstateRegistry::new_sqlite_for_maintenance_with_report_at(&path, "aria-mcp-default", 1_800_000_000_000).unwrap();
    {
        let mut coord = registry.coord.lock().unwrap();
        assert!(coord.basis_retrain_owed(&registry.default.handle).unwrap());
        // Drain's encode trains a never-trained slot at first ingest. Train a stable basis
        // on 50 single-chunk drawers so encode leaves it alone. Leave 25 more unindexed
        // so indexing them during drain makes the finisher owe a growth retrain (B-25).
        let note = |i| CaptureFrame::new(format!("Circuit analysis note number {i}."),
            CaptureChannel::Typed, "facts", LatticeAnchor::udc("500"), "test", "test-v1");
        for i in 0..50 {
            coord.capture(&registry.default.handle, note(i), 1_800_000_000_000).unwrap();
        }
        assert!(coord.reindex_corpus(&registry.default.handle, 1_800_000_000_000).unwrap());
        assert!(!coord.basis_retrain_owed(&registry.default.handle).unwrap());
        for i in 50..75 {
            coord.capture(&registry.default.handle, note(i), 1_800_000_000_000).unwrap();
        }
        coord.close(&registry.default.handle).unwrap();
    }
    drop(registry);
    let result = run(&scratch, &["drain", "--db", ESTATE]);
    assert!(result.status.success(), "{}", describe(&result));
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert!(stderr.lines().any(|line| line == "mootx01 drain: basis retrain complete"), "{}", describe(&result));
    let (registry, _) = EstateRegistry::new_sqlite_for_maintenance_with_report_at(&path, "aria-mcp-default", 1_800_000_000_000).unwrap();
    let mut coord = registry.coord.lock().unwrap();
    assert!(!coord.basis_retrain_owed(&registry.default.handle).unwrap());
    coord.close(&registry.default.handle).unwrap();
}

#[test]
fn ssc_facts_reports_completed_basis_retrain() {
    let scratch = Scratch::new();
    create_plaintext_estate(&scratch);
    let path = scratch.database().to_string_lossy().into_owned();
    let (registry, _) = EstateRegistry::new_sqlite_for_maintenance_with_report_at(&path, "aria-mcp-default", 1_800_000_000_000).unwrap();
    {
        let mut coord = registry.coord.lock().unwrap();
        assert!(coord.basis_retrain_owed(&registry.default.handle).unwrap());
        coord.close(&registry.default.handle).unwrap();
    }
    drop(registry);
    let file = scratch.database().parent().unwrap().join("upgrade-owed.json");
    fs::write(&file, br#"{"owed":{"ssc-facts-backfill":["basis-retrain"]},"version":1}"#).unwrap();
    let result = run(&scratch, &["upgrade", "--backfill-only", "--db", ESTATE]);
    assert!(result.status.success(), "{}", describe(&result));
    let stdout = String::from_utf8_lossy(&result.stdout);
    assert!(stdout.lines().any(|line| line == "  ✓ ssc facts: basis retrained" || line.starts_with("  ✓ ssc facts: basis retrained over ")), "{}", describe(&result));
    assert!(!file.exists());
}

#[test]
fn ssc_facts_keeps_debt_when_no_retrain_ran() {
    let scratch = Scratch::new();
    create_plaintext_estate(&scratch);
    let path = scratch.database().to_string_lossy().into_owned();
    let (registry, _) = EstateRegistry::new_sqlite_for_maintenance_with_report_at(&path, "aria-mcp-default", 1_800_000_000_000).unwrap();
    {
        let mut coord = registry.coord.lock().unwrap();
        // CorpusKit trains nothing over an empty corpus (train_trainable_slots_impl.rs) and B-25 keeps a never-trained slot owed, so a drawer goes in first.
        coord.capture(&registry.default.handle, CaptureFrame::new("A circuit analysis note.",
            CaptureChannel::Typed, "facts", LatticeAnchor::udc("500"), "test", "test-v1"),
            1_800_000_000_000).unwrap();
        assert!(coord.reindex_corpus(&registry.default.handle, 1_800_000_000_000).unwrap());
        assert!(!coord.basis_retrain_owed(&registry.default.handle).unwrap());
        coord.close(&registry.default.handle).unwrap();
    }
    drop(registry);
    let database = scratch.database();
    let directory = database.parent().unwrap();
    let file = directory.join("upgrade-owed.json");
    fs::write(&file, br#"{"owed":{"ssc-facts-backfill":["basis-retrain"]},"version":1}"#).unwrap();
    let result = run(&scratch, &["upgrade", "--backfill-only", "--db", ESTATE]);
    assert!(result.status.success(), "{}", describe(&result));
    let stdout = String::from_utf8_lossy(&result.stdout);
    assert!(stdout.contains("  … ssc facts: resuming the basis retrain an earlier upgrade started"), "{}", describe(&result));
    assert!(!stdout.contains("  ✓ ssc facts: basis retrained"), "{}", describe(&result));
    assert!(!stdout.contains("  ⚠ ssc facts: basis retrain degraded"), "{}", describe(&result));
    assert_eq!(ConvergeDebtLedger::new(directory).owed("ssc-facts-backfill").unwrap(),
        ["basis-retrain".to_string()].into_iter().collect::<std::collections::BTreeSet<_>>());
}
