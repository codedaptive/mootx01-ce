//! The argument a user-only refusal names (ARIA_MCP_SPEC §7.3).
//!
//! The three user-only refusals of the memory mutation service are
//! `invalid_argument` refusals: the caller asked for a value only the user may
//! use. Each names the argument at fault, so the refusal's `data` carries the
//! same `{code, path, message[, allowed]}` object a malformed argument does
//! (Swift's AriaV2MemoryMutations returns the same bytes).

mod user_only_activation_message;
// The function's file carries the function's name, so the module repeats its parent's.
#[allow(clippy::module_inception)]
mod user_only_refusal;

pub(crate) use user_only_activation_message::USER_ONLY_ACTIVATION_MESSAGE;
pub use user_only_refusal::user_only_refusal;
