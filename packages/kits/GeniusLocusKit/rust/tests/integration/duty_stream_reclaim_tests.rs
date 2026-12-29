use genius_locus_kit::brain::duty_queue::{DutyKind, RetrainBasisReason};
use queuekit::{DrainLease, QueueBackend};

use crate::duty_stream_support::{claimed, corpus, grow_corpus, open, queue, wall_now_ms, KIND, NOW};

#[test]
fn reclaim_at_mount_dead_holder() {
    let mut failures = Vec::new();
    for stale in [false, true] {
        let result = std::panic::catch_unwind(|| {
            let scratch = crate::scratch::ScratchDir::new("duty-dead");
            let path = scratch.file("estate.sqlite");
            let sibling = claimed(&path);
            if stale {
                let lease = DrainLease::new(sibling.parent().unwrap(), "duty-claim-retrain-basis", "foreign-stale".into());
                assert!(lease.try_acquire(queuekit::wall_now_secs() - 3600.0));
            }
            let (mut coord, handle, storage) = open(&path);
            // Force the lazy duty queue mount without claiming the retrain job.
            coord.claim_duty_jobs(&handle, DutyKind::SpanEncode, NOW).unwrap();
            let (q, _) = queue(storage.as_ref());
            assert_eq!(q.in_flight_count_for_stream(&KIND.stream_id()).unwrap(), 0, "stale={stale}");
            assert_eq!(coord.drain_duty(&handle, KIND, NOW).unwrap().jobs_run, 1, "stale={stale}");
        });
        if result.is_err() { failures.push(stale); }
    }
    assert!(failures.is_empty(), "dead-holder rows failed: {failures:?}");
}

#[test]
fn reclaim_at_mount_live_holder() {
    let scratch = crate::scratch::ScratchDir::new("duty-live");
    let path = scratch.file("estate.sqlite");
    let sibling = claimed(&path);
    let lease = DrainLease::new(sibling.parent().unwrap(), "duty-claim-retrain-basis", format!("pid-{}-live-claimer", std::process::id()));
    assert!(lease.try_acquire(queuekit::wall_now_secs()));
    let (mut coord, handle, storage) = open(&path);
    // Force the lazy duty queue mount without claiming the retrain job.
    coord.claim_duty_jobs(&handle, DutyKind::SpanEncode, NOW).unwrap();
    let (q, _) = queue(storage.as_ref());
    assert_eq!(q.in_flight_count_for_stream(&KIND.stream_id()).unwrap(), 1);
    let report = coord.drain_duty(&handle, KIND, NOW).unwrap();
    assert_eq!(report.jobs_run, 0);
    assert!(report.lease_held);
    lease.release();
}

#[test]
fn resident_list_runs_owed_retrain() {
    let mut failures = Vec::new();
    for (case, owed) in [
        ("owed", true),
        ("not_owed", false),
        ("owed_again_after_growth", true),
        ("direct_retrain_settles_census", true),
        ("retrain_before_first_census_read", true),
    ] {
        let result = std::panic::catch_unwind(|| {
            let scratch = crate::scratch::ScratchDir::new("duty-resident");
            let (mut coord, handle, storage) = open(&scratch.file("estate.sqlite"));
            if owed { corpus(&mut coord, &handle, 8); }
            assert_eq!(coord.basis_retrain_owed(&handle).unwrap(), owed, "{case}");
            if case == "retrain_before_first_census_read" {
                assert!(coord.reindex_corpus(&handle, NOW).unwrap(), "{case}");
                grow_corpus(&coord, &handle, 30);
                assert!(coord.basis_retrain_owed(&handle).unwrap(), "{case}");
                assert_eq!(coord.duty_debt_at(&handle, KIND, wall_now_ms()).unwrap(), 1, "{case}");
                coord.enqueue_owed_duties(&handle, NOW).unwrap();
                let (q, _) = queue(storage.as_ref());
                assert_eq!(q.pending_count_for_stream(&KIND.stream_id()).unwrap(), 1, "{case}");
                return;
            }
            if case == "direct_retrain_settles_census" {
                assert_eq!(coord.duty_debt_at(&handle, KIND, wall_now_ms()).unwrap(), 1, "{case}");
                assert!(coord.reindex_corpus(&handle, NOW).unwrap(), "{case}");
                assert_eq!(coord.duty_debt_at(&handle, KIND, wall_now_ms()).unwrap(), 0, "{case}");
                return;
            }
            // Force the lazy duty queue mount before observing its sibling.
            coord.claim_duty_jobs(&handle, DutyKind::SpanEncode, NOW).unwrap();
            coord.enqueue_owed_duties(&handle, NOW).unwrap();
            let (q, _) = queue(storage.as_ref());
            assert_eq!(q.pending_count_for_stream(&KIND.stream_id()).unwrap(), usize::from(owed), "{case}");
            if owed {
                let report = coord.drain_duty(&handle, KIND, NOW).unwrap();
                assert_eq!((report.jobs_run, report.units_paid), (1, 1), "{case}");
            }
            if case == "owed_again_after_growth" {
                assert_eq!(coord.duty_debt_at(&handle, KIND, wall_now_ms()).unwrap(), 0, "{case}");
                coord.enqueue_owed_duties(&handle, NOW).unwrap();
                assert_eq!(q.pending_count_for_stream(&KIND.stream_id()).unwrap(), 0, "{case}");
                grow_corpus(&coord, &handle, 30);
                assert!(coord.basis_retrain_owed(&handle).unwrap(), "{case}");
                coord.enqueue_owed_duties(&handle, NOW).unwrap();
                assert_eq!(q.pending_count_for_stream(&KIND.stream_id()).unwrap(), 1, "{case}");
            }
        });
        if result.is_err() { failures.push(case); }
    }
    assert!(failures.is_empty(), "resident rows failed: {failures:?}");
}

