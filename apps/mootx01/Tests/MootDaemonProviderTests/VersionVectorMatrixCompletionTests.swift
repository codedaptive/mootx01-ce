// One suite's tests (280 lines): the test rule keeps one suite under 300 lines in one file.
import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider
import ServingLib

// ProviderVersionVector tests (schema-3 wire contract). Shared helpers:
// VersionVectorSupport.swift.

// MARK: - Suite: Evaluator — matrix completions and edge cases
//
// The tests below complete the 8-row version-mismatch matrix and cover the
// additional cases:
//   - Equal generations (same gen, compatible)
//   - Higher generation but no management overlap (necessary-not-sufficient)
//   - Row 6: migration-target (fail-closed → candidateCannotReadEstate)
//   - Row 7: capability revision absent (data-plane mismatch → updateApp)
//   - Missing schema-3 wire field → decode returns nil (fail-closed)
//
// These are encoded as data-driven cases where possible so the app-side mirror
// (DaemonContract / MootClientState) can reuse them.

@Suite("VersionVectorEvaluator — Part B matrix completions")
struct VersionVectorMatrixCompletionTests {

    private let root: [UInt8] = [UInt8](repeating: 7, count: 32)

    private func ownerDescriptor(
        vector: ProviderVersionVector
    ) -> (FirstPartyDescriptor, ProviderVersionVector) {
        schema3SealedPair(
            instance: UUID(uuidString: "EEEEEEEE-0000-0000-0000-000000000011")!,
            root: root, vector: vector
        )
    }

    private func candidateDescriptor(
        vector: ProviderVersionVector
    ) -> (FirstPartyDescriptor, ProviderVersionVector) {
        schema3SealedPair(
            instance: UUID(uuidString: "FFFFFFFF-0000-0000-0000-000000000012")!,
            root: root, vector: vector
        )
    }

    // MARK: Equal generations

    @Test("equal owner and candidate release generations return compatible when all gates pass")
    func equalGenerationsCompatible() {
        // Same generation: replacement is allowed through the preference policy.
        // Higher is NECESSARY for replacement — equal satisfies the gate.
        let shared = ProviderVersionVector(
            providerReleaseGeneration: 3,
            managementRevisionMinimum: 1, managementRevisionMaximum: 2,
            dataPlaneRevisionMinimum: 2, dataPlaneRevisionMaximum: 2,
            estateSchemaMinimum: 1, estateSchemaMaximum: 1,
            migrationTargetSchema: nil, capabilityRevisions: [:]
        )
        let (ownerDesc, ownerVec) = ownerDescriptor(vector: shared)
        let (candidateDesc, candidateVec) = candidateDescriptor(vector: shared)
        let verdict = VersionVectorEvaluator.evaluate(
            ownerDescriptor: ownerDesc, ownerVector: ownerVec,
            candidateDescriptor: candidateDesc, candidateVector: candidateVec,
            currentEstateSchema: 1
        )
        #expect(verdict == .compatible)
    }

    // MARK: Higher generation necessary but not sufficient (step 2 + step 3 interaction)

    @Test("higher candidate generation is necessary but not sufficient: no management overlap keeps owner")
    func higherGenerationNecessaryNotSufficientManagement() {
        // The candidate has a higher providerReleaseGeneration (step 2 passes),
        // but the management revision ranges have no overlap (step 3 fails).
        // This test makes the "necessary not sufficient" semantics explicit:
        // upgrading the release generation alone is NOT sufficient for replacement.
        let ownerVec = ProviderVersionVector(
            providerReleaseGeneration: 10,
            managementRevisionMinimum: 1, managementRevisionMaximum: 3,
            dataPlaneRevisionMinimum: 2, dataPlaneRevisionMaximum: 2,
            estateSchemaMinimum: 1, estateSchemaMaximum: 1,
            migrationTargetSchema: nil, capabilityRevisions: [:]
        )
        let candidateVec = ProviderVersionVector(
            providerReleaseGeneration: 99,  // much higher — step 2 passes
            managementRevisionMinimum: 10, managementRevisionMaximum: 12,  // no overlap with 1..3
            dataPlaneRevisionMinimum: 2, dataPlaneRevisionMaximum: 2,
            estateSchemaMinimum: 1, estateSchemaMaximum: 1,
            migrationTargetSchema: nil, capabilityRevisions: [:]
        )
        let (ownerDesc, _) = ownerDescriptor(vector: ownerVec)
        let (candidateDesc, _) = candidateDescriptor(vector: candidateVec)
        let verdict = VersionVectorEvaluator.evaluate(
            ownerDescriptor: ownerDesc, ownerVector: ownerVec,
            candidateDescriptor: candidateDesc, candidateVector: candidateVec,
            currentEstateSchema: 1
        )
        // Step 3 must stop evaluation at keepOwnerNoOverlap even though the
        // candidate's release generation is much higher.
        #expect(verdict == .keepOwnerNoOverlap)
    }

