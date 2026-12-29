import AriaMCPWire
import ServingLib

/// The outcome of a gate hook. The return type makes the wrong thing
/// unrepresentable — a transform cannot halt, and a gate cannot silently pass
/// through without a decision.
public enum AriaV2EgressDecision: Sendable {
    /// Gate passed: this result continues to the next egress hook.
    case pass(JSONValue)
    /// Gate fired: this result becomes the final result and no later egress
    /// hook runs.
    case halt(JSONValue)
}
