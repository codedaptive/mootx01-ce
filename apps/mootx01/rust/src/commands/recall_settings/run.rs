//! commands/recall_settings/run.rs — `run`, the recall setting command entry
//! point, with the value check and estate open only it uses.

use std::process::ExitCode;

use genius_locus_kit::recall_settings::RecallSettings;

use super::recall_setting_kind::RecallSettingKind;
use super::render::render;
use crate::commands::wall_now_millis::wall_now_millis;
use crate::exit;

/// Run one recall setting command. Exit 0 with the output on stdout, or 1
/// with the reason on stderr.
pub fn run(kind: RecallSettingKind, value: Option<String>, db: Option<String>) -> ExitCode {
    match output(kind, value.as_deref(), db.as_deref()) {
        Ok(text) => {
            print!("{text}");
            ExitCode::from(exit::OK)
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(exit::FAILURE)
        }
    }
}

/// What the command prints, against the estate `db` names (or the active
/// estate).
fn output(kind: RecallSettingKind, value: Option<&str>, db: Option<&str>) -> Result<String, String> {
    // Refuse an unknown value before the estate is opened.
    match (kind, value) {
        (RecallSettingKind::Effort, Some(text)) => { RecallSettings::effort_named(text).map_err(|e| e.to_string())?; }
        (RecallSettingKind::CandidatePick, Some(text)) => { RecallSettings::candidate_pick_named(text).map_err(|e| e.to_string())?; }
        _ => {}
    }
    let command = match kind {
        RecallSettingKind::Effort => "recall-effort",
        RecallSettingKind::CandidatePick => "candidate-pick",
    };
    let provisioned = crate::commands::preference::estate_path(command, db)?;
    let estate = crate::commands::preference::open_estate(&provisioned.path)?;
    let table = estate.coordinator.preference_table(&estate.handle).map_err(|e| format!("{e:?}"))?;
    render(kind, value, &table, wall_now_millis())
}
