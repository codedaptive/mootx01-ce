//! `render_knowledge_journal`: one knowledge-journal outcome as the selected
//! dispatcher answers it.

use super::*;

/// Render a knowledge-journal outcome as the selected dispatcher answers it.
/// A read replies with its data and operation-owned text; a write (file,
/// retire and review a fact, write the journal) replies with what its
/// confirmation builder keeps, given the call's `arguments`.
pub(crate) fn render_knowledge_journal(
    tool: &str,
    effect: crate::v2::operation::V2OperationEffect,
    result: Result<crate::v2::knowledge_journal::V2KnowledgeJournalResult, crate::v2::knowledge_journal::V2KnowledgeJournalError>,
    arguments: &serde_json::Value,
    meta: &crate::v2::render::V2ResultMeta,
) -> Result<serde_json::Value, JSONRPCError> {
    use crate::v2::knowledge_journal::V2KnowledgeJournalError;
    match result {
        Ok(result) => {
            let route = knowledge_journal_route::knowledge_journal_route(tool, &result);
            let (data, text) = route.reply(arguments, knowledge_journal_data(result));
            crate::v2::render::success(tool, &data, &packet_meta(meta, effect), &text).map_err(jsonrpc_internal)
        },
        // Mapped to stay wire-compatible with the Swift dispatcher: a refusal
        // keeps its own code; a JSON-RPC invalidParams error becomes
        // `invalid_argument`; anything else becomes `operation_failed`. The last
        // two are never retryable.
        Err(error) => {
            let (code, message, retryable) = match error {
                V2KnowledgeJournalError::Refused { code, message, retryable } => (code, message, retryable),
                V2KnowledgeJournalError::InvalidArgument { message, .. } => ("invalid_argument".to_owned(), message, false),
                V2KnowledgeJournalError::Failed(message) => ("operation_failed".to_owned(), message, false),
            };
            Ok(crate::v2::render::refusal(
                tool,
                &crate::v2::render::V2OperationalRefusal { code, message, retryable, recovery: None },
                &packet_meta(meta, effect),
            ))
        }
    }
}
