/// Why a provider operation was refused.
///
/// One case per distinct gate, with classification payloads that are safe to
/// log: no case ever carries key material, lease bytes, or a filesystem path
/// (refusals are classifications, never existence oracles
/// for foreign paths).
public enum DaemonProviderError: Error, Equatable, Sendable {

    /// The shell failed signed-eligibility judgment. Raised BEFORE the lock is
    /// touched; an ineligible shell performs zero side effects.
    case ineligible(IneligibilityReason)

    /// The App Group container could not be resolved through the injected
    /// resolver. There is no fallback root — argv, environment, cwd, and
    /// descriptor-derived roots are forbidden.
    case rootUnresolvable

    /// A filesystem hygiene invariant failed on the provider root, lock, or
    /// state file. The payload names the violated invariant only.
    case hygieneViolation(HygieneViolation)

    /// The exclusive provider lock is held elsewhere. The caller is the race
    /// LOSER and must exit without invoking any Keychain, estate, bind, or
    /// publish callback.
    case lockUnavailable

    /// A fatal Keychain condition. Never raised for genuine
    /// absence — absence is the one condition that licenses a mint, and only
    /// for the eligible lock owner.
    case keychainFatal(KeychainFault)

    /// A durable-generation invariant failed.
    case generationFault(GenerationFault)

    /// A descriptor publication precondition was not proven.
    case publishPreconditionFailed(PublishPrecondition)

    /// A handover lease failed validation or single-use consumption.
    case leaseInvalid(LeaseFault)

    /// A handover callback was requested out of order. The offending authority
    /// call was NOT made; sequencing violations refuse before side effects.
    /// A handover that fails TERMINALLY is not an error case here — it is the
    /// `HandoverFailureDisposition` the coordinator's `fail` step returns.
    case handoverSequenceViolation(expected: HandoverStep, requested: HandoverStep)

    /// A migration grant failed validation or one-use consumption
    case grantInvalid(GrantFault)

    /// A default-estate migration invariant failed.
    case migrationFault(MigrationFault)
}
