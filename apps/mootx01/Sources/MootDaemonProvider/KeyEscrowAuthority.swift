// MARK: - Key escrow

/// Reads the escrowed legacy estate key. STRUCTURALLY mint-free: the protocol
/// has no add, no update, no delete — mirroring `KeychainItemAuthority`'s
/// deliberate no-update/no-delete posture. Minting over ciphertext would leave
/// the estate unopenable, and this seam makes that unexpressible.
public protocol KeyEscrowAuthority: Sendable {
    /// Read the escrowed key for `challenge`'s grant, classified with the
    /// provider's fatal-vs-absence matrix (never the CLI's
    /// missing-entitlement-as-absence shortcut).
    func readEscrowedKey(challenge: MigrationChallenge) -> KeychainReadResult
}
