//! `core_memory_estate_refusal`: the refusal of a core-memory call that names an estate other than the default.

use super::*;

pub(super) fn core_memory_estate_refusal(
    estate_id: Option<Uuid>,
    registry: &crate::estate_registry::EstateRegistry,
    tool: &str,
    meta: &crate::v2::render::V2ResultMeta,
) -> Option<serde_json::Value> {
    if estate_id.is_none_or(|id| id == registry.default.estate_id) {
        return None;
    }
    Some(crate::v2::render::refusal(
        tool,
        &crate::v2::render::V2OperationalRefusal {
            code: "invalid_argument".to_owned(),
            message: "The requested estate is not available to this caller.".to_owned(),
            retryable: false,
            recovery: None,
        }, meta,
    ))
}
