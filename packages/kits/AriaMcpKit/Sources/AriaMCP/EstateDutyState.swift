/// The duty state of an estate host, as the admin listing reports it. The raw
/// values are the words the wire carries and the conformance fixture
/// (`Tests/Conformance/aria_admin_estates_shape.json`, `dutyStates`) names.
public enum EstateDutyState: String, Sendable, Equatable, CaseIterable {
    /// The host exists and has not been started yet.
    case notStarted
    /// A start is in flight.
    case starting
    /// The host started and is serving its estate.
    case running
    /// The host was stopped, or its start failed and stopped it.
    case stopped
    /// No host in this serve serves the estate. The listing uses this for every
    /// estate when the transport runs without a roster.
    case unhosted
}
