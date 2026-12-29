#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactExtractorModelRow {
    pub recipe_id: String,
    pub provider_id: String,
    pub model_id: String,
    pub model_version: String,
    pub schema_version: String,
    pub extractor_kind: String,
    pub maximum_input_characters: i64,
    pub maximum_facts_per_source: i64,
    /// The i64 bitmap read from and written to the `is_active` column.
    /// Assigned bits: bit 0 = active (`ACTIVE_FLAG`, this row is the active
    /// recipe). Every other bit is reserved; bit 63 is never assigned. Read
    /// the active bit through `is_active()`.
    pub state_bitmap: i64,
}
