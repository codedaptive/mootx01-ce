//! `FactFinderLoopParameters`: the loop's 13 blanks, read from `finder_loop.json`.
use super::parameter_checks::{check_names, count, is_python_space, mode, number, parameter_refusal};
use super::{FactFinderDropRule, FactFinderPeakMode, FactFinderShrinkSides};
use fact_extraction_kit::{json_has_duplicate_keys, json_is_well_formed, FactExtractionError};
use serde_json::Value;

/// The loop's 13 blanks, every one required. Swift: `FactFinderLoopParameters`.
#[derive(Clone, Debug, PartialEq)]
pub struct FactFinderLoopParameters {
    pub reference_commit: String,
    /// Finder window width in finder tokens.
    pub window_tokens: usize,
    /// Words between the starts of two first-wave windows.
    pub step_words: usize,
    /// Words one shrink step removes.
    pub trim_words: usize,
    /// The whole rendered prompt's budget in extractor tokens.
    pub payload_budget: usize,
    /// Targets per payload.
    pub max_targets: usize,
    pub peak_mode: FactFinderPeakMode,
    pub peak_height: f64,
    pub peak_prominence: f64,
    pub peak_z: f64,
    pub shrink_sides: FactFinderShrinkSides,
    pub drop_rule: FactFinderDropRule,
    /// The sharp-drop threshold.
    pub drop: f64,
}

impl FactFinderLoopParameters {
    /// Parses a PARAMS.json-shaped object. The first failing check wins, in
    /// this order, each an `InvalidRequest` starting "invalid finder loop
    /// parameters: ": not a well-formed object (or a repeated key); unknown
    /// and unfilled (missing or null) blanks; the five counts as integer
    /// literals at least 1; the commit as a string that is not all
    /// whitespace; the four numbers; `drop` not negative; the three modes.
    pub fn from_json(bytes: &[u8]) -> Result<Self, FactExtractionError> {
        if !json_is_well_formed(bytes) || json_has_duplicate_keys(bytes) {
            return Err(parameter_refusal("not a well-formed JSON object"));
        }
        let Ok(Value::Object(values)) = serde_json::from_slice::<Value>(bytes) else {
            return Err(parameter_refusal("not a well-formed JSON object"));
        };
        check_names(&values)?;
        let window_tokens = count(&values, "window_tokens")?;
        let step_words = count(&values, "step_words")?;
        let trim_words = count(&values, "trim_words")?;
        let payload_budget = count(&values, "payload_budget")?;
        let max_targets = count(&values, "max_targets")?;
        let reference_commit = values
            .get("reference_commit")
            .and_then(Value::as_str)
            .filter(|commit| commit.chars().any(|c| !is_python_space(c)))
            .ok_or_else(|| parameter_refusal("reference_commit must be a non-empty string"))?;
        let drop = number(&values, "drop")?;
        let peak_height = number(&values, "peak_height")?;
        let peak_prominence = number(&values, "peak_prominence")?;
        let peak_z = number(&values, "peak_z")?;
        if drop < 0.0 || drop.is_nan() {
            return Err(parameter_refusal("drop must not be negative or NaN"));
        }
        Ok(Self {
            reference_commit: reference_commit.to_string(),
            window_tokens,
            step_words,
            trim_words,
            payload_budget,
            max_targets,
            peak_mode: mode(&values, "peak_mode", &[("height", FactFinderPeakMode::Height), ("zscore", FactFinderPeakMode::Zscore)])?,
            peak_height,
            peak_prominence,
            peak_z,
            shrink_sides: mode(
                &values,
                "shrink_sides",
                &[("left", FactFinderShrinkSides::Left), ("right", FactFinderShrinkSides::Right), ("both", FactFinderShrinkSides::Both)],
            )?,
            drop_rule: mode(&values, "drop_rule", &[("step", FactFinderDropRule::Step), ("peak", FactFinderDropRule::Peak)])?,
            drop,
        })
    }
}
