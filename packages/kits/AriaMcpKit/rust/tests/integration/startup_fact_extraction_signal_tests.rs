// codechi:test rit
//! Startup Signal 14 enqueues only, as Swift's AriaResident+FactExtractionActivation.swift:80-83 does.

use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};
use std::time::{SystemTime, UNIX_EPOCH};

use aria_mcp::estate_host::startup_fact_extraction_signal;
use aria_mcp::runtime::TypedFactExtractionCycle;
use fact_extraction_kit::contract::FactExtractor;
use genius_locus_kit::brain::duty_queue::DutyKind;
use genius_locus_kit::{EstatePreferenceKey, EstatePreferenceValue};

use crate::dream_refusal_support::{open_filed_estate, StubExtractor};

#[test]
fn startup_fact_extraction_signal_gate_and_enqueue() {
    let (_dir, registry) = open_filed_estate();
    let handle = registry.default.handle;
    let now = i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()).unwrap();
    let calls = Arc::new(AtomicUsize::new(0));
    let extractor: Arc<dyn FactExtractor> = Arc::new(StubExtractor::new("stub-model", false, Arc::new(AtomicUsize::new(0))));
    {
        let mut coord = registry.coord.lock().unwrap();
        coord.provision_preference(&handle, EstatePreferenceKey::FactExtraction, EstatePreferenceValue::On, 0).unwrap();
        coord.permit_fact_extraction_for_testing(&handle, now).unwrap();
        coord.activate_fact_extractor(extractor, "stub-provider:stub-model:stub-v1", &handle).unwrap();
        assert!(coord.fact_extraction_work_status(&handle, now).unwrap().runnable > 0, "fixture must owe runnable fact work");
    }
    let cycle: TypedFactExtractionCycle = {
        let calls = Arc::clone(&calls);
        Arc::new(move || { calls.fetch_add(1, Ordering::SeqCst); Ok(1) })
    };
    let cases = [
        (false, false, false),
        (false, true, false),
        (true, false, false),
        (true, true, true),
    ];
    let mut failed = Vec::new();
    for (fact_on, has_cycle, expected) in cases {
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let signal = startup_fact_extraction_signal(&registry.coord, handle, fact_on, has_cycle.then_some(&cycle));
            assert_eq!(signal.is_some(), expected, "fact_on={fact_on}, has_cycle={has_cycle}");
            if let Some(signal) = signal {
                assert_eq!(signal(), Ok(0));
                assert_eq!(calls.load(Ordering::SeqCst), 0, "signal must not run the paying cycle");
                let coord = registry.coord.lock().unwrap();
                assert!(coord.fact_extraction_work_status(&handle, now).unwrap().runnable > 0, "work remains runnable");
                assert_eq!(coord.enqueue_duty(&handle, DutyKind::FactExtraction, now), Ok(false), "signal queued the duty");
            }
        })).is_err() {
            failed.push((fact_on, has_cycle));
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
