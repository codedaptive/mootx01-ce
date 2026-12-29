//! `contradiction_refusal`: the operational refusal of a contradiction operation.

pub(super) fn contradiction_refusal(
    tool: &str,
    code: &str,
    message: &str,
    retryable: bool,
    meta: &crate::v2::render::V2ResultMeta,
) -> serde_json::Value {
    crate::v2::render::refusal(tool, &crate::v2::render::V2OperationalRefusal {
        code: code.to_owned(), message: message.to_owned(), retryable, recovery: None,
    }, meta)
}
