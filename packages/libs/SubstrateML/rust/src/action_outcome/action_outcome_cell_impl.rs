// action_outcome/action_outcome_cell_impl.rs
//
// Inherent impl of `ActionOutcomeCell`.

use substrate_types::hlc::HLC;

use super::ActionOutcomeCell;

impl ActionOutcomeCell {
    pub fn new(last_update_hlc: HLC) -> Self {
        Self { success_count: 0, total_count: 0, last_update_hlc }
    }

    pub fn success_rate(&self) -> f32 {
        if self.total_count == 0 { 0.0 } else {
            self.success_count as f32 / self.total_count as f32
        }
    }

    /// Wilson lower bound (95% confidence) for ranking sparse cells.
    pub fn wilson_lower_bound(&self) -> f32 {
        if self.total_count == 0 { return 0.0; }
        let n = self.total_count as f32;
        let phat = self.success_rate();
        let z: f32 = 1.96;
        let denom = 1.0 + (z * z) / n;
        let centre = phat + (z * z) / (2.0 * n);
        let margin = z * (phat * (1.0 - phat) / n + (z * z) / (4.0 * n * n)).sqrt();
        (centre - margin) / denom
    }
}
