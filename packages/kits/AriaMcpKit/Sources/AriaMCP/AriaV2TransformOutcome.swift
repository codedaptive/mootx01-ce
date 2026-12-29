import AriaMCPWire
import ServingLib

/// Result of running the transform chain.
public struct AriaV2TransformOutcome: Sendable {
    /// The final arguments after all successful pre-decode mutations.
    public let arguments: JSONValue
    /// Failure records in hook-execution order.
    public let failures: [AriaV2HookFailure]
}
