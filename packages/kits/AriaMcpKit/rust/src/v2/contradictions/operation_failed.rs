//! The `operation_failed` refusal constructor for contradiction proposals.

impl super::V2ContradictionProposalRefusal {
    /// A storage fault, kept apart from `stale`: no candidate changed, so rerunning the hunt won't fix it.
    pub(super) fn operation_failed(message: String) -> Self {
        Self { code: "operation_failed", message, retryable: false, recovery: super::CONTRADICTION_HUNT_TOOL }
    }
}

#[cfg(test)]
#[path = "operation_failed_tests.rs"]
mod tests;
