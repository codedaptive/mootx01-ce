//! Two server settings the cross-encoder stage reads on every apply, kept as
//! rows of the estate preferences table (`EstatePreferenceTable`):
//!
//! ```text
//! recall.effort          = "medium"
//! recall.candidate_pick  = "legacy"
//! ```
//!
//! - `effort` (`CrossEncoderEffort`: low, medium, high, ultra) sets the
//!   stage's pool / head / spans (the level's table, CorpusKit) and the BM25
//!   lane's list cap (`bm25_list_cap`). Unset means low.
//! - `candidate_pick` (score, legacy) chooses how the stage takes its pool
//!   from the candidate rows: `score` by the raw score, `legacy` by each
//!   row's best lane rank (the round robin). Unset means score.
//!
//! They are server settings, not request arguments: no recall verb, rerank
//! directive or recall tool argument carries them. The coordinator holds the
//! values in memory (`set_recall_settings`); the product reads the served
//! estate's rows once it is open (`install_recall_settings`), and
//! `set_recall_effort` / `set_candidate_pick` write the row and the running
//! coordinator together, then read the row back. The `mootx01 recall-effort`
//! / `candidate-pick` commands write the row only, so a running server takes
//! a command's value at its next start.
//!
//! A row whose text names no value is a typed refusal naming the key; an
//! absent row is unset. Nothing reads a settings `config.json` for them.

mod bm25_list_cap;
mod candidate_pick;
#[allow(clippy::module_inception)]
mod recall_settings;
mod recall_settings_error;

pub use bm25_list_cap::bm25_list_cap;
pub use candidate_pick::CandidatePick;
pub use recall_settings::RecallSettings;
pub use recall_settings_error::RecallSettingsError;
