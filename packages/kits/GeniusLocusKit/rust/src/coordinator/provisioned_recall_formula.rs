//! `RECALL_FORMULA_META_KEY`: The estate-manifest key naming the Ranker formula every scored recall
//! on the estate applies when the request's Shape names none; `recall_formula.<wing>` overrides it
//! for recalls whose frame names that wing.
//! `RECALL_FORMULA_PARAMS_META_KEY`: The formula parameter table (a JSON object of numbers);
//! `recall_formula_params.<wing>` overrides it per wing.
//! `provisioned_recall_formula`: Read the provisioned Ranker formula and parameter table for a
//! recall: the wing override when the frame names a wing and the override is set, else the estate
//! value.

use super::*;

/// The estate-manifest key naming the Ranker formula every scored recall on
/// the estate applies when the request's Shape names none;
/// `recall_formula.<wing>` overrides it for recalls whose frame names that
/// wing.
pub const RECALL_FORMULA_META_KEY: &str = "recall_formula";

/// The formula parameter table (a JSON object of numbers);
/// `recall_formula_params.<wing>` overrides it per wing.
pub const RECALL_FORMULA_PARAMS_META_KEY: &str = "recall_formula_params";

/// Read the provisioned Ranker formula and parameter table for a recall: the
/// wing override when the frame names a wing and the override is set, else
/// the estate value. An unknown name or malformed JSON fails quiet (None /
/// empty).
pub(crate) fn provisioned_recall_formula(
    estate: &locus_kit::estate::Estate, frame: &RecallFrame,
) -> (Option<crate::recall_ranker::RecallFormula>, HashMap<String, f32>) {
    let wing = wing_scope(&frame.filter_chain);
    let read = |key: &str| -> Option<String> { estate.meta(key).ok().flatten() };
    let mut formula = wing.as_ref()
        .and_then(|w| read(&format!("{RECALL_FORMULA_META_KEY}.{w}")))
        .and_then(|raw| crate::recall_ranker::RecallFormula::parse(&raw));
    if formula.is_none() {
        formula = read(RECALL_FORMULA_META_KEY).and_then(|raw| crate::recall_ranker::RecallFormula::parse(&raw));
    }
    let table = |key: &str| -> Option<HashMap<String, f32>> {
        read(key).and_then(|json| serde_json::from_str(&json).ok())
    };
    let parameters = wing.as_ref()
        .and_then(|w| table(&format!("{RECALL_FORMULA_PARAMS_META_KEY}.{w}")))
        .or_else(|| table(RECALL_FORMULA_PARAMS_META_KEY))
        .unwrap_or_default();
    (formula, parameters)
}
