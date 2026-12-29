/// Proof that a complete first-party authenticator is in force: root
/// validated, session store bounded, MAC middleware wired. Carries the
/// capability wire spellings the authenticated lane will actually advertise.
public struct AuthenticatorReadiness: Sendable, Equatable {
    /// Advertised capability wire spellings, sorted.
    public let capabilities: [String]

    public init(capabilities: [String]) {
        self.capabilities = capabilities.sorted()
    }
}
