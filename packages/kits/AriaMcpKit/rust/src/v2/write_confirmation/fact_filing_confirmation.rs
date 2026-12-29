/// The success replies of the fact writes: `moot_file_fact`,
/// `moot_retire_fact` and `moot_review_fact`.
///
/// Retire and review return `{}`: the fact id and the decision are the
/// caller's, so nothing in them is the server's.
pub struct V2FactFilingConfirmation;
