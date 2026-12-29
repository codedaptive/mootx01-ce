/// The presentation lifecycle of a hosted-estates read.
public enum HostedEstatesDisplayState: Sendable, Equatable {
    /// No read has completed yet.
    case notLoaded
    /// The most recent read failed.
    case unavailable(HostedEstatesReadFailure)
    /// The most recent read returned a complete listing, possibly empty.
    case loaded(HostedEstatesListing)
}
