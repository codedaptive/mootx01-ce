// MARK: - LatticeAnchor

/// The lattice anchor for a drawer — a UDC classification code plus
/// optional Wikidata and facet enrichment. Every drawer carries one
/// per spec I-5 and § 5.8.
///
/// The four fields are already stored on `Drawer` directly. This type
/// promotes them into a single named value so `CaptureFrame` can pass
/// an anchor as a unit rather than four parallel parameters.
///
/// `udc_code` is required at storage; the substrate enforces
/// `TEXT NOT NULL DEFAULT ''`. Non-emptiness at capture time is enforced
/// by the verb layer, not here. Optional fields are populated by the
/// enrichment daemon when absent; callers may supply them at capture time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LatticeAnchor {
    /// Primary UDC classification code (e.g. "547" for organic chemistry).
    pub udc_code: String,
    /// Additional UDC codes for secondary topics, comma-separated.
    pub udc_facets: Option<String>,
    /// Wikidata Q-ID for the primary concept (e.g. "Q11351").
    pub wikidata_qid: Option<String>,
    /// Additional Wikidata Q-IDs, comma-separated.
    pub wikidata_qids_secondary: Option<String>,
}
