use super::LatticeAnchor;

impl LatticeAnchor {
    /// Create a fully-specified lattice anchor.
    pub fn new(
        udc_code: impl Into<String>,
        udc_facets: Option<String>,
        wikidata_qid: Option<String>,
        wikidata_qids_secondary: Option<String>,
    ) -> Self {
        Self {
            udc_code: udc_code.into(),
            udc_facets,
            wikidata_qid,
            wikidata_qids_secondary,
        }
    }

    /// Convenience constructor for a bare UDC code with no enrichment —
    /// the common shape for content captured before the enrichment daemon
    /// has run.
    pub fn udc(code: impl Into<String>) -> Self {
        Self {
            udc_code: code.into(),
            udc_facets: None,
            wikidata_qid: None,
            wikidata_qids_secondary: None,
        }
    }
}
