//! The two user-only refusal texts of the memory mutation service. One family
//! of constants of one purpose, so they share this file.

/// Refusal text for `moot_update_memory` mutation `accept` from a caller
/// other than the user.
pub const USER_ONLY_ACCEPT_MESSAGE: &str =
    "Memory acceptance is user-only: the authenticated caller may not use mutation 'accept'.";

/// Refusal text for a confirm of a proposed memory from a caller other than
/// the user.
pub const USER_ONLY_CONFIRM_MESSAGE: &str =
    "Confirming a proposed memory is user-only: the authenticated caller may confirm only a memory that is not a proposal.";
