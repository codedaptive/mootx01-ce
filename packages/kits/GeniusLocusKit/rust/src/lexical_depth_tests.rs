// codechi:test zit
#[test]
fn lexical_depth_defaults_and_is_per_coordinator() {
    let coordinator = crate::EstateCoordinator::new();
    assert_eq!(coordinator.lexical_depth(), 1000);
    coordinator.set_lexical_depth_for_tests(7);
    assert_eq!(coordinator.lexical_depth(), 7);
    assert_eq!(crate::EstateCoordinator::new().lexical_depth(), 1000);
}
