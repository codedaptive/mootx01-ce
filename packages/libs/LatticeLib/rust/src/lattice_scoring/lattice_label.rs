// lattice_scoring/lattice_label.rs — LatticeLabel, one label of a filing-label catalog.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LatticeLabel {
    pub code: String,
    pub label_id: String,
    pub descriptive_text: String,
    pub hierarchy_path: Vec<String>,
}
