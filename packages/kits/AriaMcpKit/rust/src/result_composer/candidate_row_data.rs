//! `CandidateRowData`, the typed intermediate of one S1 or S2 memory row.

/// The typed intermediate for one memory row on any S1 or S2 surface.
/// Tools produce these; the composer renders them. No rendered text is
/// accepted as input; the composer is the sole rendering path.
///
/// Row format: uuid · subject · bestSpan · sscFacts · eventTime · score (S1)
///                       uuid · subject · bestSpan · sscFacts · eventTime (S2)
///
/// Surface extensions (connected/distilled/vague/federated/lens) are
/// optional fields. Set only the extensions relevant to the surface.
#[derive(Debug, Clone)]
pub struct CandidateRowData {
    // MARK: Core columns (all six S1 / five S2 columns)

    /// The drawer UUID (column 1 of every memory row).
    pub id: String,

    /// The drawer subject, ≤120 chars by capture contract (column 2).
    /// Absent subject renders `-`.
    pub subject: Option<String>,

    /// The body text rendered as column 3 when `span_text` is `None` or
    /// normalizes to empty. The renderers then show its first sentence capped
    /// at 120 grapheme clusters (`truncate_first_sentence`).
    /// Column 3 renders `-` when absent or when byte-identical to subject after normalization.
    pub best_span: Option<String>,

    /// The span row's text, read through GeniusLocusKit's `span_text`
    /// accessor. When `Some` and non-empty after `normalize_value`, its
    /// normalized form is column 3 in place of `best_span`'s first sentence,
    /// with no sentence cut and no length cap.
    pub span_text: Option<String>,

    /// SSC (Semantic Search Candle) facts as a raw string (column 4).
    /// Format: "kind: hobby, entity: painting". Absent renders `-`.
    pub ssc_facts: Option<String>,

    /// Event time in ISO-8601 form with trailing Z (column 5).
    pub event_time: String,

    /// Final relevance score to four decimal places (column 6, S1 only).
    /// None on S2 surfaces.
    pub score: Option<f64>,

    // Optional room (structured output only)

    /// Room name for the structured row's `room` field. Not rendered in text.
    pub room: Option<String>,

    // Surface extensions (structured output only)

    /// Connected recall: "anchor" | "walk" | "both" (§11.10 extensions).
    pub retrieval_source: Option<String>,

    /// Distilled recall: the distillate text (present = distilled representation).
    pub distilled: Option<String>,

    /// Distilled recall: "distilled" | "contentFallback".
    pub representation: Option<String>,

    /// Vague recall: "summary" | "original".
    pub tier: Option<String>,

    /// Federated search: the estate UUID string.
    pub estate_id: Option<String>,

    /// Memory get full depth: verbatim content.
    pub content: Option<String>,

    /// Lens concepts / associations: full extent array (structured only).
    pub extents: Option<Vec<String>>,

    /// Lens associations: exemplar drawer-UUID array (structured only).
    pub exemplars: Option<Vec<String>>,
}
