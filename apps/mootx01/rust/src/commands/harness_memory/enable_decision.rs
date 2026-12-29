use super::*;

#[derive(Debug, PartialEq)]
pub(super) enum EnableDecision {
    Cancelled,
    Proceed(Value),
}
