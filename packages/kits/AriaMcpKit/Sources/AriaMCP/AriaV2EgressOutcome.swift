import AriaMCPWire
import ServingLib

/// Result of running the egress chain.
public struct AriaV2EgressOutcome: Sendable {
    /// The final result after all egress hooks ran (or the chain halted).
    public let result: JSONValue
    /// Whether and why the egress chain was cut short.
    public let halt: AriaV2HaltReason
    /// Failure records in hook-execution order.
    public let failures: [AriaV2HookFailure]
}
