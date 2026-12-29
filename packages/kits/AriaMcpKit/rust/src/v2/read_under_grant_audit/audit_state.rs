use std::collections::BTreeSet;

/// The audit outcome of every id seen so far, shared by `admit` and
/// `admit_with_rerun`.
#[derive(Default)]
pub(super) struct AuditState {
    pub(super) passed: BTreeSet<String>,
    pub(super) failed: BTreeSet<String>,
    pub(super) lines: Vec<String>,
}
