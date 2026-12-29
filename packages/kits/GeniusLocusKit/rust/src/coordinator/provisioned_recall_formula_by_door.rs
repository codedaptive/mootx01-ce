//! `provisioned_recall_formula_by_door`: Read the provisioned by-door selector word
//! (`recall_formula_by_door`, RECALL-PLAN-01 § 8.2) for a recall: the wing override when the frame
//! names a wing and the override is set, else the estate value.

use super::*;

/// Read the provisioned by-door selector word (`recall_formula_by_door`,
/// RECALL-PLAN-01 § 8.2) for a recall: the wing override when the frame
/// names a wing and the override is set, else the estate value. The value is
/// a decimal Int64 or a `0x`-prefixed hex word (its 64-bit pattern); an
/// absent or malformed value is `None` and the default formula applies.
pub(crate) fn provisioned_recall_formula_by_door(
    estate: &locus_kit::estate::Estate, frame: &RecallFrame,
) -> Option<i64> {
    use crate::recall_plan::RECALL_FORMULA_BY_DOOR_META_KEY as KEY;
    let read = |key: &str| -> Option<i64> {
        estate.meta(key).ok().flatten().and_then(|raw| crate::recall_plan::parse_by_door_word(&raw))
    };
    wing_scope(&frame.filter_chain)
        .and_then(|w| read(&format!("{KEY}.{w}")))
        .or_else(|| read(KEY))
}