#[test]
fn record_retrain_outcome_settles_or_stays_owed() {
    let mut failures = Vec::new();
    for (case, outcomes, debt, grow, pending) in [
        ("completed", &[true][..], 0, false, 0),
        ("degraded", &[false][..], 1, false, 0),
        ("completed_after_degraded", &[false, true][..], 0, true, 1),
    ] {
        let result = std::panic::catch_unwind(|| {
            let scratch = crate::scratch::ScratchDir::new("duty-outcome");
            let (mut coord, handle, storage) = open(&scratch.file("estate.sqlite"));
            corpus(&mut coord, &handle, 8);
            assert_eq!(coord.duty_debt_at(&handle, KIND, wall_now_ms()).unwrap(), 1, "{case}");
            coord.claim_duty_jobs(&handle, DutyKind::SpanEncode, NOW).unwrap();
            for &completed in outcomes {
                coord.record_retrain_outcome(&handle, completed);
            }
            assert_eq!(coord.duty_debt_at(&handle, KIND, wall_now_ms()).unwrap(), debt, "{case}");
            if grow {
                grow_corpus(&coord, &handle, 30);
                assert!(coord.basis_retrain_owed(&handle).unwrap(), "{case}");
            }
            coord.enqueue_owed_duties(&handle, NOW).unwrap();
            let (q, _) = queue(storage.as_ref());
            assert_eq!(q.pending_count_for_stream(&KIND.stream_id()).unwrap(), pending, "{case}");
        });
        if result.is_err() { failures.push(case); }
    }
    assert!(failures.is_empty(), "outcome rows failed: {failures:?}");
}

#[test]
fn degraded_retrain_stays_owed() {
    let scratch = crate::scratch::ScratchDir::new("duty-degraded");
    let (mut coord, handle, storage) = open(&scratch.file("estate.sqlite"));
    corpus(&mut coord, &handle, 8);
    assert!(coord.basis_retrain_owed(&handle).unwrap());
    coord.set_retraining_budget_override(Some(corpus_kit::RetrainingBudget::new(0, usize::MAX, None)));
    assert!(coord.enqueue_retrain_basis(&handle, RetrainBasisReason::CensusDebt, NOW).unwrap());
    let report = coord.drain_duty(&handle, KIND, NOW).unwrap();
    assert_eq!((report.jobs_run, report.units_paid, report.remaining_debt), (1, 0, 1));
    coord.enqueue_owed_duties(&handle, NOW).unwrap();
    let (q, _) = queue(storage.as_ref());
    assert_eq!(q.pending_count_for_stream(&KIND.stream_id()).unwrap(), 0);
}

#[test]
fn reclaim_at_mount_first_drain_of_kind() {
    let scratch = crate::scratch::ScratchDir::new("duty-first-drain");
    let path = scratch.file("estate.sqlite");
    claimed(&path);
    let (mut coord, handle, storage) = open(&path);
    // No corpus: the retrain owes nothing, and this drain is the first call on the handle.
    let report = coord.drain_duty(&handle, KIND, NOW).unwrap();
    assert_eq!(report.remaining_debt, 0);
    let (q, _) = queue(storage.as_ref());
    assert_eq!(q.in_flight_count_for_stream(&KIND.stream_id()).unwrap(), 0);
}
