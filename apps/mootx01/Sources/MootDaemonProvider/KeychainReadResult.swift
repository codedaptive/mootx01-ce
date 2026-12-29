/// Outcome of a Keychain read, classified.
public enum KeychainReadResult: Sendable, Equatable {
    /// The item's bytes.
    case found([UInt8])
    /// Genuine `errSecItemNotFound` — the ONLY result that can license a mint.
    case notFound
    /// `errSecMissingEntitlement` — fatal, never absence.
    case missingEntitlement
    /// The Keychain is locked / requires interaction — fatal.
    case interactionRequired
    /// Any other error — fatal.
    case unavailable
}
