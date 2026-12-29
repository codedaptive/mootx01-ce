import Foundation
import Testing
@testable import MootDaemonProvider

// MARK: - Per-condition repair gate tests
//
// One test per repair condition, so a breakage names the single failing condition.

@Suite("Repair gate — per-condition (MACD-3B2)")
struct RepairGatePerConditionTests {

    private let pref: ProviderPreferenceObservation =
        .verified(preferredKind: .direct, preferenceGeneration: 1)

    /// Both registrations present; all conditions true except the one under
    /// test.  Helper keeps each test body terse.
    private func allButOne(
        noAuthenticatedLockOwner: Bool = true,
        noHandoverInProgress: Bool = true,
        bundledArtifactAbsentOrUnusable: Bool = true,
        unambiguousCensus: Bool = true,
        directProviderSchemaCompatible: Bool = true,
        generationRollbackChecksPassed: Bool = true
    ) -> ArbiterObservation {
        ArbiterObservation(
            directRegistration: .registered,
            bundledRegistration: .registered,
            preference: pref,
            noAuthenticatedLockOwner: noAuthenticatedLockOwner,
            noHandoverInProgress: noHandoverInProgress,
            bundledArtifactAbsentOrUnusable: bundledArtifactAbsentOrUnusable,
            unambiguousCensus: unambiguousCensus,
            directProviderSchemaCompatible: directProviderSchemaCompatible,
            generationRollbackChecksPassed: generationRollbackChecksPassed
        )
    }

    @Test("absent noAuthenticatedLockOwner blocks preference repair")
    func missingNoAuthenticatedLockOwnerBlocksRepair() {
        let obs = allButOne(noAuthenticatedLockOwner: false)
        #expect(ProviderArbiter.arbitrate(obs) == .conflicted(.dualRegistrationUnproven))
    }

    @Test("absent noHandoverInProgress blocks preference repair")
    func missingNoHandoverInProgressBlocksRepair() {
        // NOTE: noHandoverInProgress = false means caller cannot confirm there
        // is no in-progress handover — the arbiter fails closed to conflicted,
        // not to a handover phase (the handover observation itself is .none here,
        // so steps 1–2 are not triggered; it is the repair condition that fails).
        let obs = allButOne(noHandoverInProgress: false)
        #expect(ProviderArbiter.arbitrate(obs) == .conflicted(.dualRegistrationUnproven))
    }

    @Test("absent bundledArtifactAbsentOrUnusable blocks preference repair")
    func missingBundledArtifactAbsentBlocksRepair() {
        // The caller cannot confirm the bundled artifact is gone — the repair
        // condition is the key signal for the app-removal scenario (the
        // SMAppService entry may still appear .registered after the app is
        // removed, so the arbiter requires an explicit caller assertion rather
        // than inferring from the registration field).
        let obs = allButOne(bundledArtifactAbsentOrUnusable: false)
        #expect(ProviderArbiter.arbitrate(obs) == .conflicted(.dualRegistrationUnproven))
    }

    @Test("absent unambiguousCensus blocks preference repair (ambiguous census gates preference)")
    func missingUnambiguousCensusBlocksRepair() {
        // A preference can request convergence but NEVER elects when multiple
        // estates are present (MULTIPLE_ESTATES_HARD_STOP gate from the design).
        // The caller signals ambiguity by leaving unambiguousCensus = false;
        // the arbiter fails closed to conflicted, not to a preference outcome.
        let obs = allButOne(unambiguousCensus: false)
        #expect(ProviderArbiter.arbitrate(obs) == .conflicted(.dualRegistrationUnproven))
    }

    @Test("absent directProviderSchemaCompatible blocks preference repair")
    func missingDirectSchemaCompatibleBlocksRepair() {
        // Prevents preference from electing an incompatible provider in the
        // no-live-owner path.  Schema compatibility must be explicitly confirmed
        // by the caller — the arbiter cannot check the schema itself.
        let obs = allButOne(directProviderSchemaCompatible: false)
        #expect(ProviderArbiter.arbitrate(obs) == .conflicted(.dualRegistrationUnproven))
    }

    @Test("absent generationRollbackChecksPassed blocks preference repair")
    func missingGenerationRollbackChecksBlocksRepair() {
        // The store's monotonic generation check has already run by the time
        // the caller builds the observation.  If the check failed (rollback
        // detected), the caller leaves this false and the arbiter fails closed.
        let obs = allButOne(generationRollbackChecksPassed: false)
        #expect(ProviderArbiter.arbitrate(obs) == .conflicted(.dualRegistrationUnproven))
    }
}
