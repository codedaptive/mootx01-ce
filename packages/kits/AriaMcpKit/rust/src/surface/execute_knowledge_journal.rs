//! `execute_knowledge_journal`: one knowledge-journal request on the public lane, run and rendered.

use super::*;

pub(super) fn execute_knowledge_journal(
    request: KnowledgeJournalRequest,
    arguments: &serde_json::Value,
    registry: &crate::estate_registry::EstateRegistry,
    sensitivity_ledger: &crate::sensitivity_grant_ledger::SensitivityGrantLedger,
    meta: &crate::v2::render::V2ResultMeta,
    now_millis: i64,
) -> Result<serde_json::Value, JSONRPCError> {
    let live_grant = sensitivity_ledger.live_grant(now_millis);
    let (tool, effect, result) = knowledge_journal_outcome(
        request, registry, &registry.server_identity,
        live_grant.map_or(locus_kit::adjectives::AdjectiveSensitivity::Elevated, |(sensitivity, _)| sensitivity),
        live_grant.map(|(_, grant_id)| grant_id),
        now_millis,
    );
    render_knowledge_journal(tool, effect, result, arguments, meta)
}
