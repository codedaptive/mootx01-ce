// action_outcome/action_outcome_matrix_impl.rs
//
// Inherent impl of `ActionOutcomeMatrix`.

use substrate_types::hlc::HLC;

use super::{ActionOutcomeCell, ActionOutcomeKey, ActionOutcomeMatrix};

impl ActionOutcomeMatrix {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn observe(&mut self, action: u8, outcome: u8, success: bool, hlc: HLC) {
        let key = ActionOutcomeKey::new(action, outcome);
        let cell = self.cells
            .entry(key)
            .or_insert(ActionOutcomeCell::new(hlc));
        cell.total_count = cell.total_count.wrapping_add(1);
        if success {
            cell.success_count = cell.success_count.wrapping_add(1);
        }
        cell.last_update_hlc = hlc;
    }

    pub fn success_rate(&self, action: u8, outcome: u8) -> Option<f32> {
        let key = ActionOutcomeKey::new(action, outcome);
        self.cells
            .get(&key)
            .filter(|c| c.total_count > 0)
            .map(|c| c.success_rate())
    }

    pub fn observation_count(&self, action: u8, outcome: u8) -> u32 {
        let key = ActionOutcomeKey::new(action, outcome);
        self.cells.get(&key).map(|c| c.total_count).unwrap_or(0)
    }

    /// Best actions for the given outcome, ranked by Wilson lower
    /// bound. Ties broken by total count desc, then action asc.
    ///
    /// Returns `(action_kind, success_rate, wilson_lower_bound, total_count)`.
    /// The wilson_lower_bound is the value used for ranking; surfacing it
    /// prevents an order/value mismatch where results are ordered by Wilson
    /// LB but callers only see the raw success_rate. The return shape is fixed
    /// by the cookbook conformance contract.
    pub fn top_actions(&self, outcome: u8, k: usize, min_observations: u32)
                       -> Vec<(u8, f32, f32, u32)> {
        let mut filtered: Vec<(u8, f32, f32, u32)> = self.cells.iter()
            .filter(|(k, c)| k.outcome_category == outcome && c.total_count >= min_observations)
            .map(|(k, c)| (k.action_kind, c.success_rate(), c.wilson_lower_bound(), c.total_count))
            .collect();
        filtered.sort_by(|a, b| {
            b.2.partial_cmp(&a.2).unwrap_or(std::cmp::Ordering::Equal)
                .then(b.3.cmp(&a.3))
                .then(a.0.cmp(&b.0))
        });
        filtered.into_iter()
            .take(k)
            .collect()
    }

    pub fn populated_cell_count(&self) -> usize {
        self.cells.len()
    }
}
