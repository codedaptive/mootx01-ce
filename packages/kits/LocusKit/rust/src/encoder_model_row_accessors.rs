//! The active bit of `EncoderModelRow::state_bitmap`, its bool accessor and
//! the boolean constructor; twins of Swift's `EncoderModelRow.activeFlag`,
//! computed `isActive` and `init(..., isActive:)`.

use crate::encoder_model_store::{EncoderModelRow, Pooling};

impl EncoderModelRow {
    /// Bit 0 of `state_bitmap`: this row is the configured model on this device.
    pub const ACTIVE_FLAG: i64 = 1 << 0;

    /// Builds a row with every field set from its argument; `state_bitmap`
    /// holds `ACTIVE_FLAG` alone when `is_active`, else 0.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        model_id: String,
        model_version: String,
        dim: i64,
        query_prefix: String,
        doc_prefix: String,
        pooling: Pooling,
        tokenizer_hash: String,
        window_words: i64,
        overlap_divisor: i64,
        max_spans: i64,
        max_sequence: i64,
        is_active: bool,
    ) -> Self {
        Self {
            model_id,
            model_version,
            dim,
            query_prefix,
            doc_prefix,
            pooling,
            tokenizer_hash,
            window_words,
            overlap_divisor,
            max_spans,
            max_sequence,
            state_bitmap: if is_active { Self::ACTIVE_FLAG } else { 0 },
        }
    }

    /// Whether bit 0 (`ACTIVE_FLAG`) of `state_bitmap` is set.
    pub fn is_active(&self) -> bool {
        self.state_bitmap & Self::ACTIVE_FLAG != 0
    }
}
