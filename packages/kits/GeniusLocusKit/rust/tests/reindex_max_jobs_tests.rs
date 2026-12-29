// codechi:test zit
use genius_locus_kit::EstateCoordinator;

#[test]
fn reindex_max_jobs_defaults_and_is_per_coordinator() {
    let coordinator = EstateCoordinator::new();
    assert_eq!(coordinator.reindex_max_jobs(), 10_000);
    coordinator.set_reindex_max_jobs_for_tests(2);
    assert_eq!(coordinator.reindex_max_jobs(), 2);
    assert_eq!(EstateCoordinator::new().reindex_max_jobs(), 10_000);
}
