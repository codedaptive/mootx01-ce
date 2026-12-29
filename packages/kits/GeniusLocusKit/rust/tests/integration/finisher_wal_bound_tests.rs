//! The `mootx01 drain` finisher's heavy duties each find work on a SQLite estate whose duty
//! checkpoint bound is lowered to 1,000 pages, with nothing pinning any log beforehand.
//!
//! An estate that owes every stage: one room of 501 drawers, past the chest
//! capacity (500), so the chest re-bin has work, the anomaly sweep scores the chests it
//! leaves, and the basis retrain has a basis to retrain. The sampled peak of every log under the
//! bound is measured by the validation program (`finisher_wal_peak_tests`).
//!
//! Twin of Swift `FinisherWALBoundTests.finisherDutiesEachHaveWorkUnderTheBound`.

use crate::finisher_estate::FinisherEstate;

/// The duty checkpoint bound: 1,000 pages, SQLite's default auto-checkpoint size.
const BOUND_PAGES: i64 = 1_000;

#[test]
fn finisher_duties_each_have_work_under_the_bound() {
    let mut estate = FinisherEstate::provision(501, 1, BOUND_PAGES, true);
    for (file, busy) in &estate.truncate_busy {
        assert_eq!(*busy, 0, "{}: nothing pins the log before the finisher", file.display());
    }
    let paid = estate.run_finisher();
    assert!(paid.values().all(|units| *units > 0), "every stage had work: {paid:?}");
}
