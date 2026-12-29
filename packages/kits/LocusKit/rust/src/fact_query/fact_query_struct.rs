use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all="camelCase")]
pub struct FactQuery {
    pub catalog_id: String,
    pub shape_id: Option<String>,
    pub predicate_ids: Vec<String>,
    pub subject: Option<String>,
    #[serde(default)] pub text_query: Option<String>,
    #[serde(default)] pub max_fact_sensitivity: Option<i64>,
    #[serde(default)] pub exportable_facts_only: bool,
    #[serde(default)] pub object: Option<String>,
    #[serde(default)] pub predicate: Option<String>,
    /// Any-of template filter (ADR-037): when present, only facts with
    /// `template_bitmap & template_mask != 0` are returned. Must be positive.
    #[serde(default)] pub template_mask: Option<i64>,
    /// Review-state filter (contract 2.0.0 C17): when present, only facts in
    /// this state are returned. `None` returns both.
    #[serde(default)] pub review_state: Option<KGFactReviewState>,
    /// Event-time window (the ARIA `start_date` / `end_date` bounds), epoch
    /// milliseconds: when present, only facts whose event time (`filed_at`)
    /// is at or after `event_after` and at or before `event_before` are
    /// returned. Both bounds are inclusive; `None` leaves that side open.
    /// Applied before paging, so a page and its cursor see only facts inside
    /// the window.
    #[serde(default)] pub event_after: Option<i64>,
    #[serde(default)] pub event_before: Option<i64>,
    pub scope: FactSourceScope,
    pub source_states: BTreeSet<FactSourceState>,
    /// Lower-level assertion-kind names (`asserted`, `inferred`, etc.).
    pub assertion_kinds: BTreeSet<String>,
    pub polarities: BTreeSet<String>,
    pub modalities: BTreeSet<String>,
    pub limit: usize,
    pub cursor: Option<String>,
}
