//! Rewrites every stored derivation outcome to the spelling the derivation store writes:
//! `DerivationOutcome`'s serde name (`complete_with_results`, `complete_empty`,
//! `filtered_negative`, `partial`, `rejected`, `failed`, `unsupported`). A row
//! written in the camelCase spelling of `ShapedFactOutcome` (`completeEmpty`,
//! `completeWithResults`, `filteredNegative`) is read as the same outcome and
//! rewritten; no reader decodes that spelling, so such a row is unreadable.
//!
//! The pass writes only the `outcome` column of the rows it rewrites, through
//! the row store, so a synced row carries its rewritten spelling to peers.
//! Idempotent: a second pass rewrites nothing. An estate without the derivation
//! tables has nothing to do. Runs on every `mootx01 upgrade`, in the rank
//! backfill's step, directly after the rank backfill
//! (`backfill_derivation_quality_ranks`).

mod derivation_outcome_rewrites;
mod derivation_outcome_spelling_error;
mod derivation_outcome_spelling_report;
mod normalize_derivation_outcome_spellings;
mod stored_outcome_spelling;

pub use derivation_outcome_rewrites::DERIVATION_OUTCOME_REWRITES;
pub use derivation_outcome_spelling_error::DerivationOutcomeSpellingError;
pub use derivation_outcome_spelling_report::DerivationOutcomeSpellingReport;
pub use normalize_derivation_outcome_spellings::normalize_derivation_outcome_spellings;
pub use stored_outcome_spelling::stored_outcome_spelling;
