// MARK: - ProviderPreferenceObservation

/// The arbiter-facing summary of the preference record.
///
/// Carries only the fields the arbiter needs — never raw MAC bytes.  The
/// disposition field records whether the on-disk record passed MAC verification
/// so the arbiter can apply the preference ONLY when the MAC is confirmed valid.
public enum ProviderPreferenceObservation: Sendable, Equatable {

    /// No preference file on disk, or disk read failed — treated identically.
    case none

    /// A preference record was read and MAC-verified successfully.
    case verified(
        preferredKind: ProviderKind,
        preferenceGeneration: UInt64
    )

    /// A preference record was present but failed MAC verification, was
    /// malformed, or had a monotonic-generation rollback.  The arbiter
    /// treats this exactly like `.none` (fail-closed), but the distinction
    /// lets callers surface a diagnostic without trusting the bytes.
    case invalid
}
