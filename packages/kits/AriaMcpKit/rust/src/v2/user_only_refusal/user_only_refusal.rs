//! The invalid argument a user-only refusal names, by error and tool.

use crate::v2::codec::V2InvalidArgument;
use crate::v2::memory_mutations::{
    V2MemoryMutationError, CONFIRM_MEMORY_TOOL, REVIEW_TUNNEL_TOOL, UPDATE_MEMORY_TOOL,
};
use crate::v2::memory_user_only_gate::{USER_ONLY_ACCEPT_MESSAGE, USER_ONLY_CONFIRM_MESSAGE};

use super::USER_ONLY_ACTIVATION_MESSAGE;

/// The invalid argument behind `error` when `tool` raised it: `$.mutation` for
/// an update's accept or confirm, `$.memory_id` for a confirm, and
/// `$.decision` (allowed `endorse`, `reject`) for a review. `None` for every
/// other error, and for a tool that does not raise the error.
pub fn user_only_refusal(error: &V2MemoryMutationError, tool: &str) -> Option<V2InvalidArgument> {
    match (error, tool) {
        (V2MemoryMutationError::UserOnlyAccept, UPDATE_MEMORY_TOOL) => {
            Some(V2InvalidArgument::new("mutation", USER_ONLY_ACCEPT_MESSAGE))
        }
        (V2MemoryMutationError::UserOnlyConfirm, UPDATE_MEMORY_TOOL) => {
            Some(V2InvalidArgument::new("mutation", USER_ONLY_CONFIRM_MESSAGE))
        }
        (V2MemoryMutationError::UserOnlyConfirm, CONFIRM_MEMORY_TOOL) => {
            Some(V2InvalidArgument::new("memory_id", USER_ONLY_CONFIRM_MESSAGE))
        }
        (V2MemoryMutationError::UserOnlyActivation, REVIEW_TUNNEL_TOOL) => Some(
            V2InvalidArgument::new("decision", USER_ONLY_ACTIVATION_MESSAGE)
                .allowed(["endorse".to_owned(), "reject".to_owned()]),
        ),
        _ => None,
    }
}
