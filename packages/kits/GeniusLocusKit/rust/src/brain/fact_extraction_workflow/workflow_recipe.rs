// `workflow_recipe`: the host recipe id for an extractor activation.

use fact_extraction_kit::FactExtractorModelSpec;

use super::{workflow_recipe_source, RecipeIdentity};
use crate::derivations::DerivationIdentity;

/// The host recipe id for `base`: the root (`base` up to any
/// `|fact-workflow-v2|` marker, so re-wrapping an id is a no-op), the marker,
/// and the SHA-256 (lowercase hex) of `workflow_recipe_source`. The id names
/// this port's formula, which carries three behaviours and a qualifier template
/// catalog, so the ids differ across ports by design (2S21j Q2 A).
pub(in crate::brain) fn workflow_recipe(base: &str, spec: &FactExtractorModelSpec, identity: &RecipeIdentity<'_>) -> String {
    let marker = "|fact-workflow-v2|";
    let root = base.split(marker).next().unwrap_or(base);
    format!("{root}{marker}{}", DerivationIdentity::raw_digest(&workflow_recipe_source(spec, identity)))
}
