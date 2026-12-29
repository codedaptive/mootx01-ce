/// Runner-stage recall validation carries only the operational refusal fields.
pub(super) fn recall_argument_refusal(tool: &str, error: crate::v2::codec::V2InvalidArgument, meta: &crate::v2::render::V2ResultMeta) -> serde_json::Value {
    crate::v2::render::refusal(tool, &crate::v2::render::V2OperationalRefusal {
        code: "invalid_argument".to_owned(), message: error.message,
        retryable: false, recovery: None,
    }, meta)
}