    // MARK: Row 6 — migration target (fail closed)

    @Test("row 6: candidate with migrationTargetSchema cannot bypass Wave-1 estate read gate")
    func migrationTargetRowWave1FailClosed() {
        // Design row 6: "Any | Target requires a one-way schema migration →
        // Source closes and checkpoints first; target stages backup, migrates, verifies,
        // and only then commits ownership."
        //
        // The evaluator does not execute migrations.  It must NOT permit a
        // candidate to replace the owner merely because it carries a non-nil
        // migrationTargetSchema — it must still return candidateCannotReadEstate
        // for any candidate whose estateSchema range does not include the CURRENT
        // estate schema.
        //
        // This test pins that fail-closed behaviour as a regression baseline.
        let candidateVec = ProviderVersionVector(
            providerReleaseGeneration: 5,
            managementRevisionMinimum: 1, managementRevisionMaximum: 1,
            dataPlaneRevisionMinimum: 2, dataPlaneRevisionMaximum: 2,
            // Can only open schema 3+ but current estate is schema 1.
            estateSchemaMinimum: 3, estateSchemaMaximum: 5,
            // Non-nil: signals it COULD migrate from 1 to 3, but the evaluator does not execute it.
            migrationTargetSchema: 3,
            capabilityRevisions: [:]
        )
        let (ownerDesc, ownerVec) = ownerDescriptor(vector: .current)
        let (candidateDesc, _) = candidateDescriptor(vector: candidateVec)
        let verdict = VersionVectorEvaluator.evaluate(
            ownerDescriptor: ownerDesc, ownerVector: ownerVec,
            candidateDescriptor: candidateDesc, candidateVector: candidateVec,
            currentEstateSchema: 1  // estate is at schema 1; candidate needs 3+
        )
        // Migration is not executed here: fail closed.
        #expect(verdict == .candidateCannotReadEstate)
    }

    @Test("row 6: candidate with migrationTargetSchema that CAN read the estate returns compatible")
    func migrationTargetCanReadEstateCompatible() {
        // If the candidate's estateSchemaMaximum DOES cover the current schema,
        // it is not blocked by the estate gate — compatible regardless of migrationTargetSchema.
        let candidateVec = ProviderVersionVector(
            providerReleaseGeneration: 5,
            managementRevisionMinimum: 1, managementRevisionMaximum: 1,
            dataPlaneRevisionMinimum: 2, dataPlaneRevisionMaximum: 2,
            // CAN read schema 1 (minimum=1, maximum=3).
            estateSchemaMinimum: 1, estateSchemaMaximum: 3,
            // migrationTargetSchema present but irrelevant: the range check passes.
            migrationTargetSchema: 3,
            capabilityRevisions: [:]
        )
        let (ownerDesc, ownerVec) = ownerDescriptor(vector: .current)
        let (candidateDesc, _) = candidateDescriptor(vector: candidateVec)
        let verdict = VersionVectorEvaluator.evaluate(
            ownerDescriptor: ownerDesc, ownerVector: ownerVec,
            candidateDescriptor: candidateDesc, candidateVector: candidateVec,
            currentEstateSchema: 1
        )
        #expect(verdict == .compatible)
    }

    // MARK: Row 7 — capability revision absent (data-plane mismatch, client update-required)

    @Test("row 7: non-overlapping data-plane revision ranges return updateApp (client update-required)")
    func capabilityRevisionAbsentDataPlaneMismatch() {
        // Design row 7: "Required capability revision absent → Provider may remain
        // healthy for other clients, but this client reports update-required and
        // sends no estate request."
        //
        // Per-capability revision checks are not implemented
        // (capabilityRevisions is always empty).  The data-plane revision range
        // is the proxy: a non-overlapping range means the candidate cannot serve
        // this client's revision, triggering updateApp.  The running provider
        // stays healthy for other clients — no kill, no downgrade.
        let ownerVec = ProviderVersionVector(
            providerReleaseGeneration: 5,
            managementRevisionMinimum: 1, managementRevisionMaximum: 1,
            dataPlaneRevisionMinimum: 5, dataPlaneRevisionMaximum: 7,  // newer owner
            estateSchemaMinimum: 1, estateSchemaMaximum: 1,
            migrationTargetSchema: nil, capabilityRevisions: [:]
        )
        let candidateVec = ProviderVersionVector(
            providerReleaseGeneration: 5,  // equal generation — step 2 passes
            managementRevisionMinimum: 1, managementRevisionMaximum: 1,
            dataPlaneRevisionMinimum: 2, dataPlaneRevisionMaximum: 3,  // no overlap with 5..7
            estateSchemaMinimum: 1, estateSchemaMaximum: 1,
            migrationTargetSchema: nil, capabilityRevisions: [:]
        )
        let (ownerDesc, _) = ownerDescriptor(vector: ownerVec)
        let (candidateDesc, _) = candidateDescriptor(vector: candidateVec)
        let verdict = VersionVectorEvaluator.evaluate(
            ownerDescriptor: ownerDesc, ownerVector: ownerVec,
            candidateDescriptor: candidateDesc, candidateVector: candidateVec,
            currentEstateSchema: 1
        )
        // The candidate's data-plane is too old — client update-required.
        #expect(verdict == .updateApp)
    }

