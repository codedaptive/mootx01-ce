//! The `FactChainSettings` struct. Named `fact_chain_settings_struct.rs`, not
//! `fact_chain_settings.rs`: that file holds the function `fact_chain_settings`, whose
//! snake_case name is the same.

use super::FactJudgeSwitch;

/// The fact chain's packages (from `config.json`) and stage switches (from
/// the estate's preferences rows, `FactChainPreferences`), as
/// `fact_chain_settings` resolves them.
#[derive(Clone, Debug, PartialEq)]
pub struct FactChainSettings {
    /// `fact_extraction.selector_package`.
    pub selector_package: Option<std::path::PathBuf>,
    /// The judge package the extractor runs: `fact_extraction.judge_package`
    /// when the judge switch is on, `None` when it is off (the installed
    /// package stays configured and unused).
    pub judge_package: Option<std::path::PathBuf>,
    /// The effective judge switch: the `fact_extraction.judge` preferences row
    /// when set, else the judge package manifest's `default_switch`, else off.
    pub judge_switch: FactJudgeSwitch,
    /// Where `judge_switch` came from (`setting`, `package` or `default`).
    pub judge_source: fact_extraction_kit::FactSettingSource,
    /// The judge package's `default_cut` while the stage is on and the
    /// manifest declares one: the floor applied while the estate's
    /// `fact_confidence_floor` is unset.
    pub judge_default_cut: Option<f64>,
    /// The `fact_extraction.threshold_mode` preferences row as set; `None`
    /// when absent, which leaves the finder package's own mode (`bins` when it
    /// states none).
    pub threshold_mode: Option<fact_extraction_kit::FactRouterThresholdMode>,
    /// The `fact_extraction.extractor_unit` preferences row, the GPU when
    /// absent (`FactChainPreferences::extractor_unit`): the Tiny's preferred
    /// compute unit, the ladder applying below it.
    pub extractor_unit: fact_extraction_kit::FactComputeUnit,
}
