//! `ReportedOnlyPairScorer`: a model-free pair scorer that is registered and
//! reported, never asked to score.

/// A pair scorer with no model: it is never asked to score, only reported.
pub(super) struct ReportedOnlyPairScorer(pub(super) corpus_kit::encoder::CrossEncoderProfile);

impl corpus_kit::encoder::PairScorer for ReportedOnlyPairScorer {
    fn profile(&self) -> &corpus_kit::encoder::CrossEncoderProfile { &self.0 }
    fn backend(&self) -> &str { "test-double" }
    fn score(&self, _query: &str, spans: &[&str]) -> Result<Vec<f32>, corpus_kit::encoder::EncoderError> {
        Ok(vec![0.0; spans.len()])
    }
}
