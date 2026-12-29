/// A fatal Keychain condition.
public enum KeychainFault: String, Sendable, Equatable {
    /// `errSecMissingEntitlement` — the process may not see the item. NEVER
    /// treated as absence: an unentitled reader told "no such item" that then
    /// mints is how a second competing root is born.
    case missingEntitlement = "missing-entitlement"
    /// The item exists but is not exactly 32 bytes.
    case corrupted
    /// The Keychain is locked or requires interaction.
    case interactionRequired = "interaction-required"
    /// Any other Keychain error.
    case unavailable
    /// A freshly minted or re-read item disagrees with what was written.
    case disagreement
    /// A PRODUCTION credential authority was paired with a proof-layout (or
    /// unspecified) lock proof, or a non-nil proof context.
    /// Refused before any Keychain call is made.
    case proofContextRefused = "proof-context-refused"
}
