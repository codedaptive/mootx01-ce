//! commands/jev_judge/render.rs — `render`, which applies a jev-judge change to a
//! preferences table and returns the line the command prints.

use genius_locus_kit::estate_preference_table::{EstatePreferenceTable, JevJudgeSettingError};

use super::unreadable::UNREADABLE;

/// Apply a change (when one is named) to `table` and return the line the
/// command prints; `now_ms` stamps a written row; `allow_plaintext_key` is the
/// opt-in for a key on an estate that stores in clear. Separated from the
/// estate open for tests.
pub fn render(judge: Option<&str>, key: Option<&str>, clear_key: bool, allow_plaintext_key: bool,
              table: &EstatePreferenceTable, now_ms: i64)
    -> Result<String, String> {
    if judge.is_none() && key.is_none() && !clear_key {
        return table.jev_judge_state().map(|state| state.line()).map_err(|_| UNREADABLE.to_string());
    }
    table.set_jev_judge(judge, key, clear_key, allow_plaintext_key, now_ms).map(|state| state.line()).map_err(|error| match error {
        JevJudgeSettingError::Storage(_) => UNREADABLE.to_string(),
        refused => refused.to_string(),
    })
}
