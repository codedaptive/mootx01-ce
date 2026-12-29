// codechi:test rit
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, UNIX_EPOCH};

use aria_mcp::estate_host::{fail_closed_runtime_signals, FactExtractionResolveLatch};
use aria_mcp::estate_registry::EstateRegistry;
use genius_locus_kit::brain::signals::FactExtractionSignal;
use genius_locus_kit::{EstatePreferenceKey, EstatePreferenceValue};
use neuron_kit::autonomic_governor::AutonomicGovernor;
use std::process::Command;

use crate::scratch::ScratchDir;

#[derive(Clone, Copy)]
enum Event { Enabled(usize), Disabled, Register, FailClosed }

#[test]
fn fact_extraction_notice_once_per_unregistered_entry() {
    use Event::*;
    let cases: &[(&str, bool, bool, bool, &[Event], usize, usize)] = &[
        ("off start, repeated enabled ticks", false, false, false, &[Enabled(5)], 1, 1),
        ("disable then re-enable", false, false, false, &[Enabled(5), Disabled, Enabled(5)], 2, 2),
        ("registration then fail closed", false, false, false,
            &[Enabled(5), Register, Enabled(1), FailClosed, Enabled(5)], 2, 2),
        ("on start already resolved without a cycle", true, false, false, &[Enabled(5)], 0, 0),
        ("on start cycle set, no registration, factory yields nothing", true, true, false, &[Enabled(5)], 1, 1),
        ("on start registered default signals", true, true, true, &[Enabled(5)], 0, 0),
    ];
    let thread = std::thread::current();
    let name = thread.name().unwrap();
    const CHILD: &str = "ARIA_FACT_RESOLVE_LATCH_CHILD";
    if std::env::var(CHILD).as_deref() != Ok(name) {
        let output = aria_mcp::build_serial::test_process::run_test_child(
            Command::new(std::env::current_exe().unwrap())
                .args(["--exact", name, "--nocapture", "--test-threads=1"])
                .env(CHILD, name),
        );
        for (description, _, _, registered, _, notices, _) in cases {
            let begin = format!("--- BEGIN {description} ---");
            let end = format!("--- END {description} ---");
            let (_, rest) = output.split_once(&begin).unwrap_or_else(|| panic!("{description}: missing begin"));
            let (stderr, _) = rest.split_once(&end).unwrap_or_else(|| panic!("{description}: missing end"));
            assert_eq!(stderr.lines().filter(|line| line.contains(
                "no extractor is available, so signal 14 is inactive")).count(), *notices,
                "{description}: notice count; stderr: {stderr}");
            if *registered {
                assert!(stderr.trim().is_empty(), "{description}: unexpected stderr: {stderr}");
            }
        }
        return;
    }

    let scratch = ScratchDir::new("aria-fact-resolve-latch");
    std::fs::create_dir_all(scratch.path()).unwrap();
    std::fs::write(scratch.join("config.json"), r#"{"daemon":{}}"#).unwrap();
    let stub = scratch.join("mootai");
    std::fs::write(&stub, "#!/bin/sh\nexit 1\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&stub, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let child = model_runtime_kit::mootai_child::MootAIChild::new(
        &stub, vec!["serve".into()], model_runtime_kit::mootai_child::MootAIChildLimits::new(0, 0), None,
    ).unwrap();
    aria_mcp::process_model_runtime::set_mootai_child(child);

    for (description, start_on, cycle_built, start_registered, events, _, expected_calls) in cases {
        let registry = EstateRegistry::new_inmemory();
        let (coord, handle) = (registry.coord, registry.default.handle);
        coord.lock().unwrap().provision_preference(
            &handle, EstatePreferenceKey::FactExtraction, EstatePreferenceValue::On, 0,
        ).unwrap();
        let mut governor = AutonomicGovernor::new_for_testing_with_pool(
            Arc::clone(&coord), handle, 300_000, None, 0,
            scratch.join("pool"), scratch.join("WordClassTable.json"),
        );
        let now = UNIX_EPOCH + Duration::from_secs(1);
        let signal = FactExtractionSignal::SIGNAL_NAME;
        let mut ids = HashMap::new();
        if *start_registered {
            let id = governor.register_standing_signal(FactExtractionSignal::spec(Arc::new(|| Ok(0))), now);
            ids.insert(signal.to_string(), id);
        }
        let start_id = ids.get(signal).cloned();
        let mut latch = FactExtractionResolveLatch::new(*start_on, *cycle_built, *start_registered);
        let mut calls = 0;
        eprintln!("--- BEGIN {description} ---");
        for event in *events {
            match event {
                Enabled(_) | Disabled => {
                    let (enabled, count) = match event { Enabled(n) => (true, *n), _ => (false, 1) };
                    for _ in 0..count {
                        latch.reconcile(&mut governor, &mut ids, enabled, now, || {
                            calls += 1;
                            aria_mcp::build_fact_extraction_cycle(&coord, handle, Some(scratch.path()), None)
                                .map(|cycle| FactExtractionSignal::spec(Arc::new(move || cycle().map_err(|e| e.to_string()))))
                        }).unwrap_or_else(|error| panic!("{description}: reconcile failed: {error}"));
                    }
                }
                Register => {
                    let id = governor.register_standing_signal(FactExtractionSignal::spec(Arc::new(|| Ok(0))), now);
                    ids.insert(signal.to_string(), id);
                }
                FailClosed => {
                    fail_closed_runtime_signals(&mut governor, &mut ids);
                    assert!(!ids.contains_key(signal), "{description}: signal remains registered");
                }
            }
        }
        eprintln!("--- END {description} ---");
        assert_eq!(calls, *expected_calls, "{description}: rebuild calls");
        if *start_registered {
            assert!(start_id.is_some(), "{description}: missing initial signal");
            assert_eq!(ids.get(signal), start_id.as_ref(), "{description}: signal ID changed");
        }
    }
}
