//! frozen_refusal.rs — the one frozen gate by tool name.

use crate::v2::render::V2OperationalRefusal;

use super::EstatePosture;

impl EstatePosture {
    /// The refusal a frozen serve returns for `tool`, or `None` when the call
    /// may run: `Some` exactly when the posture is frozen and the mutation
    /// inventory lists `tool` in its refused set (`is_frozen_refused`). Twin of
    /// Swift `EstatePosture.frozenRefusal(tool:)`
    /// (Sources/AriaMCP/EstatePosture+FrozenRefusal.swift). The public
    /// dispatcher and the first-party provider both gate through it, so every
    /// lane refuses the same set with the same bytes.
    pub(crate) fn frozen_refusal(self, tool: &str) -> Option<V2OperationalRefusal> {
        (self.is_frozen() && crate::tool_mutation_inventory::is_frozen_refused(tool)).then(|| V2OperationalRefusal {
            code: "estate_frozen".to_owned(),
            message: Self::refusal_message(tool),
            retryable: false,
            recovery: None,
        })
    }
}
