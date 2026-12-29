// lattice_anchor/lattice_anchor_inference.rs
//
// The `LatticeAnchorInference` struct.

use serde::{Deserialize, Serialize};

use super::LinguisticPipelineMode;

/// The result of inferring a lattice anchor from a drawer's
/// content. Carries the MDCC code, the optional Wikidata Q-ID, a
/// confidence score, and the provenance enrichment-status bit
/// transition the caller should apply.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LatticeAnchorInference {
    /// The MDCC code at the deepest level the classifier reached
    /// with sufficient evidence. Empty string means
    /// classification failed; the caller should leave the
    /// drawer's anchor code unset or fall back to a default.
    pub code: String,

    /// The Wikidata Q-ID for the drawer's primary concept, or
    /// `None` if the resolver could not find a confident match.
    /// When `None`, the enrichment status records `QidPending`
    /// so a later enrichment pass can retry.
    pub wikidata_qid: Option<String>,

    /// Confidence in the inference, packed into the 6-bit
    /// provenance confidence field's value set (0=null, 16=low,
    /// 32=medium, 48=high, 56=verified). Reported as a `u8` so
    /// the caller can OR it into the provenance bitmap directly.
    pub confidence: u8,

    /// The value to OR into bits 36-41 of the provenance column
    /// to record the enrichment status. Values per cookbook
    /// section 2.5: 0=none, 1=qid_pending, 2=qid_completed,
    /// 3=closure_cached, 4=qid_proposed, 5-63 reserved.
    pub enrichment_status_bits: u8,

    /// The pipeline mode that produced this inference. This crate always reports
    /// `DeterministicReference`; Apple-accelerated builds may report `AppleNlAccel`.
    pub pipeline_mode: LinguisticPipelineMode,
}
