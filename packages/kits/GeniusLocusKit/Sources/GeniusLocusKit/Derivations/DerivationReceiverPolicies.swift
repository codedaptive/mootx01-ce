import Foundation

public struct DerivationReceiverPolicies: Sendable {
    public let accepted: [DerivationAcceptancePolicy]
    public let lattice: [LatticeReceiverProfile]
    public let trustedProfiles: [QualifiedWorkerProfile]?
    public let language: String?
    public init(accepted: [DerivationAcceptancePolicy], lattice: [LatticeReceiverProfile] = [],
                trustedProfiles: [QualifiedWorkerProfile]? = nil, language: String? = nil) {
        self.accepted = accepted; self.lattice = lattice
        self.trustedProfiles = trustedProfiles; self.language = language
    }
    func policy(for result: DerivationResult) -> DerivationAcceptancePolicy? {
        if let trustedProfiles {
            guard trustedProfiles.contains(where: { profile in
                profile.taskID == result.workKey.taskID && profile.language == language &&
                    profile.packageID == result.packageID && profile.providerRecipeID == result.providerRecipeID &&
                    profile.qualityProfileID == result.qualityProfileID && profile.contractVersion == 1 &&
                    result.artifactRefs.allSatisfy { $0.contractVersion == profile.contractVersion } &&
                    Set(result.coverage.requestedShapeIDs).isSubset(of: profile.shapeIDs)
            }) else { return nil }
        }
        let work = result.workKey
        // A chunk qualification or template selection is accepted under a
        // policy derived from the trusted base classifier policy, never one
        // configured per chunk.
        let scoped = work.taskID == FactQualificationDerivation.taskID && result.coverage.reason.map {
            ReceivedText.stripPrefix($0, "qualification-scope-v1:") != nil
                || ReceivedText.stripPrefix($0, "template-selection-v1:") != nil } == true
        for candidate in accepted {
            guard work.taskID == candidate.taskID, work.semanticRecipeID == candidate.semanticRecipeID,
                  work.catalogID == candidate.catalogID, candidate.qualityRanks[result.qualityProfileID] != nil else { continue }
            // A chunk must never occupy the base whole-source decision key.
            if !scoped && work.targetPolicyRevision == candidate.targetPolicyRevision { return candidate }
            let derived: String?
            switch (work.taskID == FactQualificationDerivation.taskID, result.outcome) {
            case (true, .filteredNegative):
                derived = result.coverage.scopedQualificationPolicyRevision(basePolicy: candidate.targetPolicyRevision)
            case (true, .completeEmpty):
                derived = result.coverage.templateSelectionPolicyRevision(basePolicy: candidate.targetPolicyRevision)
            default: derived = nil
            }
            if derived == work.targetPolicyRevision {
                return DerivationAcceptancePolicy(taskID: candidate.taskID, semanticRecipeID: candidate.semanticRecipeID,
                    catalogID: candidate.catalogID, targetPolicyRevision: work.targetPolicyRevision,
                    qualityRanks: candidate.qualityRanks)
            }
        }
        return nil
    }
}
