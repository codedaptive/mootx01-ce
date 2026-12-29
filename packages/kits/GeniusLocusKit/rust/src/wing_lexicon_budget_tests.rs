// codechi:test zit
#[test]
fn budget_defaults_and_is_per_coordinator() {
    let coordinator = crate::EstateCoordinator::new();
    assert_eq!(coordinator.wing_lexicon_budget(), 4_096);
    coordinator.set_wing_lexicon_budget_for_tests(8);
    assert_eq!(coordinator.wing_lexicon_budget(), 8);
    assert_eq!(crate::EstateCoordinator::new().wing_lexicon_budget(), 4_096);
}
