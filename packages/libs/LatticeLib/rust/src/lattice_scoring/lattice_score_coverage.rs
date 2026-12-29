// lattice_scoring/lattice_score_coverage.rs — LatticeScoreCoverage, the labels a score covered.

use serde::{Deserialize, Serialize};

/// Part of the `fdc-score.v2` artifact (`LatticeScoreResult`): its wire keys
/// are Swift's property names, `coveredLabelIDs` included.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LatticeScoreCoverage {
    pub requested_labels: usize,
    #[serde(rename = "coveredLabelIDs")]
    pub covered_label_ids: Vec<String>,
    pub input_truncated: bool,
}
