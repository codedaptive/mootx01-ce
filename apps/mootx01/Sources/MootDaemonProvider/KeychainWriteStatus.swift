/// Outcome of a Keychain add, classified.
public enum KeychainWriteStatus: Sendable, Equatable {
    /// The item was created.
    case added
    /// `errSecDuplicateItem` — someone created it first; re-read and compare.
    case duplicate
    /// `errSecMissingEntitlement` — fatal.
    case missingEntitlement
    /// Any other error — fatal.
    case unavailable
}
