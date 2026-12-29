/// Why (and by whom) the egress chain stopped early, if it did.
#[derive(Debug, PartialEq, Eq)]
pub enum V2HaltReason {
    /// The chain ran to completion with no gate intervention.
    None,
    /// A gate hook returned [`V2EgressDecision::Halt`](super::V2EgressDecision::Halt);
    /// `concern` names it.
    GateFired(String),
    /// A gate hook returned `Err`; `concern` names it.  Fail-closed: the chain
    /// halted even though the gate never produced a decision.
    GateFailed(String),
}
