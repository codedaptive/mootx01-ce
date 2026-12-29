/// A descriptor publication precondition that was not proven.
public enum PublishPrecondition: String, Sendable, Equatable {
    /// The exact loopback bind readback did not match the contracted endpoint.
    case bindMismatch = "bind-mismatch"
    /// The injected estate-ready proof was absent or disagreed with the
    /// descriptor's estate identity.
    case estateNotReady = "estate-not-ready"
    /// The authenticator readiness proof was incomplete or its capabilities
    /// disagree with the descriptor.
    case authenticatorIncomplete = "authenticator-incomplete"
    /// The descriptor itself is malformed (schema, endpoint, identity, or MAC
    /// width) and has no canonical publication.
    case descriptorMalformed = "descriptor-malformed"
}
