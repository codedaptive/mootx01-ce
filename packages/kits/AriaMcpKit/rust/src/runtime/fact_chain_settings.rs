use super::{fact_package, fact_section, fact_selector_package, FactChainPreferences, FactChainSettings, FactJudgeSwitch};

pub fn fact_chain_settings(config: Option<&serde_json::Value>, preferences: &FactChainPreferences)
    -> Result<FactChainSettings, &'static str> {
    use genius_locus_kit::estate_preference_table::EstatePreferenceRow;
    let fact = fact_section(config)?;
    let selector_package = fact_selector_package(config)?;
    let installed_judge = fact_package(fact, "judge_package", "fact_extraction.judge_package must be an absolute directory")?;
    if installed_judge.is_some() && selector_package.is_none() {
        return Err("fact_extraction.judge_package needs fact_extraction.selector_package");
    }
    let judge_setting = match preferences.row(EstatePreferenceRow::FactJudge) {
        None => None,
        Some(text) => Some(FactJudgeSwitch::parse(text).ok_or("fact_extraction.judge must be on or off")?),
    };
    let defaults = match (&installed_judge, judge_setting) {
        (Some(package), None | Some(FactJudgeSwitch::On)) =>
            Some(fact_extraction_kit_providers::fact_judge_package::FactJudgeDefaults::declared(package)?),
        _ => None,
    };
    use fact_extraction_kit::FactSettingSource;
    let (judge_switch, judge_source) = match (judge_setting, defaults.and_then(|d| d.judge_switch)) {
        (Some(setting), _) => (setting, FactSettingSource::Setting),
        (None, Some(declared)) => (declared, FactSettingSource::Package),
        (None, None) => (FactJudgeSwitch::Off, FactSettingSource::Default),
    };
    let (judge_package, judge_default_cut) = match judge_switch {
        FactJudgeSwitch::On => (
            Some(installed_judge.ok_or("fact_extraction.judge on needs fact_extraction.judge_package")?),
            defaults.and_then(|d| d.cut),
        ),
        FactJudgeSwitch::Off => (None, None),
    };
    let threshold_mode = match preferences.row(EstatePreferenceRow::FactThresholdMode) {
        None => None,
        Some(text) => Some(
            fact_extraction_kit::FactRouterThresholdMode::parse(text)
                .ok_or("fact_extraction.threshold_mode must be bins or curves")?,
        ),
    };
    let extractor_unit = preferences.extractor_unit()?;
    Ok(FactChainSettings { selector_package, judge_package, judge_switch, judge_source, judge_default_cut, threshold_mode,
        extractor_unit })
}
