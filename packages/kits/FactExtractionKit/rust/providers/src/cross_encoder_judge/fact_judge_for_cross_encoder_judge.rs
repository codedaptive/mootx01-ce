use super::CrossEncoderJudge;
use fact_extraction_kit::{FactExtractionError, FactJudge, FactJudgeCandidate, FactJudgment, FactSourceAccess};

impl FactJudge for CrossEncoderJudge {
    /// The on-device verdict: `score`'s confidence. The source's access
    /// posture is not consulted, because nothing leaves the device.
    fn judge(&self, candidate: &FactJudgeCandidate, span_text: &str, _source: &FactSourceAccess)
        -> Result<FactJudgment, FactExtractionError> {
        Ok(FactJudgment::Local { confidence: self.score(candidate, span_text)? })
    }
}
