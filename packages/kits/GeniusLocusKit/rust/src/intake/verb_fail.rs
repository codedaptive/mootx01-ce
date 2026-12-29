// intake/verb_fail.rs — wraps an intake failure reason in the verb-dispatch
// error domain.

use crate::coordinator::VerbDispatchError;

/// Wrap an intake failure reason in the verb-dispatch error domain. The intake
/// composition is a write-verb surface, so failures surface as
/// `VerbError::UnderlyingEstateFailure` under the caller's `verb`.
pub(super) fn verb_fail(verb: &str, reason: String) -> VerbDispatchError {
    VerbDispatchError::Verb(crate::verbs::lexicon::VerbError::UnderlyingEstateFailure {
        verb: verb.to_string(),
        reason,
    })
}
