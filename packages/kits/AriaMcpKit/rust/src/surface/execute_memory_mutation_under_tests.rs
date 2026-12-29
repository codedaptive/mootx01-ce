// codechi:test rit
use super::{execute_memory_mutation_under, MemoryMutationRequest};
use crate::{estate_posture::EstatePosture, estate_registry::EstateRegistry, surfaced_recall_ledger::SurfacedRecallLedger, v2::{caller_binding::V2CallerBinding, memory_mutations::V2ConfirmMemoryRequest, operation::V2OperationEffect, render::V2ResultMeta}};
use locus_kit::adjectives::AdjectiveSensitivity;
use uuid::Uuid;

#[test]
fn missing_memory_maps_to_nonretryable_not_found() {
    let registry = EstateRegistry::new_inmemory();
    let result = execute_memory_mutation_under(
        MemoryMutationRequest::Confirm(V2ConfirmMemoryRequest { memory_id: Uuid::nil(), estate_id: None }),
        &serde_json::json!({"memory_id": Uuid::nil().to_string()}),
        &registry, V2CallerBinding::Named(registry.server_identity.clone()),
        &V2ResultMeta::incomplete("test", "digest", V2OperationEffect::Write),
        1_700_000_000_000, EstatePosture::Live, &SurfacedRecallLedger::new(), AdjectiveSensitivity::Elevated,
    ).unwrap();
    assert_eq!(result["isError"], true);
    assert_eq!(result["structuredContent"]["error"]["code"], "memory_not_found");
    assert_eq!(result["structuredContent"]["error"]["retryable"], false);
}
