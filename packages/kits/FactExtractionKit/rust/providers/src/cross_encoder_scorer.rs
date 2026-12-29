use fact_extraction_kit::FactExtractionError;

pub trait CrossEncoderScorer: Send + Sync {
    fn p_true(&self, input_ids: &[i64], attention_mask: &[i64]) -> Result<f64, FactExtractionError>;
}
