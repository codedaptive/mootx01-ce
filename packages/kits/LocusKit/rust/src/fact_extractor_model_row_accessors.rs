//! The active bit of `FactExtractorModelRow::state_bitmap`, its bool accessor
//! and the boolean constructor; twins of Swift's
//! `FactExtractorModelRow.activeFlag`, computed `isActive` and
//! `init(..., isActive:)`.

use crate::fact_extractor_model_store::FactExtractorModelRow;

impl FactExtractorModelRow {
    /// Bit 0 of `state_bitmap`: this row is the active extraction recipe.
    pub const ACTIVE_FLAG: i64 = 1 << 0;

    /// Builds a row with every field set from its argument; `state_bitmap`
    /// holds `ACTIVE_FLAG` alone when `is_active`, else 0.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        recipe_id: String,
        provider_id: String,
        model_id: String,
        model_version: String,
        schema_version: String,
        extractor_kind: String,
        maximum_input_characters: i64,
        maximum_facts_per_source: i64,
        is_active: bool,
    ) -> Self {
        Self {
            recipe_id,
            provider_id,
            model_id,
            model_version,
            schema_version,
            extractor_kind,
            maximum_input_characters,
            maximum_facts_per_source,
            state_bitmap: if is_active { Self::ACTIVE_FLAG } else { 0 },
        }
    }

    /// Whether bit 0 (`ACTIVE_FLAG`) of `state_bitmap` is set.
    pub fn is_active(&self) -> bool {
        self.state_bitmap & Self::ACTIVE_FLAG != 0
    }
}
