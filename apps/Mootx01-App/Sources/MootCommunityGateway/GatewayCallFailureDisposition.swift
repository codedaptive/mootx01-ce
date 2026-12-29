/// Where a failed call was determined.
///
/// `.notSent` proves the request never left the app. A transport failure does
/// not prove whether the daemon applied a mutation: the response can be lost
/// after commit. Recovering callers use this value to replay reads while
/// returning an explicit ambiguous outcome for writes.
public enum GatewayCallFailureDisposition: Sendable, Equatable {
    case none
    case server
    /// No request left the app because no admitted caller could send it.
    case notSent
    case transport
    case ambiguous
}
