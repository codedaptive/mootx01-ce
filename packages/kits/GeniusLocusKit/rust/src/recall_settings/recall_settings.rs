// RecallSettings: the two recall settings, read from and written to the preferences table.

use std::collections::BTreeMap;

use corpus_kit::encoder::CrossEncoderEffort;

use crate::estate_preference_table::{EstatePreferenceRow, EstatePreferenceTable};

use super::{CandidatePick, RecallSettingsError};

/// The two recall settings; `None` is unset.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct RecallSettings {
    /// The effort level, when set.
    pub effort: Option<CrossEncoderEffort>,
    /// The candidate pick, when set.
    pub candidate_pick: Option<CandidatePick>,
}

impl RecallSettings {
    /// Neither setting set.
    pub const UNSET: Self = Self { effort: None, candidate_pick: None };

    /// The level the stage runs: the setting, else low.
    pub fn effective_effort(&self) -> CrossEncoderEffort {
        self.effort.unwrap_or(CrossEncoderEffort::Low)
    }

    /// The pick the stage uses: the setting, else score.
    pub fn effective_pick(&self) -> CandidatePick {
        self.candidate_pick.unwrap_or(CandidatePick::Score)
    }

    /// The effort level `text` names, or the typed refusal.
    pub fn effort_named(text: &str) -> Result<CrossEncoderEffort, RecallSettingsError> {
        CrossEncoderEffort::parse(text).ok_or_else(|| RecallSettingsError::UnknownEffort(text.to_string()))
    }

    /// The candidate pick `text` names, or the typed refusal.
    pub fn candidate_pick_named(text: &str) -> Result<CandidatePick, RecallSettingsError> {
        CandidatePick::parse(text).ok_or_else(|| RecallSettingsError::UnknownCandidatePick(text.to_string()))
    }

    /// The settings the preferences rows hold; unset for an absent row.
    pub fn from_rows(rows: &BTreeMap<EstatePreferenceRow, String>) -> Result<Self, RecallSettingsError> {
        let mut settings = Self::UNSET;
        if let Some(text) = rows.get(&EstatePreferenceRow::RecallEffort) {
            settings.effort = Some(Self::effort_named(text)?);
        }
        if let Some(text) = rows.get(&EstatePreferenceRow::RecallCandidatePick) {
            settings.candidate_pick = Some(Self::candidate_pick_named(text)?);
        }
        Ok(settings)
    }

    /// The settings in `table`; unset when the table or a row is absent.
    pub fn read(table: &EstatePreferenceTable) -> Result<Self, RecallSettingsError> {
        Self::from_rows(&table.values().map_err(storage)?)
    }

    /// Write `effort` into `table` and return the settings read back. `now_ms`
    /// stamps the row.
    pub fn write_effort(effort: CrossEncoderEffort, table: &EstatePreferenceTable, now_ms: i64)
        -> Result<Self, RecallSettingsError> {
        Self::write(EstatePreferenceRow::RecallEffort, effort.as_str(), table, now_ms)
    }

    /// Write `pick` into `table`, as `write_effort`.
    pub fn write_candidate_pick(pick: CandidatePick, table: &EstatePreferenceTable, now_ms: i64)
        -> Result<Self, RecallSettingsError> {
        Self::write(EstatePreferenceRow::RecallCandidatePick, pick.as_str(), table, now_ms)
    }

    /// The rows are read first with the new value in place: when the other
    /// row is refused, the write is refused and the table left unchanged, so a
    /// write never reports a refusal after it has stored something. A refused
    /// row is replaced by writing that row itself.
    fn write(row: EstatePreferenceRow, value: &str, table: &EstatePreferenceTable, now_ms: i64)
        -> Result<Self, RecallSettingsError> {
        let mut rows = table.values().map_err(storage)?;
        rows.insert(row, value.to_string());
        Self::from_rows(&rows)?;
        table.set(row, value, now_ms).map_err(storage)?;
        Self::read(table)
    }
}

fn storage(error: persistence_kit::StorageError) -> RecallSettingsError {
    RecallSettingsError::Storage(error.to_string())
}
