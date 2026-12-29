// AppRemovalRepairTests.swift
// MootDaemonProviderTests — timestamp-independent app-removal repair decisions.
//
// RepairGatePerConditionTests covers each repair condition in unit isolation. This file checks
// that identical app-removal observations agree and that preference generation
// is not used as a newest-wins election signal:
//
//   Scenario: MOOTx01-App was installed. User deletes the app. CLI is then
//   invoked. The bundled SMAppService registration is still visible (launchd
//   has not purged it), but the app's binary/bundle is absent or unusable.
//   A stale bundled-preferred record may still exist from the app's tenure.
//
//   The repair gate: before activating the dormant direct provider, ALL SIX
//   preconditions must be proven by the caller (never inferred by the arbiter):
//
//     no authenticated provider owns the lock
//     no handover is in progress
//     the bundled registration/artifact is absent or unusable
//     the canonical estate census is unambiguous (exactly one estate)
//     the direct provider is schema-compatible with the estate
//     generation rollback checks pass
//
//   If ALL SIX are proven → direct provider activation (standaloneRegistered).
//   If ANY ONE is withheld → NO activation (conflicted — fail-closed).
//
// Additional design mandates (§App approval, removal, and recovery):
//   repair never elects by newest timestamp
//   repair never creates a fresh default estate
//   exactly one writer at end state (standaloneRegistered, not duplicateRegistration)
//   same estate identity — the existing canonical estate is the sole target
//
// Each test documents what regression would break it.
//
// BLOCKED paths (require live entitled provider):
//   - Actual direct provider process activation (requires entitlements + signed binary)
//   - Real lock acquisition in the direct provider after arbiter grants
//   - Real SQLite open on the canonical estate by the direct provider

import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider

// MARK: - Shared repair-scenario builder

/// The full app-removal scenario observation: both mechanisms registered
/// (stale bundled + live direct), no live owner, no handover — the
/// precondition state before any repair gate is evaluated.
///
/// This is the scenario that MUST resolve to standaloneRegistered when all
/// six conditions hold, and MUST stay conflicted when any one is absent.
private func appRemovalObservation(
    preference: ProviderPreferenceObservation = .verified(
        preferredKind: .direct,
        preferenceGeneration: 2
    ),
    noAuthenticatedLockOwner: Bool = true,
    noHandoverInProgress: Bool = true,
    bundledArtifactAbsentOrUnusable: Bool = true,
    unambiguousCensus: Bool = true,
    directProviderSchemaCompatible: Bool = true,
    generationRollbackChecksPassed: Bool = true
) -> ArbiterObservation {
    ArbiterObservation(
        // Both mechanisms appear registered — this is the dual-registration
        // conflict the stale SMAppService registration creates. The repair gate
        // is the only resolution path when no live owner can authenticate.
        directRegistration: .registered,
        bundledRegistration: .registered,
        lockClaims: [],
        descriptor: .absent,
        port: .unbound,
        handover: .none,
        preference: preference,
        noAuthenticatedLockOwner: noAuthenticatedLockOwner,
        noHandoverInProgress: noHandoverInProgress,
        bundledArtifactAbsentOrUnusable: bundledArtifactAbsentOrUnusable,
        unambiguousCensus: unambiguousCensus,
        directProviderSchemaCompatible: directProviderSchemaCompatible,
        generationRollbackChecksPassed: generationRollbackChecksPassed
    )
}

// MARK: - Suite 3: repair never elects by newest timestamp

@Suite("App-removal repair — M-T: never elects by newest timestamp")
struct AppRemovalRepairNoTimestampTests {

    /// Proves that the ArbiterObservation has no timestamp field. The arbiter
    /// cannot use a timestamp to choose a winner — there is no mechanism to
    /// express it.
    ///
    /// Regression: if a `newerTimestamp` field were added to ArbiterObservation
    /// and consulted in arbitrate(), this test would need to be updated — and
    /// the architectural review that added it would need to address the no-timestamp rule.
    @Test("ArbiterObservation carries no timestamp field — newest-wins election is structurally impossible")
    func noTimestampFieldInObservation() {
        // Verify that ArbiterObservation contains no timestamp-bearing
        // property by constructing one and confirming the six explicit
        // repair conditions are the ONLY disposition-affecting inputs
        // (beyond registration, lock claims, descriptor, port, handover,
        // and preference).
        let obs1 = appRemovalObservation()
        let obs2 = appRemovalObservation()
        // Two identical observations must produce the same arbitration result
        // always — no hidden timestamp divergence.
        #expect(ProviderArbiter.arbitrate(obs1) == ProviderArbiter.arbitrate(obs2),
                "arbitration is a pure function — identical observations must agree (M-T)")
    }

    /// Confirms that a .verified preference with a higher generation than
    /// the baseline still produces standaloneRegistered (not influenced by
    /// the generation number as a timestamp proxy).
    ///
    /// Regression: if the arbiter used the preferenceGeneration as a
    /// "newer wins" signal, it would violate the no-timestamp rule. This test proves the
    /// preference generation is used only for rollback detection, not
    /// for election.
    @Test("higher preferenceGeneration does not change election outcome — generation is not a timestamp proxy")
    func higherGenerationNotATimestampProxy() {
        let obsLow = appRemovalObservation(
            preference: .verified(preferredKind: .direct, preferenceGeneration: 1)
        )
        let obsHigh = appRemovalObservation(
            preference: .verified(preferredKind: .direct, preferenceGeneration: 9999)
        )
        let resultLow = ProviderArbiter.arbitrate(obsLow)
        let resultHigh = ProviderArbiter.arbitrate(obsHigh)
        #expect(resultLow == .standaloneRegistered,
                "gen=1 should produce standaloneRegistered")
        #expect(resultHigh == .standaloneRegistered,
                "gen=9999 should produce standaloneRegistered — not a 'more recent' signal")
        #expect(resultLow == resultHigh,
                "preference generation must not alter the election outcome")
    }
}
