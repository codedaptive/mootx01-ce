// codechi:test zit
use aria_mcp::v2::{
    memory_mutations::{V2MemoryMutationError, V2MemoryMutationOperation, UPDATE_MEMORY_TOOL, CONFIRM_MEMORY_TOOL, REVIEW_TUNNEL_TOOL},
    user_only_refusal::user_only_refusal,
};
use serde_json::json;

#[test]
fn user_only_refusal_update_accept_data() {
    assert_eq!(user_only_refusal(&V2MemoryMutationError::UserOnlyAccept, UPDATE_MEMORY_TOOL).map(|e| e.data()),
        Some(json!({"code": "invalid_argument", "path": "$.mutation", "message": "Memory acceptance is user-only: the authenticated caller may not use mutation 'accept'."})));
}

#[test]
fn user_only_refusal_update_confirm_data() {
    assert_eq!(user_only_refusal(&V2MemoryMutationError::UserOnlyConfirm, UPDATE_MEMORY_TOOL).map(|e| e.data()),
        Some(json!({"code": "invalid_argument", "path": "$.mutation", "message": "Confirming a proposed memory is user-only: the authenticated caller may confirm only a memory that is not a proposal."})));
}

#[test]
fn user_only_refusal_confirm_tool_data() {
    assert_eq!(user_only_refusal(&V2MemoryMutationError::UserOnlyConfirm, CONFIRM_MEMORY_TOOL).map(|e| e.data()),
        Some(json!({"code": "invalid_argument", "path": "$.memory_id", "message": "Confirming a proposed memory is user-only: the authenticated caller may confirm only a memory that is not a proposal."})));
}

#[test]
fn user_only_refusal_review_data() {
    assert_eq!(user_only_refusal(&V2MemoryMutationError::UserOnlyActivation, REVIEW_TUNNEL_TOOL).map(|e| e.data()),
        Some(json!({"code": "invalid_argument", "path": "$.decision", "message": "Edge activation is user-only: the authenticated reviewer may use 'endorse' or 'reject'.", "allowed": ["endorse", "reject"]})));
}

#[test]
fn user_only_refusal_other_errors_are_none() {
    for error in [
        V2MemoryMutationError::NotFound,
        V2MemoryMutationError::GateRefused("gate".to_owned()),
        V2MemoryMutationError::AdmissionRefused,
        V2MemoryMutationError::Unavailable,
        V2MemoryMutationError::OutcomeUnverified(V2MemoryMutationOperation::UpdateMemory),
        V2MemoryMutationError::EverAcceptedRefused,
    ] {
        for tool in [UPDATE_MEMORY_TOOL, CONFIRM_MEMORY_TOOL, REVIEW_TUNNEL_TOOL] {
            assert_eq!(user_only_refusal(&error, tool).map(|e| e.data()), None, "{error:?} on {tool}");
        }
    }
}
