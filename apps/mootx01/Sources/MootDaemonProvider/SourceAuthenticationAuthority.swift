/// Authenticates the SOURCE provider before quiescence (handover step 2),
/// returning its signing identity for lease binding.
public protocol SourceAuthenticationAuthority: Sendable {
    /// Authenticate the source and return its signing identity descriptor.
    func authenticateSource() async throws -> SigningIdentityDescriptor
}
