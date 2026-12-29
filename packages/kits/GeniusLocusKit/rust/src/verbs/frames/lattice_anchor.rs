// lattice_anchor.rs: a UDC code plus optional Wikidata enrichment.

/// Lattice anchor — UDC code plus optional Wikidata enrichment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LatticeAnchor {
    pub udc_code: String,
    pub udc_facets: Option<String>,
    pub wikidata_qid: Option<String>,
    pub wikidata_qids_secondary: Option<String>,
}

impl LatticeAnchor {
    /// Convenience constructor for a bare UDC code with no enrichment.
    pub fn udc(code: impl Into<String>) -> Self {
        Self {
            udc_code: code.into(),
            udc_facets: None,
            wikidata_qid: None,
            wikidata_qids_secondary: None,
        }
    }
}
