/// Why (and by whom) the egress chain stopped early, if it did.
public enum AriaV2HaltReason: Sendable, Equatable {
    /// The chain ran to completion with no gate intervention.
    case none
    /// A gate hook returned `.halt`; `concern` names it.
    case gateFired(String)
    /// A gate hook threw; `concern` names it. Fail-closed: the chain halted
    /// even though the gate never produced a decision.
    case gateFailed(String)
}
