use genius_locus_kit::estate_preference_table::EstatePreferenceRow;

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct PreferenceTableMigrationReport {
    pub found: Vec<EstatePreferenceRow>,
    pub copied: Vec<EstatePreferenceRow>,
    pub removed_from_settings: bool,
}
