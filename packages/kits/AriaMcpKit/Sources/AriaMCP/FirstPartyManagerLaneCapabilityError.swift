/// Why `FirstPartyAuthServer.managerLaneCapability()` refused to issue a
/// manager-lane capability.
public enum FirstPartyManagerLaneCapabilityError: Error, Sendable, Equatable {
    /// This authenticator has already issued its one capability. The shot is
    /// spent even when the issuing call failed reading the installation root,
    /// so a refused issue is never retried into a capability.
    case alreadyIssued
}
