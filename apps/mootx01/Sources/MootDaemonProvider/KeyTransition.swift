// MARK: - KeyTransition

/// How the estate key transitioned in this migration.
public enum KeyTransition: String, Sendable, Equatable {
    /// The already-existing legacy key was escrowed and adopted for the
    /// stable default-estate account (never a mint).
    case escrowedExistingKey = "escrowed-existing-key"
    /// The key was already shared under the stable account; no transition.
    case sharedExisting = "shared-existing"

    /// Derive the transition from the grant's escrow marker and the escrow
    /// rules' decision. The receipt must record what actually happened, never
    /// a hard-coded assumption.
    ///
    /// - Parameters:
    ///   - marker: The consumed grant's escrow marker.
    ///   - decision: The `EscrowRules` verdict for the source. Only the
    ///     use-the-escrowed-key verdict can produce an escrow transition; any
    ///     refusal means no migration proceeds at all, so the caller must not
    ///     build a transaction from it.
    /// - Returns: The transition to bind into the receipt, or `nil` when the
    ///   escrow rules refused (no transaction is legal).
    public static func derive(
        marker: EscrowMarker, decision: EscrowDecision
    ) -> KeyTransition? {
        guard decision == .useEscrowedKeyAfterReadOnlyVerify else { return nil }
        switch marker {
        case .escrowed:
            return .escrowedExistingKey
        case .none:
            // No escrow travelled with the grant: the key was already
            // reachable under the stable shared account.
            return .sharedExisting
        }
    }
}
