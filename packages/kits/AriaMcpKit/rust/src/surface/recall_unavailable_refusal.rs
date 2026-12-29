/// A lower read failure on any recall operation (and on a selected-signal
/// lens) is this one refusal, as Swift `AriaV2RecallLensService.execute`
/// renders it (INTERFACE `moot_recall_shaped` and `moot_recall_composed`
/// Errors). Not retryable: the same call on the same estate fails again.
pub(super) fn recall_unavailable_refusal(tool: &str, meta: &crate::v2::render::V2ResultMeta) -> serde_json::Value {
    crate::v2::render::refusal(tool, &crate::v2::render::V2OperationalRefusal {
        code: "recall_unavailable".to_owned(),
        message: "The requested recall or lens operation is unavailable in the selected estate.".to_owned(),
        retryable: false,
        recovery: None,
    }, meta)
}
