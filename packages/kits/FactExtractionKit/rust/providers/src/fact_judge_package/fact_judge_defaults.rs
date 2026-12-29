use super::JUDGE_MANIFEST_NAME;
use std::path::Path;

/// The judge manifest's optional defaults: `default_switch`
/// (`on` or `off`), the judge stage's state when the estate setting
/// `fact_extraction.judge` is absent, and `default_cut` (a number in 0...1),
/// the confidence floor the judge's scores are cut at while the estate's
/// `fact_confidence_floor` is unset. Absent fields leave the stage off and
/// the floor at its default. Swift: `FactJudgeDefaults`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FactJudgeDefaults {
    /// `default_switch`: the stage's state when `fact_extraction.judge` is
    /// absent; `None` when the manifest declares none (the stage is then off).
    pub judge_switch: Option<fact_extraction_kit::FactJudgeSwitch>,
    /// `default_cut`: the floor while the estate's floor is unset and the
    /// stage runs; `None` when the manifest declares none.
    pub cut: Option<f64>,
}

impl FactJudgeDefaults {
    /// The defaults a judge package's manifest declares, read without
    /// validating the rest of the package (the activation reads them to
    /// settle the switch before it loads the package; the load validates
    /// them again). Refusals, with Swift's texts: "judge manifest is
    /// unreadable", "judge manifest is invalid" (not a JSON object, or a key
    /// repeated),
    /// "judge manifest default_switch must be on or off", "judge manifest
    /// default_cut must be a number from 0 to 1".
    pub fn declared(directory: &Path) -> Result<Self, &'static str> {
        let bytes = std::fs::read(directory.join(JUDGE_MANIFEST_NAME)).map_err(|_| "judge manifest is unreadable")?;
        Self::from_manifest(&bytes)
    }

    pub(super) fn from_manifest(bytes: &[u8]) -> Result<Self, &'static str> {
        if !fact_extraction_kit::json_is_well_formed(bytes) {
            return Err("judge manifest is invalid");
        }
        let root: serde_json::Value = serde_json::from_slice(bytes).map_err(|_| "judge manifest is invalid")?;
        // A repeated key would read as its last value here and its first in Swift, so the two ports would
        // run different switches; both refuse it.
        if fact_extraction_kit::json_has_duplicate_keys(bytes) {
            return Err("judge manifest is invalid");
        }
        let root = root.as_object().ok_or("judge manifest is invalid")?;
        let judge_switch = match root.get("default_switch") {
            None => None,
            Some(value) => Some(value.as_str().and_then(fact_extraction_kit::FactJudgeSwitch::parse)
                .ok_or("judge manifest default_switch must be on or off")?),
        };
        let cut = match root.get("default_cut") {
            None => None,
            // A JSON number only (serde reads `true` as a bool, never a number), finite and in [0, 1].
            // `+ 0.0` turns -0 into 0, as Swift does, so both ports print and compare one value.
            Some(value) => Some(value.as_f64().filter(|cut| cut.is_finite() && (0.0..=1.0).contains(cut))
                .ok_or("judge manifest default_cut must be a number from 0 to 1")? + 0.0),
        };
        Ok(Self { judge_switch, cut })
    }
}
