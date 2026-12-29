/// The duty state reported for a hosted estate, including future wire values.
public enum HostedEstateDutyState: Sendable, Equatable {
    /// The estate's duties have not started.
    case notStarted
    /// The estate's duties are starting.
    case starting
    /// The estate's duties are running.
    case running
    /// The estate's duties have stopped.
    case stopped
    /// The estate is not hosted for duties.
    case unhosted
    /// A state this client does not recognize; presentation must not echo it.
    case unrecognized(String)

    /// Decode a duty state without discarding an unknown wire value.
    public init(wireValue: String) {
        switch wireValue {
        case "notStarted": self = .notStarted
        case "starting": self = .starting
        case "running": self = .running
        case "stopped": self = .stopped
        case "unhosted": self = .unhosted
        default: self = .unrecognized(wireValue)
        }
    }
}
