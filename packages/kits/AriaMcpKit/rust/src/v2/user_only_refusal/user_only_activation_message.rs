//! `USER_ONLY_ACTIVATION_MESSAGE`: the refusal text of a tunnel accept from a
//! caller other than the user.

/// Refusal text for a `moot_review_tunnel` accept from a caller other than
/// the user (Swift's wording, byte for byte).
pub(crate) const USER_ONLY_ACTIVATION_MESSAGE: &str =
    "Edge activation is user-only: the authenticated reviewer may use 'endorse' or 'reject'.";
