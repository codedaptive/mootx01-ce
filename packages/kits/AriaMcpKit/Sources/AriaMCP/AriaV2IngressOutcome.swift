import AriaMCPWire
import ServingLib

/// Result of running the ingress (record) chain.
public struct AriaV2IngressOutcome: Sendable {
    /// The final arguments after all successful ingress mutations.
    public let arguments: JSONValue
    /// Per-concern state, keyed by concern name. Only present for concerns
    /// whose ingress hook succeeded and returned non-nil state.
    public let state: [String: JSONValue]
    /// Names of concerns whose ingress hook threw.
    public let failedConcerns: Set<String>
    /// Failure records in hook-execution order.
    public let failures: [AriaV2HookFailure]
}
