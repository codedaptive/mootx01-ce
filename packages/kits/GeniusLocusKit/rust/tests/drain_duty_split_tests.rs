use std::sync::{Arc, Mutex};

use genius_locus_kit::brain::duty_queue::{drain_duty_split, set_duty_step_probe, DutyKind, RetrainBasisReason};
use genius_locus_kit::coordinator::GeniusLocusKitError;
use genius_locus_kit::ForegroundGate;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::CaptureFrame;

use crate::retrain_span_parity::provision;

const NOW: i64 = 1_750_000_001_000;

#[test]
fn drain_duty_split_pays_and_reads_the_report_under_the_lock() {
    let (coord, handle) = provision();
    assert!(coord.enqueue_retrain_basis(&handle, RetrainBasisReason::CensusDebt, NOW).unwrap());
    let gate = coord.foreground_gate();
    let coord = Mutex::new(coord);
    for (case, expected) in [("queued job is paid", (1, 1)), ("empty queue settles", (0, 0))] {
        let (report, seen) = drain_duty_split(&coord, &gate, &handle, DutyKind::RetrainBasis, NOW, |coord, report| {
            assert!(coord.estate_for(&handle).is_ok(), "{case}");
            report.jobs_run
        }).unwrap().unwrap();
        assert_eq!((report.jobs_run, report.units_paid), expected, "{case}");
        assert_eq!(seen, expected.0, "{case}");
    }
}

#[test]
fn drain_duty_split_refuses_a_closed_estate() {
    for (case, closes_mid_run) in [("closed before the claim", false), ("closed during the run", true)] {
        let (mut coord, handle) = provision();
        assert!(coord.enqueue_duty(&handle, DutyKind::FactsBackfill, NOW).unwrap(), "{case}");
        if !closes_mid_run {
            coord.close(&handle).unwrap();
        }
        let gate = coord.foreground_gate();
        let coord = Arc::new(Mutex::new(coord));
        let ran = Arc::new(Mutex::new(false));
        let (host, probed) = (Arc::clone(&coord), Arc::clone(&ran));
        set_duty_step_probe(Some(Box::new(move || {
            *probed.lock().unwrap() = true;
            host.try_lock().expect("the run holds no coordinator lock").close(&handle).unwrap();
        })));
        let mut after_ran = false;
        let drained = drain_duty_split(&coord, &gate, &handle, DutyKind::FactsBackfill, NOW, |_, _| after_ran = true);
        set_duty_step_probe(None);
        assert_eq!(drained, Some(Err(GeniusLocusKitError::EstateNotOpen { estate_uuid: handle.estate_uuid })), "{case}");
        assert_eq!(*ran.lock().unwrap(), closes_mid_run, "{case}");
        assert!(!after_ran, "{case}");
    }
}

#[test]
fn drain_duty_split_uses_the_callers_gate_and_recovers_poison() {
    let mut failed = Vec::new();
    for (case, coordinator_gate, busy, poison, expected) in [
        ("coordinator gate held: no claim", true, true, "never", (0, 0, false, false)),
        ("caller gate held: claims then gives way", false, true, "never", (1, 0, false, false)),
        ("open gate pays", false, false, "never", (1, 1, true, true)),
        ("poisoned before claim", false, false, "before claim", (1, 1, true, true)),
        ("poisoned during run", false, false, "during run", (1, 1, true, true)),
    ] {
        let outcome = std::panic::catch_unwind(|| {
            let (coord, handle) = provision();
            let frame = CaptureFrame::new("Sanjay loves painting in Brazil and runs marathons in Rio.",
                CaptureChannel::Typed, "backfill", LatticeAnchor::udc("000"), "duty-gate", "test-model-v1");
            let drawer = coord.capture(&handle, frame, NOW - 2).unwrap();
            coord.estate_for(&handle).unwrap().set_ssc_facts_at(&drawer.id, None, NOW - 1).unwrap();
            assert!(coord.enqueue_duty(&handle, DutyKind::FactsBackfill, NOW).unwrap(), "{case}");
            let gate = if coordinator_gate { coord.foreground_gate() } else { ForegroundGate::default() };
            let coord = Arc::new(Mutex::new(coord));
            if poison != "never" {
                let host = Arc::clone(&coord);
                let poison_lock = move || {
                    let host = Arc::clone(&host);
                    assert!(std::thread::spawn(move || {
                        let _guard = host.lock().unwrap();
                        panic!("poison coordinator");
                    }).join().is_err(), "{case}");
                };
                if poison == "before claim" {
                    poison_lock();
                } else {
                    set_duty_step_probe(Some(Box::new(poison_lock)));
                }
            }
            let _ticket = busy.then(|| gate.enter());
            let result = drain_duty_split(&coord, &gate, &handle, DutyKind::FactsBackfill, NOW, |coord, _| {
                coord.estate_for(&handle).unwrap().drawer_by_id(&drawer.id).unwrap().unwrap().ssc_facts.is_some()
            });
            assert_eq!(coord.is_poisoned(), poison != "never", "{case}");
            assert_eq!(result.as_ref().map(|r| r.as_ref().map(|(report, has_facts)|
                (report.jobs_run, report.units_paid, report.made_progress, *has_facts))), Some(Ok(expected)), "{case}");
            assert!(!result.unwrap().unwrap().0.lease_held, "{case}");
        });
        set_duty_step_probe(None);
        if outcome.is_err() {
            failed.push(case);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
