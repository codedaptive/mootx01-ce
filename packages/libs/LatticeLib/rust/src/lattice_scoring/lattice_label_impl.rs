// lattice_scoring/lattice_label_impl.rs — LatticeLabel's constructor.

use super::LatticeLabel;

impl LatticeLabel {
    pub fn new(code: &str, label_id: &str, descriptive_text: &str, hierarchy_path: Vec<String>) -> Self {
        Self { code: code.into(), label_id: label_id.into(), descriptive_text: descriptive_text.into(), hierarchy_path }
    }
}
