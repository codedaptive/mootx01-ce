/// Errors produced at chain-construction time; none are deferred to run time.
public enum AriaV2CallChainError: Error, Sendable, Equatable {
    case duplicateConcernName(String)
    case duplicateTransformPosition(Int)
    case duplicateIngressPosition(Int)
    case duplicateEgressPosition(Int)
}
