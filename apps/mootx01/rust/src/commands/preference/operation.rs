//! commands/preference/operation.rs — the three `preference` operations.

/// The three operations, with `key` and `value` still as the user typed them
/// so a refusal can quote the offending text.
pub(super) enum Operation {
    List,
    Get { key: String },
    Set { key: String, value: String },
}
