/// The outcome of one note's pump.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PalacePumpItemResult {
    /// The note's `stable_source_key`.
    pub source_key: String,
    /// The assigned noun id from MemPalace (drawer id, tunnel id, triple id,
    /// or entry id depending on the noun written); `None` only when the
    /// write failed.
    pub drawer_id: Option<String>,
    /// True when the read-back confirmed the write: `mempalace_get_drawer`
    /// returned the id and the content written (a drawer; on the four-noun path
    /// the body, envelope stripped), `mempalace_list_tunnels` listed the id in
    /// the source wing (a tunnel), `mempalace_kg_query` returned a fact whose
    /// predicate equals the written predicate lowercased with spaces as
    /// underscores and whose object equals the written object (a KG fact), or
    /// `mempalace_diary_read` returned an entry with the same body (a diary
    /// entry).
    pub verified: bool,
}
