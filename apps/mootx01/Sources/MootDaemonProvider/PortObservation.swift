/// What holds — or fails to hold — TCP port 4242. Deliberately incapable of
/// electing a winner; it exists so a squatter can be REPORTED.
public enum PortObservation: String, Sendable, Equatable {
    case unbound
    /// The bound process is the authenticated lock owner.
    case verifiedOwner = "verified-owner"
    /// Something is bound that cannot be authenticated.
    case unverifiedHolder = "unverified-holder"
}
