import Foundation
import Testing
@testable import MootDaemonProvider

// MARK: - Preference authority and repair gate

@Suite("Preference authority (MACD-3B2)")
struct PreferenceAuthorityTests {

    // A fully-passing repair gate: all six conditions true.
    // preference comes BEFORE the Bool repair conditions in the init.
    private func repairGate(preference: ProviderPreferenceObservation) -> ArbiterObservation {
        ArbiterObservation(
            directRegistration: .registered,
            bundledRegistration: .registered,
            preference: preference,
            noAuthenticatedLockOwner: true,
            noHandoverInProgress: true,
            bundledArtifactAbsentOrUnusable: true,
            unambiguousCensus: true,
            directProviderSchemaCompatible: true,
            generationRollbackChecksPassed: true
        )
    }

    @Test("verified preference + all repair conditions resolves dual-registration to standaloneRegistered")
    func preferDirectResolvesConflict() {
        let obs = repairGate(preference: .verified(preferredKind: .direct, preferenceGeneration: 1))
        #expect(ProviderArbiter.arbitrate(obs) == .standaloneRegistered)
    }

    @Test("verified preference for bundled + repair conditions stays conflicted — bundled artifact is proven absent")
    func preferBundledUnderRepairConditionsStaysConflicted() {
        // The six repair conditions include `bundledArtifactAbsentOrUnusable = true`,
        // which proves the bundled executable is absent.  A preference for `.bundled`
        // cannot be honoured under these conditions — electing it would produce an
        // immediate launch failure.  The arbiter must fail closed to `.conflicted`.
        let obs = repairGate(preference: .verified(preferredKind: .bundled, preferenceGeneration: 2))
        #expect(ProviderArbiter.arbitrate(obs) == .conflicted(.dualRegistrationUnproven))
    }

    @Test("invalid preference + all repair conditions still returns conflicted")
    func invalidPreferenceKeepsConflict() {
        let obs = repairGate(preference: .invalid)
        #expect(ProviderArbiter.arbitrate(obs) == .conflicted(.dualRegistrationUnproven))
    }

    @Test("no preference + all repair conditions still returns conflicted")
    func noPreferenceKeepsConflict() {
        let obs = repairGate(preference: .none)
        #expect(ProviderArbiter.arbitrate(obs) == .conflicted(.dualRegistrationUnproven))
    }

    @Test("verified preference does NOT affect a live authenticated owner")
    func preferenceIgnoredForLiveOwner() {
        // The preference is authority level 4; a live level-3 owner wins.
        let obs = ArbiterObservation(
            directRegistration: .registered,
            lockClaims: [liveOwner(kind: .bundled)],
            descriptor: .present(instance: ownerInstance, authentication: .authenticated),
            preference: .verified(preferredKind: .direct, preferenceGeneration: 99)
        )
        // The BUNDLED owner wins (winner rule) even though preference says direct.
        #expect(ProviderArbiter.arbitrate(obs)
                == .ready(providerKind: .bundled, instance: ownerInstance, estate: ownerEstate, version: "1.0.18"))
    }

    @Test("verified preference does NOT affect a handover in progress")
    func preferenceIgnoredDuringHandover() {
        for phase in [HandoverObservation.preparing, .leaseIssued, .sourceExitedLockReleased] {
            let obs = ArbiterObservation(
                handover: phase,
                preference: .verified(preferredKind: .direct, preferenceGeneration: 1)
            )
            let state = ProviderArbiter.arbitrate(obs)
            #expect(state != .standaloneRegistered && state != .bundledRegistered,
                    "handover phase \(phase) must not be overridden by preference")
        }
    }

    @Test("verified preference does NOT affect a recovery-required state")
    func preferenceIgnoredInRecovery() {
        let obs = ArbiterObservation(
            handover: .targetFailedAfterSourceStopped,
            preference: .verified(preferredKind: .direct, preferenceGeneration: 1)
        )
        #expect(ProviderArbiter.arbitrate(obs) == .recoveryRequired)
    }

}
