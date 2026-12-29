//! `FactChainPreferences`'s inherent impl: reading the rows and the typed settings over them.

use super::FactChainPreferences;

impl FactChainPreferences {
    /// The rows of `table` now.
    pub fn read(table: &genius_locus_kit::estate_preference_table::EstatePreferenceTable) -> Result<Self, String> {
        let unreadable = |error| format!("estate preferences unreadable: {error:?}");
        Ok(Self { rows: table.values().map_err(unreadable)?, levels: table.quality_level_rows().map_err(unreadable)? })
    }

    /// A snapshot holding `pairs`; tests and hosts that set rows directly.
    pub fn with(pairs: &[(genius_locus_kit::estate_preference_table::EstatePreferenceRow, &str)]) -> Self {
        Self { rows: pairs.iter().map(|(row, value)| (*row, value.to_string())).collect(), levels: Default::default() }
    }

    /// The quality level rows as levels, kind → level; a kind with no row is
    /// at the default, applied by the finder package. A row that names no
    /// level is refused, the first such kind in name order
    /// (`fact_extraction.level.<kind> must be 95, 90, 85, 80 or 75`).
    pub fn quality_levels(&self) -> Result<std::collections::BTreeMap<String, u8>, String> {
        use genius_locus_kit::estate_preference_table::FactQualityLevelSetting;
        self.levels
            .iter()
            .map(|(kind, text)| {
                FactQualityLevelSetting::level_named(text)
                    .map(|level| (kind.clone(), level))
                    .ok_or_else(|| format!("{} must be 95, 90, 85, 80 or 75", FactQualityLevelSetting::key(kind)))
            })
            .collect()
    }

    pub(super) fn row(&self, row: genius_locus_kit::estate_preference_table::EstatePreferenceRow) -> Option<&str> {
        self.rows.get(&row).map(String::as_str)
    }

    /// The `fact_extraction.extractor_unit` row: `gpu` (unset) or
    /// `neural_engine`, the Tiny's preferred unit; anything else is
    /// `fact_extraction.extractor_unit must be gpu or neural_engine`.
    pub fn extractor_unit(&self) -> Result<fact_extraction_kit::FactComputeUnit, &'static str> {
        use genius_locus_kit::estate_preference_table::EstatePreferenceRow;
        match self.row(EstatePreferenceRow::FactExtractorUnit) {
            None | Some("gpu") => Ok(fact_extraction_kit::FactComputeUnit::Gpu),
            Some("neural_engine") => Ok(fact_extraction_kit::FactComputeUnit::NeuralEngine),
            Some(_) => Err("fact_extraction.extractor_unit must be gpu or neural_engine"),
        }
    }

    /// The Jev judge's key when the `fact_judge_jev.switch` row is `on` and the
    /// `fact_judge_jev.key` row holds a key; `None` otherwise, so nothing
    /// leaves the device by default (an unset switch is off). A switch row that
    /// names nothing is refused.
    pub fn jev_key(&self) -> Result<Option<fact_extraction_kit_providers::JevKey>, &'static str> {
        use genius_locus_kit::estate_preference_table::EstatePreferenceRow;
        match self.row(EstatePreferenceRow::JevJudgeSwitch) {
            None | Some("off") => Ok(None),
            Some("on") => Ok(self.row(EstatePreferenceRow::JevJudgeKey).and_then(fact_extraction_kit_providers::JevKey::new)),
            Some(_) => Err("fact_judge_jev.switch must be on or off"),
        }
    }
}
