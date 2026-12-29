/// Where a failed call's failure came from. All three origins arrive as an
/// error result, so the origin is the only thing that tells them apart.
public enum IntentCallFailureOrigin: Sendable, Equatable {
    /// The substrate or the ARIA surface answered and declined the operation.
    case substrate
    /// No answer arrived: the connection was lost, the call timed out, or the
    /// outcome is unknown. The operation may or may not have happened.
    case transport
    /// The call provably never left the app (R-133): no connection was open,
    /// so nothing was sent and the outcome is known: nothing happened. Kept
    /// apart from `.transport` so a surface never says an operation may have
    /// run when it cannot have.
    case notSent
}
