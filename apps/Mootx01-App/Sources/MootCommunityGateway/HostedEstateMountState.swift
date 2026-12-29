/// The mount state reported for a hosted estate, including future wire values.
public enum HostedEstateMountState: Sendable, Equatable {
    /// The estate is mounted.
    case mounted
    /// The estate is quiesced.
    case quiesced
    /// The estate is draining.
    case draining
    /// The estate is closed.
    case closed
    /// The estate is unmounted.
    case unmounted
    /// A state this client does not recognize; presentation must not echo it.
    case unrecognized(String)

    /// Decode a mount state without discarding an unknown wire value.
    public init(wireValue: String) {
        switch wireValue {
        case "mounted": self = .mounted
        case "quiesced": self = .quiesced
        case "draining": self = .draining
        case "closed": self = .closed
        case "unmounted": self = .unmounted
        default: self = .unrecognized(wireValue)
        }
    }
}
