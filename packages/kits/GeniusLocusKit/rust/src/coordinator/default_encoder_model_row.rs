//! `EstateCoordinator::default_encoder_model_row`: The bundled encoder (`EncoderModelSeed`,
//! arctic-embed-s-w60) as an `encoder_models` row.

use super::*;

impl EstateCoordinator {
    /// The bundled encoder (`EncoderModelSeed`, arctic-embed-s-w60) as an
    /// `encoder_models` row. The one construction site for the seed row:
    /// activation seeds it at open and the upgrade backfill seeds it
    /// over a closed estate's storage.
    pub fn default_encoder_model_row(
        is_active: bool,
    ) -> locus_kit::encoder_model_store::EncoderModelRow {
        use locus_kit::encoder_model_store::{EncoderModelRow, Pooling};
        EncoderModelRow::new(
            EncoderModelSeed::MODEL_ID.to_string(),
            EncoderModelSeed::MODEL_VERSION.to_string(),
            EncoderModelSeed::DIM as i64,
            EncoderModelSeed::QUERY_PREFIX.to_string(),
            EncoderModelSeed::DOC_PREFIX.to_string(),
            if EncoderModelSeed::POOLING == "cls" { Pooling::Cls } else { Pooling::Mean },
            EncoderModelSeed::TOKENIZER_HASH.to_string(),
            EncoderModelSeed::WINDOW_WORDS as i64,
            EncoderModelSeed::OVERLAP_DIVISOR as i64,
            EncoderModelSeed::MAX_SPANS as i64,
            EncoderModelSeed::MAX_SEQUENCE as i64,
            is_active,
        )
    }
}
