// lattice_scoring/lattice_label_catalog_impl.rs — LatticeLabelCatalog's constructor (labels sorted by id).

use super::{LatticeLabel, LatticeLabelCatalog};

impl LatticeLabelCatalog {
    pub fn new(catalog_id: &str, lattice_digest: &str, language: &str, depth: usize,
               mut labels: Vec<LatticeLabel>) -> Self {
        labels.sort_by(|a, b| a.label_id.cmp(&b.label_id));
        Self { catalog_id: catalog_id.into(), lattice_digest: lattice_digest.into(), language: language.into(), depth, labels }
    }
}
