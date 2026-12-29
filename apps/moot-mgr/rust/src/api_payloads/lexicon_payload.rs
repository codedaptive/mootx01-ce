//! `LexiconPayload`: the GET /api/lexicon reply.

use serde::{Deserialize, Serialize};

// MARK: - LexiconPayload (GET /api/lexicon)

/// The ARIA grammar as JSON, built on each request.
///
/// The vocabulary and acceptance matrix come from `aria-lexicon-lib`'s compile-time
/// enum definitions. The acceptance matrix is the full cross-product condensed to a
/// per-noun sorted array of the verb strings that apply.
///
/// LatticeLib metadata (FDC availability, data version, library version) is read
/// from `lattice-lib` at each build (see `MootManager::lexicon_payload`). It is
/// included here because the dashboard's Configuration view renders it alongside
/// the lexicon.
///
/// CONTENT-SAFETY INVARIANT: this payload contains only grammar vocabulary and
/// library version strings — never any estate or content data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LexiconPayload {
    /// All noun wire strings from `Noun::ALL` in declaration order.
    pub nouns: Vec<String>,
    /// All verb wire strings from `Verb::ALL` in declaration order.
    pub verbs: Vec<String>,
    /// All adjective wire strings from `Adjective::ALL` in declaration order.
    pub adjectives: Vec<String>,
    /// Per-noun acceptance map: noun wire string → sorted vec of accepted verb
    /// wire strings. Empty vec for nouns that accept nothing (e.g. "vector").
    /// `BTreeMap` gives sorted JSON key order, the same order `encode_sorted` writes.
    pub acceptance: std::collections::BTreeMap<String, Vec<String>>,
    /// Whether the FDC index is loaded. Sourced from `Fdc::is_available()`.
    #[serde(rename = "fdcAvailable")]
    pub fdc_available: bool,
    /// FDC data version string. Sourced from `Fdc::data_version()`.
    #[serde(rename = "fdcDataVersion")]
    pub fdc_data_version: String,
    /// LatticeLib library version string. Sourced from `Fdc::version()`.
    #[serde(rename = "latticeVersion")]
    pub lattice_version: String,
}
