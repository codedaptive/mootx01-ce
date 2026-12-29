// action_outcome.rs
//
// Action-outcome matrix per cookbook § 6.5.
//
// This root is over 150 lines only because of its inline tests.

mod action_outcome_cell;
mod action_outcome_cell_impl;
mod action_outcome_key;
mod action_outcome_key_impl;
mod action_outcome_matrix;
mod action_outcome_matrix_impl;
mod ord_for_action_outcome_key;
mod partial_ord_for_action_outcome_key;

pub use action_outcome_cell::ActionOutcomeCell;
pub use action_outcome_key::ActionOutcomeKey;
pub use action_outcome_matrix::ActionOutcomeMatrix;

#[cfg(test)]
use substrate_types::hlc::HLC;

#[cfg(test)]
mod tests {
    use super::*;

    fn hlc(t: i64) -> HLC { HLC { physical_time: t, logical_count: 0, node_id: 1 } }

    #[test]
    fn empty_matrix() {
        let m = ActionOutcomeMatrix::new();
        assert_eq!(m.populated_cell_count(), 0);
        assert_eq!(m.success_rate(1, 2), None);
        assert_eq!(m.observation_count(1, 2), 0);
    }

    #[test]
    fn observe_accumulates() {
        let mut m = ActionOutcomeMatrix::new();
        m.observe(3, 1, true, hlc(10));
        m.observe(3, 1, false, hlc(20));
        m.observe(3, 1, true, hlc(30));
        assert_eq!(m.observation_count(3, 1), 3);
        assert_eq!(m.success_rate(3, 1), Some(2.0_f32 / 3.0));
        assert_eq!(m.populated_cell_count(), 1);
    }

    #[test]
    fn distinct_cells() {
        let mut m = ActionOutcomeMatrix::new();
        m.observe(1, 1, true, hlc(1));
        m.observe(1, 2, true, hlc(2));
        m.observe(2, 1, true, hlc(3));
        assert_eq!(m.populated_cell_count(), 3);
    }

    #[test]
    fn wilson_is_conservative() {
        let cell = ActionOutcomeCell { success_count: 3, total_count: 3, last_update_hlc: hlc(0) };
        assert_eq!(cell.success_rate(), 1.0);
        assert!(cell.wilson_lower_bound() < cell.success_rate());
        assert!(cell.wilson_lower_bound() > 0.0);
    }

    #[test]
    fn empty_cell_zero() {
        let cell = ActionOutcomeCell::new(hlc(0));
        assert_eq!(cell.success_rate(), 0.0);
        assert_eq!(cell.wilson_lower_bound(), 0.0);
    }

    #[test]
    fn wilson_tightens_with_evidence() {
        let few = ActionOutcomeCell { success_count: 8, total_count: 10, last_update_hlc: hlc(0) };
        let many = ActionOutcomeCell { success_count: 80, total_count: 100, last_update_hlc: hlc(0) };
        assert_eq!(few.success_rate(), many.success_rate());
        assert!(many.wilson_lower_bound() > few.wilson_lower_bound());
    }

    #[test]
    fn top_actions_returns_four_tuple() {
        let mut m = ActionOutcomeMatrix::new();
        m.observe(1, 0, true, hlc(1));
        m.observe(1, 0, true, hlc(2));
        let results = m.top_actions(0, 10, 1);
        assert_eq!(results.len(), 1);
        // Destructure to confirm the shape is (u8, f32, f32, u32).
        let (act, rate, wilson_lb, count) = results[0];
        assert_eq!(act, 1);
        assert!((rate - 1.0_f32).abs() < 1e-6, "rate should be 1.0");
        assert!(wilson_lb < rate, "Wilson LB must be < rate for finite n");
        assert_eq!(count, 2);
    }

    #[test]
    fn top_actions_result_non_increasing_in_wilson_lb() {
        // Three actions with identical raw rate (1.0) but different
        // evidence depth — Wilson LB order must equal returned order.
        let mut m = ActionOutcomeMatrix::new();
        m.observe(10, 3, true, hlc(1));                                    // 1/1
        for i in 0..5  { m.observe(11, 3, true, hlc(10 + i as i64)); }    // 5/5
        for i in 0..20 { m.observe(12, 3, true, hlc(20 + i as i64)); }    // 20/20
        let results = m.top_actions(3, 10, 1);
        assert_eq!(results.len(), 3);
        for i in 0..(results.len() - 1) {
            let (_, _, wlb_i, _) = results[i];
            let (_, _, wlb_next, _) = results[i + 1];
            assert!(wlb_i >= wlb_next,
                "result {i} wilson_lb {wlb_i} must be >= result {} wilson_lb {wlb_next}", i + 1);
        }
        for (act, rate, wilson_lb, count) in &results {
            let key = ActionOutcomeKey::new(*act, 3);
            let cell = m.cells[&key];
            assert!((wilson_lb - cell.wilson_lower_bound()).abs() < 1e-6,
                "returned wilson_lb must equal cell.wilson_lower_bound()");
            assert!((rate - cell.success_rate()).abs() < 1e-6,
                "returned rate must equal cell.success_rate()");
            assert_eq!(*count, cell.total_count);
        }
    }

    #[test]
    fn top_actions_regression_wilson_order_differs_from_raw_rate_order() {
        // Asserts order follows Wilson LB, not raw success rate.
        //
        // Action A (20): 1/1 — raw rate 1.0, thin evidence.
        // Action B (21): 80/100 — raw rate 0.8, strong evidence.
        // Raw-rate order: A > B. Wilson-LB order: B > A.
        let mut m = ActionOutcomeMatrix::new();
        m.observe(20, 8, true, hlc(1));
        for i in 0..80  { m.observe(21, 8, true,  hlc(2 + i as i64)); }
        for i in 0..20  { m.observe(21, 8, false, hlc(82 + i as i64)); }
        let results = m.top_actions(8, 2, 1);
        assert_eq!(results.len(), 2);
        assert_eq!(results[0].0, 21, "B must rank first by Wilson LB");
        assert_eq!(results[1].0, 20, "A must rank second");
        assert!(results[0].2 > results[1].2, "Wilson LBs must be strictly decreasing");
        assert!(results[0].1 < results[1].1,
            "raw rate of B (0.8) must be less than A (1.0), confirming order/value divergence");
    }

    #[test]
    fn top_actions_honors_k_and_min_observations() {
        let mut m = ActionOutcomeMatrix::new();
        m.observe(1, 7, true, hlc(1));
        m.observe(2, 7, true, hlc(2));
        m.observe(2, 7, true, hlc(3));
        m.observe(3, 7, true, hlc(4));
        assert_eq!(m.top_actions(7, 1, 1).len(), 1);
        let filtered = m.top_actions(7, 10, 2);
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].0, 2);
    }
}
