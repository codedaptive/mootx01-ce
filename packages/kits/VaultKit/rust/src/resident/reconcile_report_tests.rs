// codechi:test zut
use crate::resident::reconcile_report::ReconcileReport;

#[test]
fn default_report_has_zero_counts() {
    let report = ReconcileReport::default();
    assert_eq!(report.sync_count, 0);
    assert_eq!(report.conflicts_resolved, 0);
    assert_eq!(report.vault_deletions_blocked, 0);
}

#[test]
fn report_is_copy_clone_debug_and_equatable() {
    fn requires_traits<T: Copy + Clone + std::fmt::Debug + PartialEq + Eq>() {}
    requires_traits::<ReconcileReport>();
    let report = ReconcileReport {
        sync_count: 3,
        conflicts_resolved: 2,
        vault_deletions_blocked: 1,
    };
    let copy = report;
    assert_eq!(copy, report.clone());
    assert_ne!(report, ReconcileReport::default());
    assert!(!format!("{report:?}").is_empty());
}
