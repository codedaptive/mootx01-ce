// infer_lattice_anchor_with_lookup.rs
//
// The `infer_lattice_anchor_with_lookup` function.

use crate::lattice_anchor::{EnrichmentStatus, LatticeAnchorInference};

use crate::linguistic_pipeline_mode;

/// Packages an injected lookup result with the public entry point's provenance
/// mapping so tests can pin the mapping without the FDC artifacts.
pub(crate) fn infer_lattice_anchor_with_lookup(
    content: &str,
    anchor_lookup: impl FnOnce(&str) -> eidetic_lib::Anchor,
) -> LatticeAnchorInference {
    let anchor = anchor_lookup(content);
    let status = if anchor.code.is_empty() {
        EnrichmentStatus::None
    } else if anchor.wikidata_qid.is_none() {
        EnrichmentStatus::QidPending
    } else {
        EnrichmentStatus::QidCompleted
    };
    LatticeAnchorInference {
        code: anchor.code,
        wikidata_qid: anchor.wikidata_qid,
        confidence: anchor.confidence,
        enrichment_status_bits: status.raw(),
        pipeline_mode: linguistic_pipeline_mode(),
    }
}
