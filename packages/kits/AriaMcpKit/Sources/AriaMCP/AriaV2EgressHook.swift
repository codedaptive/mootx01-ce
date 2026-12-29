import AriaMCPWire
import ServingLib

/// Two kinds of egress hook. The enum is the only representation — there is
/// no `isGate` boolean.
///
/// - A `transform` hook returns a new result. It cannot halt the chain.
/// - A `gate` hook returns a decision. A `halt` decision ends the chain
///   immediately and returns that payload as the result.
public enum AriaV2EgressHook: Sendable {
    case transform(@Sendable (String, JSONValue, JSONValue?) async throws -> JSONValue)
    case gate(@Sendable (String, JSONValue, JSONValue?) async throws -> AriaV2EgressDecision)
}
