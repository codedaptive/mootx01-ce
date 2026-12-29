use super::*;

/// Run one memory mutation and reply with its write confirmation, fed the
/// call's `arguments`. The public lane runs it as a caller named by the
/// server identity, never as the user, whatever that identity spells.
pub(super) fn run_memory_mutation(
    request: MemoryMutationRequest,
    arguments: &serde_json::Value,
    registry: &crate::estate_registry::EstateRegistry,
    meta: &crate::v2::render::V2ResultMeta,
    now_millis: i64,
    posture: crate::estate_posture::EstatePosture,
    surfaced_recall_ledger: &crate::surfaced_recall_ledger::SurfacedRecallLedger,
    sensitivity_ledger: &crate::sensitivity_grant_ledger::SensitivityGrantLedger,
) -> Result<serde_json::Value, JSONRPCError> {
    execute_memory_mutation_under(
        request, arguments, registry,
        crate::v2::caller_binding::V2CallerBinding::Named(registry.server_identity.clone()),
        meta, now_millis, posture, surfaced_recall_ledger,
        sensitivity_ledger.ceiling_sensitivity(now_millis)
            .unwrap_or(locus_kit::adjectives::AdjectiveSensitivity::Elevated),
    )
}
