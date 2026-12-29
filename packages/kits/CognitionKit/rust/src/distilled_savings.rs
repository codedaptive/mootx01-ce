// distilled_savings.rs: context savings reported for distilled recall.
//
// `DistilledSavings` is produced by the ARIA v2 surface for
// `moot_recall_distilled`. It sums the per-match `token_count` and
// `original_token_count` from `run_distilled_recall` over the rows the surface
// emits, after its row cap and privacy projection. It compares the distilled
// payload cost (tokens sent to the caller) with the original body cost (what
// full-body hydration would pay). Estimates are labelled, and the estimator is
// named for provenance.
//
// The `skim` field is present only when the caller supplies skim-omitted tokens
// to `measure_distilled_savings`. `moot_recall_distilled` supplies none, so its
// output carries no skim.
//
// Serialisation: serde with `rename_all = "camelCase"`. The `skim` key is
// omitted when `skim == None`. A missing key decodes as `None`.

mod distilled_savings_text;
mod distilled_savings_type;
mod distilled_skim;
mod estimator_name;
mod format_thousands;
mod measure_distilled_savings;

pub use distilled_savings_text::distilled_savings_text;
pub use distilled_savings_type::DistilledSavings;
pub use distilled_skim::DistilledSkim;
pub use estimator_name::ESTIMATOR_NAME;
pub use measure_distilled_savings::measure_distilled_savings;

#[cfg(test)]
mod tests;
