use super::FactChainPreferences;

/// The rows with the Jev key's value shown as `<redacted>`, so no `{:?}` or
/// failed assertion prints the key.
impl std::fmt::Debug for FactChainPreferences {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use genius_locus_kit::estate_preference_table::EstatePreferenceRow;
        f.debug_map().entries(self.rows.iter().map(|(row, value)| {
            (format!("{row:?}"), if *row == EstatePreferenceRow::JevJudgeKey { "<redacted>" } else { value.as_str() })
        }).chain(self.levels.iter().map(|(kind, value)| (format!("level.{kind}"), value.as_str())))).finish()
    }
}
