//! Pure FDC filing-label and score contracts. The runtime and estate live above
//! LatticeLib; deterministic FDC capture never consults these values.

mod lattice_label;
mod lattice_label_catalog;
mod lattice_label_catalog_impl;
mod lattice_label_impl;
mod lattice_score;
mod lattice_score_coverage;
mod lattice_score_disposition;
mod lattice_score_impl;
mod lattice_score_kind;
mod lattice_score_request;
mod lattice_score_request_impl;
mod lattice_score_result;
mod lattice_score_result_impl;
mod lattice_scorer;

use crate::fdc_frame::FdcFrame;

pub use lattice_label::LatticeLabel;
pub use lattice_label_catalog::LatticeLabelCatalog;
pub use lattice_score::LatticeScore;
pub use lattice_score_coverage::LatticeScoreCoverage;
pub use lattice_score_disposition::LatticeScoreDisposition;
pub use lattice_score_kind::LatticeScoreKind;
pub use lattice_score_request::LatticeScoreRequest;
pub use lattice_score_result::LatticeScoreResult;
pub use lattice_scorer::LatticeScorer;

pub fn label_set(depth: usize, language: &str) -> Option<LatticeLabelCatalog> {
    if !(1..=3).contains(&depth) || language != "en" { return None; }
    let bytes = include_bytes!("../../Sources/LatticeLib/Resources/FDCFrame.json");
    let frame = FdcFrame::from_json(bytes)?;
    let mut labels = Vec::new();
    for entry in &frame.codes {
        let code = entry.code.as_str();
        if code.len() != 3 || !code.bytes().all(|c| c.is_ascii_digit()) || code == "000" || entry.label.is_empty() { continue; }
        if depth == 1 && !code.ends_with("00") { continue; }
        if depth == 2 && !code.ends_with('0') { continue; }
        let mut path = frame.ancestors(code); path.push(code.into());
        labels.push(LatticeLabel::new(code, &format!("fdc:{code}"), &entry.label, path));
    }
    let digest = substrate_kernel::sha256::hash(bytes).iter()
        .map(|b| format!("{b:02x}")).collect::<String>();
    Some(LatticeLabelCatalog::new(&format!("fdc:{}:d{depth}:en:{digest}", frame.frame_version),
        &digest, language, depth, labels))
}
