// codechi:test rit
use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};

use aria_mcp::dream_runner::{pay_model_batches, DreamDutyRefusal, DreamRunError};
use aria_mcp::runtime::{activate_and_build_extraction_cycle, FactExtractionCycleError, TypedFactExtractionCycle};
use fact_extraction_kit::contract::FactExtractor;
use genius_locus_kit::brain::duty_queue::DutyKind;
use genius_locus_kit::{EstatePreferenceKey, EstatePreferenceValue, GeniusLocusKitError};
use queuekit::QueueBackend;
use substrate_types::hlc::HLCGenerator;

use crate::dream_refusal_support::{open_estate, open_filed_estate, StubExtractor, NOW};

/// The instant, in epoch milliseconds, of this file's duty-debt reads. The
/// first census read seeds its audit cursor just before its instant, so the
/// reads sit before every write the test makes (the fixture's captures and
/// the passes' own stamps); a cursor ahead of a later write would hide it.
const DEBT_READ_AT_MS: i64 = 1_700_000_000_000;

/// Rust twin of Swift DreamPayModelBatchesRefusalTests.refusedStampPassesUp.
#[test]
fn dream_refusal_model_batches() {
    let cases = [
        ("fact extraction stamp refused", "stub-model", false, true,
            Err(DreamRunError::DutyRefused(DreamDutyRefusal { kind: DutyKind::FactExtraction, error: GeniusLocusKitError::CounterExhausted }))),
        ("extractor inference fails", "stub-model", true, false, Ok(())),
        ("extractor activation fails", "modèle", false, false, Ok(())),
    ];
    let mut failed = Vec::new();
    for (name, model_id, fail_inference, refused, expected) in cases {
        if std::panic::catch_unwind(|| {
            let (dir, registry, queue) = open_estate();
            let handle = registry.default.handle;
            let calls = Arc::new(AtomicUsize::new(0));
            let seed: Arc<dyn FactExtractor> = Arc::new(StubExtractor::new("stub-model", false, Arc::clone(&calls)));
            {
                let mut coord = registry.coord.lock().unwrap();
                coord.provision_preference(&handle, EstatePreferenceKey::FactExtraction, EstatePreferenceValue::On, 0).unwrap();
                coord.permit_fact_extraction_for_testing(&handle, NOW).unwrap();
                coord.activate_fact_extractor(seed, "stub-provider:stub-model:stub-v1", &handle).unwrap();
                assert!(coord.fact_extraction_work_status(&handle, NOW).unwrap().runnable > 0, "{name}: runnable extraction debt");
                if refused {
                    coord.set_dreaming_hlc_for_testing(&handle, HLCGenerator::with_state(1, i64::MAX, i32::MAX));
                }
            }
            let extractor: Arc<dyn FactExtractor> = Arc::new(StubExtractor::new(model_id, fail_inference, Arc::clone(&calls)));
            let cycle = activate_and_build_extraction_cycle(extractor, &registry.coord, handle).unwrap();
            if model_id == "modèle" {
                assert!(matches!(cycle(), Err(FactExtractionCycleError::Failed(_))), "{name}: fixture must fail activation");
            }
            assert_eq!(pay_model_batches(&registry.coord, &handle, Some(dir.path()), Some(cycle)), expected, "{name}");
            if refused {
                assert_eq!(queue.pending_count_for_stream(&DutyKind::FactExtraction.stream_id()).unwrap(), 0, "{name}: no pending extraction job");
            }
            if fail_inference {
                assert!(calls.load(Ordering::SeqCst) > 0, "{name}: extractor must be called");
            }
        }).is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

/// Matches Swift DreamCommand+FactExtractionBatch.swift:37 for a closed estate.
#[test]
fn fact_cycle_closed_estate_step() {
    let (_dir, registry, _queue) = open_estate();
    let handle = registry.default.handle;
    let cycle = activate_and_build_extraction_cycle(
        Arc::new(StubExtractor::new("stub-model", false, Arc::new(AtomicUsize::new(0)))),
        &registry.coord,
        handle,
    ).unwrap();
    registry.coord.lock().unwrap().close(&handle).unwrap();
    assert_eq!(cycle(), Err(FactExtractionCycleError::EstateNotOpen {
        estate_uuid: handle.estate_uuid,
        step: "fact extraction cycle",
    }));
}

#[test]
fn dream_model_batches_propagates_closed_fact_cycle() {
    let (_dir, registry, _queue) = open_estate();
    let estate_uuid = [1; 16];
    let cycle: TypedFactExtractionCycle = Arc::new(move || {
        Err(FactExtractionCycleError::EstateNotOpen { estate_uuid, step: "fact extraction cycle" })
    });
    assert_eq!(
        pay_model_batches(&registry.coord, &registry.default.handle, None, Some(cycle)),
        Err(DreamRunError::EstateNotOpen { estate_uuid: [1; 16], step: "fact extraction cycle" }),
    );
}

/// Lattice activation failures pass up from the model-batch path.
#[cfg(all(unix, feature = "native-classifier"))]
#[test]
fn dream_refusal_model_batches_lattice_activation() {
    if crate::reexec::run_in_child() { return; }
    let (dir, registry, _) = open_estate();
    aria_mcp::runtime::mootai_install_test_support::write_lattice_config(dir.path());
    let config_path = dir.join("config.json");
    let mut config: serde_json::Value = serde_json::from_slice(&std::fs::read(&config_path).unwrap()).unwrap();
    config["fdc_scoring"]["policy_revision"] = serde_json::json!("révision");
    std::fs::write(config_path, serde_json::to_vec(&config).unwrap()).unwrap();
    assert!(aria_mcp::child_launch_test_seams::lattice_scorer_build(dir.path()).is_some(), "builder accepts the config");
    assert!(matches!(pay_model_batches(&registry.coord, &registry.default.handle, Some(dir.path()), None),
        Err(DreamRunError::LatticeScorerActivation(_))));
}

/// A closed estate is met at the fact-extraction preference read, which every
/// model pass makes first (Swift DreamCommand+PayModelBatches.swift:36-41), so
/// the run ends with that step even with no fact cycle and a lattice scorer
/// configured.
#[cfg(all(unix, feature = "native-classifier"))]
#[test]
fn dream_model_batches_closed_estate_stops_at_preference_read() {
    if crate::reexec::run_in_child() { return; }
    let (dir, registry, _) = open_estate();
    let handle = registry.default.handle;
    aria_mcp::runtime::mootai_install_test_support::write_lattice_config(dir.path());
    registry.coord.lock().unwrap().close(&handle).unwrap();
    assert_eq!(pay_model_batches(&registry.coord, &handle, Some(dir.path()), None),
        Err(DreamRunError::EstateNotOpen { estate_uuid: handle.estate_uuid, step: "fact-extraction preference read" }));
}

#[cfg(all(unix, feature = "native-classifier"))]
#[test]
fn dream_refusal_model_batches_lattice_duty() {
    use aria_mcp::runtime::mootai_install_test_support::{assert_installed_sibling_child, scenario_root, write_lattice_config};

    let Some(root) = scenario_root("pay_model_batches_refusal_tests::dream_refusal_model_batches_lattice_duty") else { return; };
    let (dir, registry) = open_filed_estate();
    let handle = registry.default.handle;
    write_lattice_config(dir.path());
    assert_eq!(aria_mcp::runtime::activate_lattice_scorer_from_settings(&registry.coord, &handle, Some(dir.path())), Ok(true));
    assert!(registry.coord.lock().unwrap().duty_debt_at(&handle, DutyKind::LatticeScore, DEBT_READ_AT_MS).unwrap() > 0,
        "the configured estate owes lattice scoring");
    let result = pay_model_batches(&registry.coord, &handle, Some(dir.path()), None);
    assert!(matches!(result, Err(DreamRunError::LatticeDuty(_))), "{result:?}");
    assert!(result.unwrap_err().to_string().contains("lattice batch"));
    assert!(root.join("mootai.launches").exists(), "the lattice batch launched mootai");
    assert_installed_sibling_child(&root);
}

/// A refused fact stamp stops the model pass before lattice payment.
#[cfg(all(unix, feature = "native-classifier"))]
#[test]
fn dream_refusal_model_batches_fact_before_lattice() {
    if crate::reexec::run_in_child() { return; }
    let (dir, registry, queue) = open_estate();
    let handle = registry.default.handle;
    aria_mcp::runtime::mootai_install_test_support::write_lattice_config(dir.path());
    assert_eq!(aria_mcp::runtime::activate_lattice_scorer_from_settings(&registry.coord, &handle, Some(dir.path())), Ok(true));
    let extractor: Arc<dyn FactExtractor> = Arc::new(StubExtractor::new("stub-model", false, Arc::new(AtomicUsize::new(0))));
    let lattice_debt = {
        let mut coord = registry.coord.lock().unwrap();
        coord.provision_preference(&handle, EstatePreferenceKey::FactExtraction, EstatePreferenceValue::On, 0).unwrap();
        coord.permit_fact_extraction_for_testing(&handle, NOW).unwrap();
        coord.activate_fact_extractor(Arc::clone(&extractor), "stub-provider:stub-model:stub-v1", &handle).unwrap();
        assert!(coord.fact_extraction_work_status(&handle, NOW).unwrap().runnable > 0, "runnable extraction debt");
        let debt = coord.duty_debt_at(&handle, DutyKind::LatticeScore, DEBT_READ_AT_MS).unwrap();
        assert!(debt > 0, "lattice scoring is owed");
        coord.set_dreaming_hlc_for_testing(&handle, HLCGenerator::with_state(1, i64::MAX, i32::MAX));
        debt
    };
    let cycle = activate_and_build_extraction_cycle(extractor, &registry.coord, handle).unwrap();
    assert_eq!(pay_model_batches(&registry.coord, &handle, Some(dir.path()), Some(cycle)),
        Err(DreamRunError::DutyRefused(DreamDutyRefusal { kind: DutyKind::FactExtraction, error: GeniusLocusKitError::CounterExhausted })));
    assert_eq!(registry.coord.lock().unwrap().duty_debt_at(&handle, DutyKind::LatticeScore, DEBT_READ_AT_MS).unwrap(), lattice_debt);
    assert_eq!(queue.pending_count_for_stream(&DutyKind::FactExtraction.stream_id()).unwrap(), 0);
}

/// A closed estate seen by the fact batch ends the model pass before the
/// lattice batch, even with a lattice scorer active and lattice debt owed.
///
/// It runs in a fresh copy of the test executable beside a fixture `mootai`:
/// the lattice builder resolves `mootai` beside `current_exe`, and the mootai
/// child slot is process-wide and first-wins, so only a fresh copy makes a
/// lattice launch show as `mootai.launches` in that folder.
#[cfg(all(unix, feature = "native-classifier"))]
#[test]
fn dream_model_batches_closed_fact_skips_lattice() {
    use aria_mcp::runtime::mootai_install_test_support::{write_lattice_config, write_mootai_fixture};
    const NAME: &str = "pay_model_batches_refusal_tests::dream_model_batches_closed_fact_skips_lattice";

    if std::env::var("ARIA_MOOTAI_INSTALL_SCENARIO").as_deref() == Ok(NAME) {
        let root = std::path::PathBuf::from(std::env::var("ARIA_MOOTAI_INSTALL_ROOT").unwrap());
        let (dir, registry, _queue) = open_estate();
        let handle = registry.default.handle;
        write_lattice_config(dir.path());
        assert_eq!(aria_mcp::runtime::activate_lattice_scorer_from_settings(&registry.coord, &handle, Some(dir.path())), Ok(true));
        assert!(registry.coord.lock().unwrap().duty_debt_at(&handle, DutyKind::LatticeScore, DEBT_READ_AT_MS).unwrap() > 0,
            "a lattice batch would have work and launch mootai");
        let cycle: TypedFactExtractionCycle = Arc::new(|| Err(FactExtractionCycleError::EstateNotOpen { estate_uuid: [1; 16], step: "fact extraction cycle" }));
        assert_eq!(pay_model_batches(&registry.coord, &handle, Some(dir.path()), Some(cycle)),
            Err(DreamRunError::EstateNotOpen { estate_uuid: [1; 16], step: "fact extraction cycle" }));
        assert!(!root.join("mootai.launches").exists(), "the lattice batch launched mootai");
        return;
    }

    let scratch = aria_mcp::child_launch_test_seams::ScratchDir::new("dream-closed-fact-lattice");
    std::fs::create_dir(scratch.path()).unwrap();
    let root = scratch.canonical();
    let executable = root.join("aria-install-tests");
    std::fs::copy(std::env::current_exe().unwrap(), &executable).unwrap();
    write_mootai_fixture(&root);
    let output = aria_mcp::build_serial::test_process::run_test_child(std::process::Command::new(&executable)
        .args(["--exact", NAME, "--nocapture", "--include-ignored", "--test-threads=1"])
        .env("ARIA_MOOTAI_INSTALL_SCENARIO", NAME)
        .env("ARIA_MOOTAI_INSTALL_ROOT", &root));
    assert!(output.lines().any(|line| line.starts_with("test result: ok. 1 passed; 0 failed;")), "{output}");
    assert!(!root.join("mootai.launches").exists(), "the lattice batch launched mootai: {output}");
}
