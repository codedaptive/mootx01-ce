use super::{JevClock, JevFailureLog, JevKey, JevKeySource, JevTransport};
use fact_extraction_kit::{FactExtractionError, FactJudge, FactJudgeCandidate, FactJudgment, FactSourceAccess};
use std::sync::Arc;

/// The Jev judge over an optional local judge (see the module header). Swift
/// twin: `JevFactJudge`.
pub struct JevFactJudge {
    pub(super) local: Option<Arc<dyn FactJudge>>,
    pub(super) key_source: JevKeySource,
    pub(super) transport: Arc<dyn JevTransport>,
    pub(super) failure_log: Option<JevFailureLog>,
    pub(super) clock: JevClock,
    /// The end of a pause, in clock milliseconds; `None` when not paused.
    pub(super) paused_until: std::sync::Mutex<Option<i64>>,
    /// The key the service refused, held for comparison only, never shown.
    pub(super) refused_key: std::sync::Mutex<Option<JevKey>>,
}

impl JevFactJudge {
    /// A Jev judge sending through `transport` with the key `key_source`
    /// answers at each request.
    pub fn new(local: Option<Arc<dyn FactJudge>>, key_source: JevKeySource, transport: Arc<dyn JevTransport>,
               failure_log: Option<JevFailureLog>, clock: JevClock) -> Self {
        Self { local, key_source, transport, failure_log, clock, paused_until: std::sync::Mutex::new(None),
               refused_key: std::sync::Mutex::new(None) }
    }

    /// The local judge's verdict, or unjudged without one.
    pub(super) fn fallback(&self, candidate: &FactJudgeCandidate, span_text: &str, source: &FactSourceAccess)
        -> Result<FactJudgment, FactExtractionError> {
        match &self.local {
            Some(local) => local.judge(candidate, span_text, source),
            None => Ok(FactJudgment::Unjudged),
        }
    }

    /// Whether Jev is paused now. A poisoned lock reads paused: nothing is sent.
    pub(super) fn paused(&self) -> bool {
        let now = (self.clock)();
        self.paused_until.lock().map(|until| until.is_some_and(|end| now < end)).unwrap_or(true)
    }
}
