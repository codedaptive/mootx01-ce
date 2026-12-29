// codechi:test zut
use std::time::Duration;

use super::support::run_script_with;
use genius_locus_kit::brain::duty_queue::DutyKind;

#[test]
fn settle_retry_timing_and_duty_backoff() {
    let rows: &[(&str, bool, &[(usize, i64)], &[(i64, bool)], i64, &[u64])] = &[
        ("retry due at fresh read", true, &[(2, 31_000)], &[(0, false), (0, true)], 1, &[]),
        ("retry ahead", true, &[], &[(0, false), (0, true)], 1, &[31]),
        ("cycle batch fails", false, &[], &[(0, false), (0, false), (0, false), (0, false)], 0, &[31]),
    ];
    let mut failed = Vec::new();
    for &(name, seed_retry, jumps, steps, expected, expected_sleeps) in rows {
        if std::panic::catch_unwind(|| {
            let (result, sleeps, _, _, _) = run_script_with(steps, jumps, 1, false, None, seed_retry);
            assert_eq!(result, Ok(expected), "{name}");
            assert_eq!(sleeps.iter().map(Duration::as_secs).collect::<Vec<_>>(), expected_sleeps, "{name}");
        }).is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn retry_wait_follows_exhausted_lease_waits() {
    let (result, sleeps, _, _, _) = run_script_with(
        &[(0, false), (0, false), (0, false)], &[], 2, false, Some(0), true,
    );
    assert_eq!(result, Ok(0));
    assert_eq!(sleeps.iter().map(Duration::as_secs).collect::<Vec<_>>(), [16, 16, 16, 16, 57]);
}

#[test]
fn fact_publication_bumps_change_counter_once() {
    let (result, _, coord, handle, reads) = run_script_with(&[(0, true)], &[], 1, true, None, false);
    assert_eq!(result, Ok(1));
    let guard = coord.lock().unwrap();
    assert_eq!(guard.recall_kg_facts(&handle).unwrap().len(), 1);
    assert_eq!(
        guard.meta(&handle, genius_locus_kit::brain::calm_schedule::FACT_CHANGE_COUNTER_KEY).unwrap().as_deref(),
        Some("1"),
    );
    assert_eq!(reads, 1);
}

#[test]
fn settle_reenqueues_until_all_sources_are_paid() {
    let (result, _, coord, handle, _) = run_script_with(
        &[(0, true), (0, true), (0, true)], &[], 3, false, Some(1), false,
    );
    assert_eq!(result, Ok(3));
    assert_eq!(
        coord.lock().unwrap().duty_debt_at(&handle, DutyKind::FactExtraction, 1_700_000_000_000).unwrap(),
        0,
    );
}
