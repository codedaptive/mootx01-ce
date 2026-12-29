use serde_json::Value as SjValue;

/// The outcome of a gate hook.  The return type makes the wrong thing
/// unrepresentable — a transform cannot halt, and a gate cannot silently pass
/// through without a decision.
pub enum V2EgressDecision {
    /// Gate passed: this result continues to the next egress hook.
    Pass(SjValue),
    /// Gate fired: this result becomes the final result and no later egress
    /// hook runs.
    Halt(SjValue),
}
