import Foundation
import Testing
@testable import MootDaemonProvider

// MARK: - Stale bundled-preferred scenario

@Suite("Stale preference after app removal (MACD-3B2)")
struct StaleBundledPreferenceTests {

    @Test("stale bundled preference cannot block recovery-required state")
    func staleBundledPreferenceCannotBlockRecovery() {
        // Design scenario: the app is removed but (a) the SMAppService
        // registration still appears as .registered (stale) and (b) the on-disk
        // preference still names .bundled (stale preference file).  When the
        // handover target subsequently fails after the source stopped, the
        // machine must enter recoveryRequired — the stale preference MUST NOT
        // prevent recovery.
        //
        // Authority order: recoveryRequired (handover failure) is level 1 —
        // ABOVE every preference, registration, and repair condition.
        let obs = ArbiterObservation(
            directRegistration: .registered,
            bundledRegistration: .registered,  // stale SMAppService entry
            handover: .targetFailedAfterSourceStopped,
            preference: .verified(preferredKind: .bundled, preferenceGeneration: 7),
            noAuthenticatedLockOwner: true,
            noHandoverInProgress: false,  // handover phase IS in progress (failed)
            bundledArtifactAbsentOrUnusable: true,
            unambiguousCensus: true,
            directProviderSchemaCompatible: true,
            generationRollbackChecksPassed: true
        )
        // Recovery-required wins.  The stale bundled preference is irrelevant.
        #expect(ProviderArbiter.arbitrate(obs) == .recoveryRequired)
    }

    @Test("stale bundled preference in dual-registration without recovery produces conflicted, not bundledRegistered")
    func staleBundledPreferenceDualRegistrationNoRecovery() {
        // Same stale-preference scenario but WITHOUT a recovery-required
        // handover phase.  The caller cannot confirm bundledArtifactAbsentOrUnusable
        // (the app removal hasn't been verified yet) — the arbiter MUST fail
        // closed to conflicted rather than electing the stale bundled preference.
        // This ensures a stale preference file cannot unilaterally resolve a
        // dual-registration conflict when the bundled artifact may still be live.
        let obs = ArbiterObservation(
            directRegistration: .registered,
            bundledRegistration: .registered,  // stale SMAppService entry
            preference: .verified(preferredKind: .bundled, preferenceGeneration: 7),
            noAuthenticatedLockOwner: true,
            noHandoverInProgress: true,
            bundledArtifactAbsentOrUnusable: false,  // caller cannot confirm app is gone
            unambiguousCensus: true,
            directProviderSchemaCompatible: true,
            generationRollbackChecksPassed: true
        )
        #expect(ProviderArbiter.arbitrate(obs) == .conflicted(.dualRegistrationUnproven))
    }
}
