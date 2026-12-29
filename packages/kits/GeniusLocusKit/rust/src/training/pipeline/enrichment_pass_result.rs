// training/pipeline/enrichment_pass_result.rs — the counters and high-water
// mark one enrichment pass reports.

use substrate_types::hlc::HLC;

// MARK: - Pass result

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EnrichmentPassResult {
    pub transitions_considered: i64,
    pub f_cells_touched: i64,
    pub o_keys_touched: i64,
    pub t_keys_touched: i64,
    pub calibration_observations_recorded: i64,
    pub high_water_mark: HLC,
}

impl EnrichmentPassResult {
    pub fn empty() -> Self {
        Self {
            transitions_considered: 0,
            f_cells_touched: 0,
            o_keys_touched: 0,
            t_keys_touched: 0,
            calibration_observations_recorded: 0,
            high_water_mark: HLC::new(0, 0, 0),
        }
    }
}
