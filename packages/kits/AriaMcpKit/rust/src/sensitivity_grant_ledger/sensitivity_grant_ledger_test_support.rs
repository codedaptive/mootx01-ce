//! The fixed-UTC zone rule the ledger's lifecycle and boundary tests share.

/// Fixed-UTC zone rule. Used by the tests whose subject is grant lifecycle
/// rather than timezone resolution, so their boundaries do not depend on
/// the machine running them.
pub(super) fn utc(_epoch_secs: i64) -> i64 {
    0
}
