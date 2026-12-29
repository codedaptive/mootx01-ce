//! `FactChainPreferences`; its inherent impl is `fact_chain_preferences_impl.rs` and its
//! `Debug` impl `fact_chain_preferences_debug.rs`.

/// The estate preferences the fact chain reads: a snapshot of the served
/// estate's preferences table (`EstatePreferenceTable`), taken once the
/// estate is open. The stage switches `fact_extraction.judge` and
/// `fact_extraction.threshold_mode` are rows there, and so are the per-kind
/// quality levels (`fact_extraction.level.<kind>`); `config.json` keeps only
/// the device's package paths.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct FactChainPreferences {
    /// Each estate preference-table row with its stored text.
    pub rows: std::collections::BTreeMap<genius_locus_kit::estate_preference_table::EstatePreferenceRow, String>,
    /// The quality level rows set, kind → the stored text (`quality_level_rows`).
    pub levels: std::collections::BTreeMap<String, String>,
}
