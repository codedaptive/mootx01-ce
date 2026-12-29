// corpus_counts_upgrade_observation.rs: the `CorpusCountsUpgradeObservation` type.

use super::{CorpusCountsUpgradeAction, CorpusCountsUpgradeClassification, CorpusCountsUpgradeReason};

/// One raw counts generation and its upgrade disposition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorpusCountsUpgradeObservation {
    /// Exact stored provider identity.
    pub model_id: String,
    /// Exact stored generation.
    pub model_version: String,
    /// Lowercase hexadecimal of the first up to four bytes.
    pub magic_hex: String,
    /// Fifth byte, when present.
    pub format_version: Option<u8>,
    /// Proven ownership class.
    pub classification: CorpusCountsUpgradeClassification,
    /// Why this disposition was selected.
    pub reason: CorpusCountsUpgradeReason,
    /// Proposed or committed action.
    pub action: CorpusCountsUpgradeAction,
    /// Raw exact-generation reference rows, including undecodable rows.
    pub reference_count: usize,
    /// Raw exact-generation basis residue; never mutated by this entry.
    pub retired_basis_row_count: usize,
}
