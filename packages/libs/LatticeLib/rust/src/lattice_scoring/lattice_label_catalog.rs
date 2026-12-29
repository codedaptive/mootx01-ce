// lattice_scoring/lattice_label_catalog.rs — LatticeLabelCatalog, a versioned set of labels.

use super::LatticeLabel;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LatticeLabelCatalog {
    pub catalog_id: String,
    pub lattice_digest: String,
    pub language: String,
    pub depth: usize,
    pub labels: Vec<LatticeLabel>,
}
