use super::*;

#[derive(Debug, PartialEq)]
pub(super) enum DisableDecision {
    NotEnabled,
    Cancelled,
    Proceed(Value),
}
