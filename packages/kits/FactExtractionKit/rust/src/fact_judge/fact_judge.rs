use super::{FactJudgeCandidate, FactJudgment, FactSourceAccess};
use crate::FactExtractionError;

/// The last stage of the selector → Tiny → judge chain.
pub trait FactJudge: Send + Sync {
    /// The judge's verdict on `candidate` from `span_text`, whose source has
    /// the access posture `source`. An on-device judge returns `Local`; a judge
    /// that sends text off the device checks `source` before it builds
    /// anything to send. Any error but `Unavailable` (the judge cannot run now,
    /// which `SelectedTinyFactExtractor` passes on so the source waits), and a
    /// confidence or probability that is not finite or lies outside [0, 1],
    /// fails the source as `InferenceFailed` in `SelectedTinyFactExtractor`.
    fn judge(&self, candidate: &FactJudgeCandidate, span_text: &str, source: &FactSourceAccess)
        -> Result<FactJudgment, FactExtractionError>;
    /// Lets go of the judge's model while it is not needed (the judge loads it
    /// again on its next call). `SelectedTinyFactExtractor::end_prefetch` calls
    /// it once a batch is done, because the next batch needs the judge last of
    /// its three models. Default: nothing to let go of.
    fn release_model(&self) {}
}
