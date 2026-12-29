// One suite's tests (168 lines): the test rule keeps one suite under 300 lines in one file.
import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider
import ServingLib

// ProviderVersionVector tests (schema-3 wire contract). Shared helpers:
// VersionVectorSupport.swift.

// MARK: - Suite: Evaluator

@Suite("VersionVectorEvaluator — 7-step deterministic order")
struct VersionVectorEvaluatorTests {

    private let root: [UInt8] = [UInt8](repeating: 5, count: 32)
    private let current = ProviderVersionVector.current

    private func ownerDescriptor(
        vector: ProviderVersionVector = .current
    ) -> (FirstPartyDescriptor, ProviderVersionVector) {
        schema3SealedPair(root: root, vector: vector)
    }

    private func candidateDescriptor(
        vector: ProviderVersionVector = .current
    ) -> (FirstPartyDescriptor, ProviderVersionVector) {
        schema3SealedPair(
            instance: UUID(uuidString: "DDDDDDDD-0000-0000-0000-000000000004")!,
            root: root,
            vector: vector
        )
    }

    @Test("compatible owner and candidate with management overlap returns compatible")
    func compatibleReturnsCompatible() {
        let (ownerDesc, ownerVec) = ownerDescriptor()
        let (candidateDesc, candidateVec) = candidateDescriptor()
        let verdict = VersionVectorEvaluator.evaluate(
            ownerDescriptor: ownerDesc, ownerVector: ownerVec,
            candidateDescriptor: candidateDesc, candidateVector: candidateVec,
            currentEstateSchema: 1
        )
        #expect(verdict == .compatible)
    }

    @Test("step 2: candidate with lower providerReleaseGeneration returns generationDowngrade")
    func lowerCandidateGenerationRefused() {
        let ownerVec = ProviderVersionVector(
            providerReleaseGeneration: 5,
            managementRevisionMinimum: 1, managementRevisionMaximum: 1,
            dataPlaneRevisionMinimum: 2, dataPlaneRevisionMaximum: 2,
            estateSchemaMinimum: 1, estateSchemaMaximum: 1,
            migrationTargetSchema: nil, capabilityRevisions: [:]
        )
        let candidateVec = ProviderVersionVector(
            providerReleaseGeneration: 3,  // lower — downgrade attempt
            managementRevisionMinimum: 1, managementRevisionMaximum: 1,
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
        #expect(verdict == .generationDowngrade)
    }

    @Test("step 3: no management revision overlap returns keepOwnerNoOverlap")
    func noManagementOverlapKeepsOwner() {
        let ownerVec = ProviderVersionVector(
            providerReleaseGeneration: 1,
            managementRevisionMinimum: 1, managementRevisionMaximum: 2,
            dataPlaneRevisionMinimum: 2, dataPlaneRevisionMaximum: 2,
            estateSchemaMinimum: 1, estateSchemaMaximum: 1,
            migrationTargetSchema: nil, capabilityRevisions: [:]
        )
        let candidateVec = ProviderVersionVector(
            providerReleaseGeneration: 2,  // higher — not a downgrade
            managementRevisionMinimum: 5, managementRevisionMaximum: 6,  // no overlap with 1..2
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
        #expect(verdict == .keepOwnerNoOverlap)
    }

    @Test("step 4: candidate cannot open the current estate schema returns candidateCannotReadEstate")
    func candidateCannotReadEstateRefused() {
        let candidateVec = ProviderVersionVector(
            providerReleaseGeneration: 2,
            managementRevisionMinimum: 1, managementRevisionMaximum: 1,
            dataPlaneRevisionMinimum: 2, dataPlaneRevisionMaximum: 2,
            estateSchemaMinimum: 5, estateSchemaMaximum: 10,  // cannot open schema 1
            migrationTargetSchema: nil, capabilityRevisions: [:]
        )
        let (ownerDesc, ownerVec) = ownerDescriptor()
        let (candidateDesc, _) = candidateDescriptor(vector: candidateVec)
        let verdict = VersionVectorEvaluator.evaluate(
            ownerDescriptor: ownerDesc, ownerVector: ownerVec,
            candidateDescriptor: candidateDesc, candidateVector: candidateVec,
            currentEstateSchema: 1
        )
        #expect(verdict == .candidateCannotReadEstate)
    }

    @Test("candidate with higher release generation and all gates pass returns compatible")
    func higherCandidateGenerationCompatible() {
        let ownerVec = ProviderVersionVector(
            providerReleaseGeneration: 1,
            managementRevisionMinimum: 1, managementRevisionMaximum: 1,
            dataPlaneRevisionMinimum: 2, dataPlaneRevisionMaximum: 2,
            estateSchemaMinimum: 1, estateSchemaMaximum: 1,
            migrationTargetSchema: nil, capabilityRevisions: [:]
        )
        let candidateVec = ProviderVersionVector(
            providerReleaseGeneration: 2,  // newer — valid upgrade direction
            managementRevisionMinimum: 1, managementRevisionMaximum: 1,  // overlap
            dataPlaneRevisionMinimum: 2, dataPlaneRevisionMaximum: 2,
            estateSchemaMinimum: 1, estateSchemaMaximum: 2,  // can open schema 1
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

    @Test("a legacy (schema-2) candidate returns legacyNotEligibleForAutomatedTakeover")
    func legacyCandidateRefused() {
        let (ownerDesc, ownerVec) = ownerDescriptor()
        let verdict = VersionVectorEvaluator.evaluateLegacyCandidate(
            ownerDescriptor: ownerDesc, ownerVector: ownerVec
        )
        #expect(verdict == .legacyNotEligibleForAutomatedTakeover)
    }

    @Test("evaluator verdict is deterministic for the same inputs")
    func evaluatorDeterministic() {
        let (ownerDesc, ownerVec) = ownerDescriptor()
        let (candidateDesc, candidateVec) = candidateDescriptor()
        let v1 = VersionVectorEvaluator.evaluate(
            ownerDescriptor: ownerDesc, ownerVector: ownerVec,
            candidateDescriptor: candidateDesc, candidateVector: candidateVec,
            currentEstateSchema: 1
        )
        let v2 = VersionVectorEvaluator.evaluate(
            ownerDescriptor: ownerDesc, ownerVector: ownerVec,
            candidateDescriptor: candidateDesc, candidateVector: candidateVec,
            currentEstateSchema: 1
        )
        #expect(v1 == v2)
    }
}
