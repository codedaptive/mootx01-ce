//! `V2MemoryMutationError`: every refusal of the memory mutation service.

use super::V2MemoryMutationOperation;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum V2MemoryMutationError {
    /// The mutation cannot be applied, or the estate is unreachable. Rendered
    /// as the `mutation_unavailable` operational refusal.
    Unavailable,
    /// The estate's lifecycle gate refused the mutation for the row's current
    /// state (for example `active --reject-->`). Carries the actionable phrase
    /// from the shared gate table ("contest failed: …", or the ever-accepted
    /// reject text). Rendered as the `gate_refused` refusal, not retryable.
    GateRefused(String),
    /// `V2MemoryMutationAuthority::admit` refused, before the target and
    /// sensitivity were resolved. The surface's authority refuses only a
    /// foreign `estate_id`, so this is rendered as `invalid_argument`, not
    /// retryable (ARIA_MCP_SPEC §7.3).
    AdmissionRefused,
    /// The mutation landed but the readback confirmation failed.
    OutcomeUnverified(V2MemoryMutationOperation),
    /// No row matched the requested ID, OR the row exists but sits above the
    /// caller's sensitivity ceiling.  Both conditions produce this variant so
    /// neither can be distinguished by the caller (oracle-closure).
    NotFound,
    /// The erase target was ever accepted (LOCUSKIT_SPEC § S-3): an agent
    /// confirmation never erases it. Rendered as the
    /// `gate_refused` refusal with `interface_tools::EVER_ACCEPTED_ERASE_MESSAGE`.
    /// Reached only after the target resolved inside the caller's sensitivity
    /// ceiling.
    EverAcceptedRefused,
    /// An accept from a caller binding that is not the user: edge
    /// activation is user-only. Raised after estate admission and before any
    /// tunnel lookup, as Swift does. Rendered as the `invalid_argument`
    /// refusal, not retryable.
    UserOnlyActivation,
    /// An update with mutation `accept` from a caller binding that is not
    /// the user: memory acceptance is user-only. Raised after estate
    /// admission and before the memory is resolved. Rendered as the
    /// `invalid_argument` refusal with
    /// `memory_user_only_gate::USER_ONLY_ACCEPT_MESSAGE`, not retryable.
    UserOnlyAccept,
    /// A confirm (the confirm tool, or update mutation `confirm`) of a
    /// proposal from a caller binding that is not the user. Raised
    /// after the memory resolved inside the caller's ceiling. Rendered as the
    /// `invalid_argument` refusal with
    /// `memory_user_only_gate::USER_ONLY_CONFIRM_MESSAGE`, not retryable.
    UserOnlyConfirm,
}
