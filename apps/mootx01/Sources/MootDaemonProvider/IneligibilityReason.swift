/// The four ineligible signing classes. A shell in any of these
/// classes exits before the lock with zero side effects.
public enum IneligibilityReason: String, CaseIterable, Sendable {
    /// No code signature at all.
    case unsigned
    /// Ad-hoc signed: a signature with no team identity behind it.
    case adHocSigned = "ad-hoc"
    /// Signed by a team that does not own the shared Keychain group.
    case wrongTeam = "wrong-team"
    /// Signed, but the required App Group or team Keychain group entitlement
    /// is absent.
    case wrongGroup = "wrong-group"
}
