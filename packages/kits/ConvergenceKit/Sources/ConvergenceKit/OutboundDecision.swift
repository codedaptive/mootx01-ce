import PersistenceKit

/// The observe-time verdict on one local change. A denial retracts an earlier
/// export (an update becomes a delete for every peer) or withholds a never
/// exported insert. An authorizer ERROR is not a denial: the change is
/// withheld and reported, never retracted, so a transient failure in the
/// authorizer cannot delete a row on other devices.
public enum OutboundDecision: Sendable {
    case send(TableChange)
    case withhold
    case withholdAfterError(any Error)
}
