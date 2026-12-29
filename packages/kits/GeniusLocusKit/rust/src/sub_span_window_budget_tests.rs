// codechi:test rit
use corpus_kit::SubSpanBudget;

#[test]
fn sub_span_budget_defaults_and_is_per_coordinator() {
    let coordinator = crate::EstateCoordinator::new();
    assert_eq!(coordinator.sub_span_budget(), SubSpanBudget { max_record_bytes: 16_384, max_windows: 1_024 });
    coordinator.set_sub_span_window_budget_for_tests(2);
    assert_eq!(coordinator.sub_span_budget(), SubSpanBudget { max_record_bytes: 16_384, max_windows: 2 });
    assert_eq!(crate::EstateCoordinator::new().sub_span_budget().max_windows, 1_024);
}
