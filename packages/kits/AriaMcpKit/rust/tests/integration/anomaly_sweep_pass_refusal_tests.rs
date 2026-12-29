// codechi:test rit
use aria_mcp::estate_host::anomaly_sweep_pass;
use genius_locus_kit::brain::duty_queue::{DutyKind, DutyLimits};
use genius_locus_kit::GeniusLocusKitError;
use queuekit::QueueBackend;
use substrate_types::hlc::HLCGenerator;

use crate::dream_refusal_support::open_estate;

/// The instant, in epoch milliseconds, of this file's duty-debt reads. The
/// first census read seeds its audit cursor just before its instant, so the
/// reads sit before every write the test makes (the fixture's captures and
/// the passes' own stamps); a cursor ahead of a later write would hide it.
const DEBT_READ_AT_MS: i64 = 1_700_000_000_000;

#[test]
fn dream_refusal_pass() {
    let cases = [
        ("carry-forward refused", Some(i32::MAX - 1), Err(GeniusLocusKitError::CounterExhausted), 0),
        ("fresh clock", None, Ok(()), 1),
    ];
    let mut failed = Vec::new();
    for (name, logical, expected, pending) in cases {
        if std::panic::catch_unwind(|| {
            let (_dir, registry, queue) = open_estate();
            let handle = registry.default.handle;
            let before = {
                let mut coord = registry.coord.lock().unwrap();
                coord.configure_duty_limits(&handle, DutyLimits { anomaly_sweep_chests: 1, ..DutyLimits::default() });
                let before = coord.duty_debt_at(&handle, DutyKind::AnomalySweep, DEBT_READ_AT_MS).unwrap();
                assert!(before >= 2, "{name}: at least two containers owe scoring");
                let clock = match logical {
                    Some(value) => HLCGenerator::with_state(1, i64::MAX, value),
                    None => HLCGenerator::new(1),
                };
                coord.set_dreaming_hlc_for_testing(&handle, clock);
                before
            };
            assert_eq!(anomaly_sweep_pass(&registry.coord, &handle, &mut None), expected, "{name}: pass");
            assert_eq!(registry.coord.lock().unwrap().duty_debt_at(&handle, DutyKind::AnomalySweep, DEBT_READ_AT_MS).unwrap(), before - 1, "{name}: one container paid");
            assert_eq!(queue.pending_count_for_stream(&DutyKind::AnomalySweep.stream_id()).unwrap(), pending, "{name}: carried-forward jobs");
        }).is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn anomaly_sweep_pass_empty_claim() {
    let cases = [
        ("open, nothing owed", false, false),
        ("closed, refused at enqueue", true, false),
        ("open, gate busy", false, true),
    ];
    let mut failed = Vec::new();
    for (name, close, busy) in cases {
        if std::panic::catch_unwind(|| {
            let (_dir, registry, queue) = open_estate();
            let handle = registry.default.handle;
            registry.coord.lock().unwrap()
                .configure_duty_limits(&handle, DutyLimits { anomaly_sweep_chests: 500, ..DutyLimits::default() });
            assert_eq!(anomaly_sweep_pass(&registry.coord, &handle, &mut None), Ok(()), "{name}: settling pass");
            let debt = registry.coord.lock().unwrap().duty_debt_at(&handle, DutyKind::AnomalySweep, DEBT_READ_AT_MS).unwrap();
            assert_eq!(debt, 0, "{name}: settled");
            assert_eq!(queue.pending_count_for_stream(&DutyKind::AnomalySweep.stream_id()).unwrap(), 0, "{name}: no queued job");
            if close {
                registry.coord.lock().unwrap().close(&handle).unwrap();
            }
            let gate = registry.coord.lock().unwrap().foreground_gate();
            let _ticket = busy.then(|| gate.enter());
            let mut last_remaining = None;
            let result = anomaly_sweep_pass(&registry.coord, &handle, &mut last_remaining);
            if close {
                assert!(matches!(result, Err(GeniusLocusKitError::EstateNotOpen { .. })), "{name}: {result:?}");
                assert_eq!(last_remaining, None, "{name}: last_remaining");
            } else {
                assert_eq!(result, Ok(()), "{name}: pass");
                assert_eq!(last_remaining, Some(debt), "{name}: last_remaining");
            }
        }).is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
