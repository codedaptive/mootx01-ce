/// Whether the candidate's estate key is reachable WITHOUT minting
/// (census mints nothing; the provider's fatal-vs-absence
/// matrix applies — `errSecMissingEntitlement` is fatal, never absence).
public enum KeyReachability: String, Sendable, Equatable {
    /// A read-only probe found the key.
    case reachableWithoutMint = "reachable-without-mint"
    /// Genuine `errSecItemNotFound`.
    case absent
    /// A fatal Keychain classification (missing entitlement, interaction
    /// required, unavailable).
    case fatal
    /// Not applicable (plaintext candidate).
    case notApplicable = "not-applicable"
    /// The census run did not probe key custody (the file-level census mode
    /// runs without the signed Keychain surface and reports so honestly —
    /// never turning an unprobed question into an answer).
    case notProbed = "not-probed"
}
