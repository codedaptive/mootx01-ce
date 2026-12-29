// tournament/bradley_terry_score.rs
//
// The `BradleyTerryScore` struct.

use serde::{Deserialize, Serialize};

/// A competitor's fitted strength and 95% confidence interval.
///
/// `strength` is on the log BT scale, gauge-fixed so all returned strengths
/// sum to zero; the CI is symmetric on that scale (`strength ± 1.96·SE`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BradleyTerryScore {
    pub competitor_id: String,
    pub strength: f64,
    pub confidence_low: f64,
    pub confidence_high: f64,
}
