//! commands/recall_settings/render.rs — `render`, which sets a recall setting in a
//! preferences table and returns the setting read back.

use genius_locus_kit::estate_preference_table::EstatePreferenceTable;
use genius_locus_kit::recall_settings::RecallSettings;

use super::recall_setting_kind::RecallSettingKind;

/// Set `value` (when given) in `table` and print the setting read back;
/// `now_ms` stamps a written row. Separated from the estate open for tests.
pub fn render(kind: RecallSettingKind, value: Option<&str>, table: &EstatePreferenceTable, now_ms: i64) -> Result<String, String> {
    let settings = match (kind, value) {
        (RecallSettingKind::Effort, Some(text)) => RecallSettings::write_effort(
            RecallSettings::effort_named(text).map_err(|e| e.to_string())?, table, now_ms),
        (RecallSettingKind::CandidatePick, Some(text)) => RecallSettings::write_candidate_pick(
            RecallSettings::candidate_pick_named(text).map_err(|e| e.to_string())?, table, now_ms),
        (_, None) => RecallSettings::read(table),
    }
    .map_err(|e| e.to_string())?;
    let (key, shown, set) = match kind {
        RecallSettingKind::Effort => ("recall_effort", settings.effective_effort().as_str(), settings.effort.is_some()),
        RecallSettingKind::CandidatePick =>
            ("candidate_pick", settings.effective_pick().as_str(), settings.candidate_pick.is_some()),
    };
    Ok(match (value.is_some(), set) {
        (true, _) => format!("{key} {shown}\n"),
        (false, true) => format!("{shown}\n"),
        (false, false) => format!("{shown} (default)\n"),
    })
}
