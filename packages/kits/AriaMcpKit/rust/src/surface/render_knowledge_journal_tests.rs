// codechi:test zit
use crate::v2::{knowledge_journal::V2KnowledgeJournalError, operation::V2OperationEffect, render::V2ResultMeta};
use super::render_knowledge_journal;

#[test]
fn lower_failure_renders_as_nonretryable_operation_failed() {
    let result = render_knowledge_journal(
        "moot_read_journal", V2OperationEffect::Read,
        Err(V2KnowledgeJournalError::Failed("unavailable".into())),
        &serde_json::json!({}),
        &V2ResultMeta::incomplete("test", "digest", V2OperationEffect::Read),
    ).unwrap();
    assert_eq!(result["isError"], true);
    assert_eq!(result["structuredContent"]["error"]["code"], "operation_failed");
    assert_eq!(result["structuredContent"]["error"]["retryable"], false);
}
