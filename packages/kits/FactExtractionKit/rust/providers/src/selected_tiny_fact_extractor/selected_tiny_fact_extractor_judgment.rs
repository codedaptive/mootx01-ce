use fact_extraction_kit::*;

use super::SelectedTinyFactExtractor;

impl SelectedTinyFactExtractor {
    /// The judge's verdict on one payload from a source with access posture
    /// `source`. A judge error other than `Unavailable`, and a confidence, a
    /// probability or a cut that is not finite or lies outside [0, 1], fails
    /// the source as `InferenceFailed`; it is never a subdivision request.
    /// `Unavailable` (the runtime refused the judge for now) propagates.
    pub(super) fn judgment(
        judge: &dyn FactJudge,
        payload: &FactTemplatePayload,
        span_text: &str,
        source: &FactSourceAccess,
    ) -> Result<FactJudgment, FactExtractionError> {
        let candidate = FactJudgeCandidate {
            template: payload.template.clone(),
            variant: payload.variant.clone(),
            fields: payload.fields.clone(),
        };
        let verdict = match judge.judge(&candidate, span_text, source) {
            Ok(verdict) => verdict,
            Err(FactExtractionError::InferenceFailed(reason)) => {
                return Err(FactExtractionError::InferenceFailed(format!("judge: {reason}")))
            }
            // The judge's runtime could not run it now (no memory, a deadline):
            // the source waits and is tried again, as for a finder member.
            Err(FactExtractionError::Unavailable(reason)) => {
                return Err(FactExtractionError::Unavailable(format!("judge: {reason}")))
            }
            Err(error) => return Err(FactExtractionError::InferenceFailed(format!("judge: {error}"))),
        };
        let values: &[f64] = match &verdict {
            FactJudgment::Local { confidence } => std::slice::from_ref(confidence),
            FactJudgment::Jev { p_true, cut } => &[*p_true, *cut],
            FactJudgment::Unjudged => &[],
        };
        if values.iter().any(|value| !value.is_finite() || !(0.0..=1.0).contains(value)) {
            return Err(FactExtractionError::InferenceFailed(
                "judge: confidence is not a finite value in [0, 1]".into(),
            ));
        }
        Ok(verdict)
    }
    /// `item` with `confidence` on its candidate and both confidences on its
    /// payload, recording `judge_source`.
    pub(super) fn scored(mut item: ShapedFactCandidate, confidence: f64, finder_confidence: f64, judge_source: FactJudgeSource)
        -> ShapedFactCandidate {
        item.candidate.confidence = confidence;
        item.judge_source = judge_source;
        if let Some(payload) = item.canonical_value.template_payload.as_mut() {
            payload.confidence = Some(confidence);
            payload.finder_confidence = Some(finder_confidence);
        }
        item
    }
}
