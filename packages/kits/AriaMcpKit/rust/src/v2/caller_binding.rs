//! `V2CallerBinding`: who a memory mutation runs as.

use super::memory_mutations::USER_REVIEWER;
use super::trusted_user::TrustedUser;

/// The caller a memory mutation runs as, chosen by the entry point for one
/// operation. The user-only checks (update accept, confirm of a proposal,
/// review accept, and the routing of a review reject) pass only `User`; a
/// `Named` caller is never the user, whatever its name spells.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum V2CallerBinding {
    /// The user, issued by this crate.
    User(TrustedUser),
    /// Any other caller, by the name its audit records carry: the server
    /// identity on the public lane, the provider name on the manager lane.
    Named(String),
}

impl V2CallerBinding {
    /// Whether the caller is the user: true only for `User`.
    pub fn is_user(&self) -> bool {
        matches!(self, V2CallerBinding::User(_))
    }

    /// The name the caller's audit records carry: `USER_REVIEWER` for the
    /// user, the name for a named caller.
    pub fn audit_name(&self) -> &str {
        match self {
            V2CallerBinding::User(_) => USER_REVIEWER,
            V2CallerBinding::Named(name) => name,
        }
    }
}

#[cfg(test)]
#[path = "caller_binding_tests.rs"]
mod tests;
