use corpus_kit::encoder::{ComputePlacement, CrossEncoderProfile, EncoderError, PairScorer};
use model_runtime_kit::protocol::{ScoreRequest, WorkerRequest};

use crate::ChildPairScorer;

impl PairScorer for ChildPairScorer {
    fn profile(&self) -> &CrossEncoderProfile {
        &self.profile
    }

    fn backend(&self) -> &str {
        "mootai"
    }

    fn score(&self, query: &str, spans: &[&str]) -> Result<Vec<f32>, EncoderError> {
        if spans.is_empty() {
            return Ok(Vec::new());
        }
        let model = &self.profile.model_id;
        let passages: Vec<String> = spans.iter().map(|span| span.to_string()).collect();
        let response = self.exchange.exchange(model, self.compute_unit,
            |channel, directory| channel.host_pair_scorer(directory),
            &|id| WorkerRequest { score: Some(ScoreRequest { model: model.clone(), query: query.to_owned(),
                passages: passages.clone() }), ..WorkerRequest::empty(id) })?;
        let scores = response.scoring.map(|scoring| scoring.scores).ok_or_else(||
            EncoderError::InferenceFailed(format!("{model}: mootai answered no scoring")))?;
        if scores.len() != spans.len() {
            return Err(EncoderError::InferenceFailed(
                format!("{model}: mootai answered {} scores for {} passages", scores.len(), spans.len())));
        }
        if scores.iter().any(|score| !score.is_finite()) {
            return Err(EncoderError::InferenceFailed(format!("{model}: mootai answered a non-finite score")));
        }
        Ok(scores)
    }

    fn compute_placement(&self) -> Option<ComputePlacement> {
        self.exchange.placement()
    }
}
