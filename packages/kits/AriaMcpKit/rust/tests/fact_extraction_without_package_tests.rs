// codechi:test rit
//! fact_extraction_without_package_tests.rs: with no fact-extraction package installed, the start and dream
//! builders return no cycle, the dream batches succeed and owe no fact debt, and the builders print no notice
//! while the master is Off and exactly two signal 14 notices, nothing else, across the start, dream builder and batch
//! calls while On.
//! Twin: FactExtractionWithoutPackageTests.swift.
//! The process-global mootai child requires a fresh process for each case.

use std::process::Command;

use aria_mcp::estate_registry::EstateRegistry;
use genius_locus_kit::brain::duty_queue::DutyKind;
use genius_locus_kit::{EstatePreferenceKey, EstatePreferenceValue};

use crate::scratch::ScratchDir;

const CHILD: &str = "ARIA_NO_PACKAGE_TEST_CHILD";
const BEGIN: &str = "--- extraction calls stderr begin ---";
const END: &str = "--- extraction calls stderr end ---";

fn extraction_without_package(master: EstatePreferenceValue) -> Option<String> {
    let thread = std::thread::current();
    let name = thread.name().unwrap();
    if std::env::var(CHILD).as_deref() != Ok(name) {
        let output = aria_mcp::build_serial::test_process::run_test_child(
            Command::new(std::env::current_exe().unwrap())
                .args(["--exact", name, "--nocapture", "--test-threads=1"])
                .env(CHILD, name),
        );
        let (_, rest) = output.split_once(BEGIN).expect("child started the calls");
        let (stderr, _) = rest.split_once(END).expect("child finished the calls");
        let stderr = stderr.trim().to_owned();
        eprintln!("{name} call stderr:\n{stderr}");
        return Some(stderr);
    }

    let scratch = ScratchDir::new("aria-fec-no-package");
    std::fs::write(scratch.join("config.json"), r#"{"daemon":{}}"#).unwrap();
    let stub = scratch.join("mootai");
    std::fs::write(&stub, "#!/bin/sh\nexit 1\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&stub, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let child = model_runtime_kit::mootai_child::MootAIChild::new(
        &stub,
        vec!["serve".into()],
        model_runtime_kit::mootai_child::MootAIChildLimits::new(0, 0),
        None,
    ).unwrap();
    aria_mcp::process_model_runtime::set_mootai_child(child);

    let registry = EstateRegistry::new_inmemory();
    let (coord, handle) = (registry.coord, registry.default.handle);
    coord.lock().unwrap().provision_preference(
        &handle, EstatePreferenceKey::FactExtraction, master, 0,
    ).unwrap();
    eprintln!("{BEGIN}");
    assert!(aria_mcp::build_fact_extraction_cycle(&coord, handle, Some(scratch.path()), None).is_none());
    assert!(aria_mcp::runtime::build_fact_extraction_cycle(&coord, handle, Some(scratch.path()), None).is_none());
    assert!(aria_mcp::dream_runner::pay_model_batches(&coord, &handle, Some(scratch.path()), None).is_ok());
    eprintln!("{END}");
    let coord = coord.lock().unwrap();
    assert!(coord.registered_fact_extractor(&handle).is_none());
    assert_eq!(coord.duty_debt_at(&handle, DutyKind::FactExtraction, 1_700_000_000_000).unwrap(), 0);
    None
}

#[test]
fn fact_extraction_without_package_is_silent_while_off() {
    if let Some(stderr) = extraction_without_package(EstatePreferenceValue::Off) {
        assert!(stderr.trim().is_empty(), "unexpected stderr while Off:\n{stderr}");
    }
}

#[test]
fn fact_extraction_without_package_starts_and_dreams_without_a_fault_while_on() {
    if let Some(stderr) = extraction_without_package(EstatePreferenceValue::On) {
        assert_eq!(stderr.lines().count(), 2, "one signal 14 notice from each start and dream builder while On:\n{stderr}");
        assert!(stderr.lines().all(|line| line.contains("no extractor is available, so signal 14 is inactive")
            && !["failed", "fatal", "panic", "error", "fault"].iter().any(|word| line.to_lowercase().contains(word))),
            "unexpected diagnostic:\n{stderr}");
    }
}
