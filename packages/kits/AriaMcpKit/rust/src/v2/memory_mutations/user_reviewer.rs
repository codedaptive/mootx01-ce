//! `USER_REVIEWER`: the name the user's audit records carry.

/// The name the user's audit records carry (`V2CallerBinding::audit_name`).
/// A caller named this is not the user: only `V2CallerBinding::User` is.
pub const USER_REVIEWER: &str = "user";
