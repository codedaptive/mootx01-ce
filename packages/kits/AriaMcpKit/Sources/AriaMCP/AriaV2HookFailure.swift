/// A record of a hook error that was contained by the chain.
///
/// The chain contains Swift `throw`s. It does not contain `fatalError` or
/// Objective-C exceptions, which are uncatchable at this level and propagate
/// normally.
public struct AriaV2HookFailure: Sendable {
    public enum Phase: Sendable, Equatable {
        case transform
        case ingress
        case egress
    }
    /// The concern whose hook threw.
    public let concernName: String
    /// Which chain the error occurred in.
    public let phase: Phase
    /// Human-readable description of the error, captured at containment time.
    public let errorDescription: String
}
