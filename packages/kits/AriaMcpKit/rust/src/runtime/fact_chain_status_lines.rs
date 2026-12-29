#[cfg(feature = "arctic-selector")]
use super::finder_router_bytes;
use super::{fact_chain_settings, read_fact_config, FactChainPreferences};

/// The three `mootx01 status` lines for the fact chain's switches, the package
/// paths in the settings directory `dir` and the stage rows in `preferences`,
/// each with its effective value and where it came from.
///
/// - `Fact threshold mode: <bins|curves> (<setting|package|default>)`: the
///   setting when given, else the installed finder package's router config
///   (`router_config.json` beside `selector_package`, checked against the
///   package manifest's `router_config_sha256` as activation checks it), else
///   bins. With no finder router (no selector, or an Arctic package by its
///   manifest's architecture) the mode applies to nothing, and the source
///   says so: `bins (default; no finder router)`, `curves (setting; no finder
///   router)`.
/// - `Fact judge: <on|off> (<setting|package|default>[; default cut <c> while
///   the floor is unset])`: the setting, else the judge package manifest's
///   `default_switch`, else off; the cut is the package's `default_cut` when
///   the stage is on and the manifest declares one.
/// - `Fact quality levels: <report>`: the finder package's report at the
///   estate's levels (`FactFinderPackage::quality_level_report_for`): `no level
///   map (every kind keeps its bins cut)`, `not applied (curves mode)` or
///   `fallback <kind> <asked> -> <applied|bins cut>, …` (`fallback none` when
///   every kind has a rule at its level); `no finder router` without a finder
///   package.
pub fn fact_chain_status_lines(dir: &std::path::Path, preferences: &FactChainPreferences) -> Vec<String> {
    #[cfg(feature = "arctic-selector")]
    use fact_extraction_kit::FactRouterConfig;
    use fact_extraction_kit::FactRouterThresholdMode;
    let unavailable = |reason: &str| vec![
        format!("Fact threshold mode: unavailable ({reason})"),
        format!("Fact judge: unavailable ({reason})"),
        format!("Fact quality levels: unavailable ({reason})"),
    ];
    let settings = match read_fact_config(dir).and_then(|config| fact_chain_settings(config.as_ref(), preferences)) {
        Ok(settings) => settings,
        Err(reason) => return unavailable(reason),
    };
    // Read after the stage switches, in the order activation reads them.
    #[cfg_attr(not(feature = "arctic-selector"), allow(unused_variables))]
    let levels = match preferences.quality_levels() {
        Ok(levels) => levels,
        Err(reason) => return unavailable(&reason),
    };
    #[cfg_attr(not(feature = "arctic-selector"), allow(unused_mut))]
    let mut quality = "no finder router".to_string();
    // Without the selector runtime only the defaults below are ever printed, so the bindings stay unmutated.
    #[cfg_attr(not(feature = "arctic-selector"), allow(unused_mut))]
    let mut mode = settings.threshold_mode.unwrap_or(FactRouterThresholdMode::Bins);
    #[cfg_attr(not(feature = "arctic-selector"), allow(unused_mut))]
    let mut source = format!("{}; no finder router", if settings.threshold_mode.is_some() { "setting" } else { "default" });
    // A build without the selector runtime refuses every selector package at activation
    // (`native_extractor`), so status says so rather than reading a package it could not run.
    #[cfg(not(feature = "arctic-selector"))]
    if settings.selector_package.is_some() {
        return unavailable("this build runs no selector package");
    }
    #[cfg(feature = "arctic-selector")]
    if let Some(selector) = settings.selector_package.as_ref() {
        // The architecture read activation starts from, mapped as activation maps it
        // (`arctic_selector_runtime::selector_kind`): the finder router, the Arctic selector (no router), or
        // the refusal activation gives (Swift's text where Rust's activation carries none).
        use fact_extraction_kit_providers::{fact_finders::FACT_FINDERS_ARCHITECTURE, selector_package as package};
        let architecture = match package::selector_package_architecture(selector) {
            Ok(architecture) => architecture,
            Err(reason) => return unavailable(&reason),
        };
        match architecture.as_str() {
            FACT_FINDERS_ARCHITECTURE => {
                let parsed = finder_router_bytes(selector).and_then(|(bytes, level_map_pin)| {
                    let router = FactRouterConfig::parse(&bytes, settings.threshold_mode).map_err(|error| match error {
                        fact_extraction_kit::FactExtractionError::InvalidRequest(reason) => reason,
                        _ => "invalid finder router".to_string(),
                    })?;
                    // The level map as the package load reads it, after the router, with its refusal.
                    use fact_extraction_kit_providers::FactFinderPackage;
                    let map = FactFinderPackage::level_map(selector, level_map_pin.as_deref(), &router)
                        .map_err(|_| "invalid finder level map".to_string())?;
                    let resolution = match &map {
                        Some(map) => map.resolve(&levels, &router),
                        None => fact_extraction_kit::FactLevelResolution::unmapped(&levels, &router),
                    };
                    let report = FactFinderPackage::quality_level_report_for(map.as_ref(), router.mode, &resolution);
                    Ok((router, report))
                });
                match parsed {
                    Ok((router, report)) => { mode = router.mode; source = router.mode_source.name().to_string(); quality = report; }
                    Err(reason) => return unavailable(&reason),
                }
            }
            "arctic-cls-multihead-v1" => {}
            package::GLICLASS_V1_ARCHITECTURE => return unavailable(package::GLICLASS_V1_REFUSAL),
            package::FINDERS_V1_ARCHITECTURE => return unavailable(package::FINDERS_V1_REFUSAL),
            _ => return unavailable("unsupported selector architecture"),
        }
    }
    let cut = settings.judge_default_cut
        .map(|cut| format!("; default cut {} while the floor is unset", genius_locus_kit::fact_confidence_floor_text(cut)))
        .unwrap_or_default();
    vec![
        format!("Fact threshold mode: {} ({source})", mode.name()),
        format!("Fact judge: {} ({}{cut})", settings.judge_switch.name(), settings.judge_source.name()),
        format!("Fact quality levels: {quality}"),
    ]
}
