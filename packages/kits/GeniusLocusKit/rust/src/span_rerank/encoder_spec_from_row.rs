// encoder_spec_from_row: the encoder_models registry row as the encoder contract reads it.

/// The `encoder_models` registry row as the encoder contract reads it, field
/// for field. `is_active` is the registry's own state (which row is serving)
/// and is not part of the model contract, so it does not travel. The row's
/// i64 counts are clamped at zero on the way to usize.
pub fn encoder_spec_from_row(
    row: &locus_kit::encoder_model_store::EncoderModelRow,
) -> corpus_kit::encoder::EncoderModelSpec {
    fn count(v: i64) -> usize {
        usize::try_from(v.max(0)).unwrap_or(0)
    }
    corpus_kit::encoder::EncoderModelSpec {
        model_id: row.model_id.clone(),
        model_version: row.model_version.clone(),
        dim: count(row.dim),
        query_prefix: row.query_prefix.clone(),
        doc_prefix: row.doc_prefix.clone(),
        pooling: match row.pooling {
            locus_kit::encoder_model_store::Pooling::Cls => corpus_kit::encoder::Pooling::Cls,
            locus_kit::encoder_model_store::Pooling::Mean => corpus_kit::encoder::Pooling::Mean,
        },
        tokenizer_hash: row.tokenizer_hash.clone(),
        window_words: count(row.window_words),
        overlap_divisor: count(row.overlap_divisor),
        max_spans: count(row.max_spans),
        max_sequence: count(row.max_sequence),
    }
}
