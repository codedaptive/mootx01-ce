/// Whether the grant carries an escrow of the legacy estate key.
public enum EscrowMarker: String, Sendable, Equatable {
    /// No key escrow travels with this grant (plaintext source handled by the
    /// user-approved encryption upgrade BEFORE migration, or key already
    /// shared).
    case none
    /// The already-existing legacy estate key was escrowed into the fixed
    /// shared data-protection Keychain account under this grant's challenge.
    case escrowed
}
