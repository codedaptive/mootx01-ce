use super::{jev_body, jev_cut, jev_group, jev_p_true, jev_template_meaning, JevFactJudge, JEV_PAUSE_MILLIS};
use fact_extraction_kit::{FactExtractionError, FactJudge, FactJudgeCandidate, FactJudgment, FactSourceAccess};

impl FactJudge for JevFactJudge {
    fn judge(&self, candidate: &FactJudgeCandidate, span_text: &str, source: &FactSourceAccess)
        -> Result<FactJudgment, FactExtractionError> {
        // The gate runs before anything is built or sent.
        let Some(meaning) = jev_template_meaning(&candidate.template).filter(|_| source.permits_leaving_device()) else {
            return self.fallback(candidate, span_text, source);
        };
        if self.paused() { return self.fallback(candidate, span_text, source); }
        let Some(key) = (self.key_source)() else { return self.fallback(candidate, span_text, source) };
        // A poisoned lock reads refused: nothing is sent.
        if self.refused_key.lock().map(|refused| refused.as_ref() == Some(&key)).unwrap_or(true) {
            return self.fallback(candidate, span_text, source);
        }
        let cut = jev_cut(jev_group(&candidate.template));
        let body = jev_body(candidate, span_text, meaning);
        match self.transport.post(&body, key.value()).and_then(|response| jev_p_true(&response)) {
            Ok(p_true) => Ok(FactJudgment::Jev { p_true, cut }),
            Err(failure) => {
                if failure.pauses_jev() {
                    if let Ok(mut until) = self.paused_until.lock() { *until = Some((self.clock)().saturating_add(JEV_PAUSE_MILLIS)); }
                }
                if failure.rejects_key() {
                    if let Ok(mut refused) = self.refused_key.lock() { *refused = Some(key.clone()); }
                }
                if let Some(log) = &self.failure_log { log(&failure); }
                self.fallback(candidate, span_text, source)
            }
        }
    }

    /// Lets the local judge's model go between batches, and ends a pause, so
    /// the next batch asks Jev again (a refused key stays refused); Jev holds
    /// no model.
    fn release_model(&self) {
        if let Ok(mut until) = self.paused_until.lock() { *until = None; }
        if let Some(local) = &self.local { local.release_model(); }
    }
}
