//! commands/recall_settings.rs — `mootx01 recall-effort [LEVEL]` and
//! `mootx01 candidate-pick [PICK]`: the server's two recall settings
//! (GeniusLocusKit `recall_settings`), rows of the estate's preferences table
//! (`EstatePreferenceTable`).
//!
//!   recall-effort [--db <value>]              print the level (`low (default)` when unset)
//!   recall-effort <LEVEL> [--db <value>]      set low, medium, high or ultra; print `recall_effort <read-back>`
//!   candidate-pick [--db <value>]             print the pick (`score (default)` when unset)
//!   candidate-pick <PICK> [--db <value>]      set score or legacy; print `candidate_pick <read-back>`
//!
//! `--db` selects the estate the way `preference` does, and the estate is
//! opened the way `preference` opens it. The command writes the row only; a
//! running server reads it at its next start (the MCP tools
//! `moot_recall_effort_set` / `moot_recall_candidate_pick_set` set a running
//! server). A value is checked before the estate is opened, so a refused value
//! writes nothing.

mod recall_setting_kind;
mod render;
mod run;

pub use recall_setting_kind::RecallSettingKind;
pub use render::render;
pub use run::run;

#[cfg(test)]
mod tests;
