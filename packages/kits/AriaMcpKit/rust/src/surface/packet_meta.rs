/// Builds an incomplete [`crate::v2::render::V2ResultMeta`] for any
/// write-effect operation that must report a side effect without a
/// fully-resolved final state.
///
/// Live callers:
/// - `execute`
/// - `run_memory_mutation`
/// - `execute_vault_lifecycle`
/// - `execute_knowledge_journal`
/// - `execute_dream`
/// - `execute_migration_run`
/// - `execute_migration_confirm`
/// - `execute_contradiction_hunt`
/// - `execute_contradiction_proposal`
pub(super) fn packet_meta(
    base: &crate::v2::render::V2ResultMeta,
    effect: crate::v2::operation::V2OperationEffect,
) -> crate::v2::render::V2ResultMeta {
    crate::v2::render::V2ResultMeta::incomplete(
        base.build_id.clone(), base.capability_digest.clone(), effect,
    )
}