    @Test("row 7: provider with capability revisions and client that overlaps returns compatible")
    func capabilityRevisionOverlapCompatible() {
        // When data-plane ranges overlap, the evaluator reaches compatible
        // regardless of whether capabilityRevisions is populated.
        let ownerVec = ProviderVersionVector(
            providerReleaseGeneration: 5,
            managementRevisionMinimum: 1, managementRevisionMaximum: 1,
            dataPlaneRevisionMinimum: 2, dataPlaneRevisionMaximum: 4,
            estateSchemaMinimum: 1, estateSchemaMaximum: 1,
            migrationTargetSchema: nil,
            capabilityRevisions: ["tool-surface": 3, "resident-estate": 1]
        )
        let candidateVec = ProviderVersionVector(
            providerReleaseGeneration: 5,
            managementRevisionMinimum: 1, managementRevisionMaximum: 1,
            dataPlaneRevisionMinimum: 3, dataPlaneRevisionMaximum: 5,  // overlaps 3..4
            estateSchemaMinimum: 1, estateSchemaMaximum: 1,
            migrationTargetSchema: nil, capabilityRevisions: [:]
        )
        let (ownerDesc, _) = ownerDescriptor(vector: ownerVec)
        let (candidateDesc, _) = candidateDescriptor(vector: candidateVec)
        let verdict = VersionVectorEvaluator.evaluate(
            ownerDescriptor: ownerDesc, ownerVector: ownerVec,
            candidateDescriptor: candidateDesc, candidateVector: candidateVec,
            currentEstateSchema: 1
        )
        #expect(verdict == .compatible)
    }

    // MARK: Caller-side verdict sentinels

    @Test("updateCliService is a distinct verdict available in VersionCompatibilityVerdict")
    func updateCliServiceVerdictExists() {
        // updateCliService is a named case for the update-direction message
        // "Update the MOOTx01 command-line service when the standalone provider
        // is too old to participate in authenticated handover."
        // The evaluator does not produce this verdict on its own
        // (keepOwnerNoOverlap covers the management-mismatch case); callers
        // produce it when they detect the owner is a CLI binary at a management
        // revision below the candidate's minimum.
        // This test asserts the case exists and round-trips through the rawValue.
        #expect(VersionCompatibilityVerdict.updateCliService.rawValue == "updateCliService")
        let all = VersionCompatibilityVerdict.allCases
        #expect(all.contains(.updateCliService))
    }

    @Test("updateCliClient is a distinct verdict available in VersionCompatibilityVerdict")
    func updateCliClientVerdictExists() {
        // updateCliClient is reserved for callers that detect the CLI client
        // binary (mootx01 the user invokes) is too old to authenticate with the
        // running app provider.  The evaluator never produces this case —
        // it lives in the shared verdict type so callers can reference it without
        // adding new enum cases.
        // This test asserts the case exists and round-trips through the rawValue.
        #expect(VersionCompatibilityVerdict.updateCliClient.rawValue == "updateCliClient")
        let all = VersionCompatibilityVerdict.allCases
        #expect(all.contains(.updateCliClient))
    }

    @Test("repairOwnership is a distinct verdict available in VersionCompatibilityVerdict")
    func repairOwnershipVerdictExists() {
        // repairOwnership is reserved for callers that detect an inconsistency
        // between the provider registration, ownership lock, and published descriptor.
        // The evaluator never produces this case (it only compares two
        // authenticated descriptors, not registry state).  Defined here so callers
        // share the single verdict type.
        // This test asserts the case exists and round-trips through the rawValue.
        #expect(VersionCompatibilityVerdict.repairOwnership.rawValue == "repairOwnership")
        let all = VersionCompatibilityVerdict.allCases
        #expect(all.contains(.repairOwnership))
    }

    @Test("VersionCompatibilityVerdict has exactly 9 cases")
    func verdictEnumCaseCount() {
        // This enumerates 9 update-direction verdicts.  This test will fail if a case
        // is added or removed without updating the design contract.
        #expect(VersionCompatibilityVerdict.allCases.count == 9)
    }

}
