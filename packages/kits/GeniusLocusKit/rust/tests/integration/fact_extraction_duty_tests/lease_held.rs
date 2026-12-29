use std::sync::Arc;

use genius_locus_kit::brain::duty_queue::{DutyKind, DutyLimits};
use genius_locus_kit::EstateCoordinator;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use queuekit::DrainLease;

use super::support::{capture, spec, EstateDir, FakeExtractor, NOW, SOURCE};

#[test]
fn fact_extraction_drain_reports_lease_held_only_for_a_live_holder() {
    let mut wrong = Vec::new();
    for (row, batch, foreign_holder, lease_held) in [
        ("nothing preparable", 0, false, false),
        ("work lease held elsewhere", 16, true, true),
    ] {
        let dir = EstateDir::new("lease-held-duty");
        let path = dir.database();
        let store = Arc::new(SqliteDrawerStore::from_path(path.to_str().unwrap(), NOW, None, 5.0).unwrap());
        let mut coordinator = EstateCoordinator::new();
        let handle = coordinator
            .open(store.clone() as Arc<dyn DrawerStore>, OwnerCredentials::new("lease-held-duty"), 0, 100)
            .unwrap();
        genius_locus_kit::hydration::open_estate_layout(store.storage().unwrap().as_ref()).unwrap();
        coordinator.permit_fact_extraction_for_testing(&handle, NOW).unwrap();
        capture(&coordinator, &handle, SOURCE);
        coordinator
            .activate_fact_extractor(Arc::new(FakeExtractor { spec: spec(), empty: false, grounded: true }), "lease-held", &handle)
            .unwrap();
        coordinator.configure_duty_limits(&handle, DutyLimits { fact_extraction_batch: batch, ..DutyLimits::default() });
        let holder = DrainLease::new(
            path.parent().unwrap(), &DutyKind::FactExtraction.stream_id().0, "pid-1-foreign-holder".into());
        if foreign_holder {
            assert!(holder.try_acquire(queuekit::wall_now_secs()), "{row}: the foreign holder takes the work lease");
        }
        let report = coordinator.drain_duty(&handle, DutyKind::FactExtraction, NOW).unwrap();
        holder.release();
        let got = (report.jobs_run, report.remaining_debt, report.lease_held);
        if got != (0, 1, lease_held) {
            wrong.push((row, got));
        }
    }
    assert!(wrong.is_empty(), "rows reporting the wrong (jobs_run, remaining_debt, lease_held): {wrong:?}");
}
