import FactExtractionKit
import Foundation
import LatticeLib

public struct DerivationReceiverConfiguration: Sendable {
    public let policies: DerivationReceiverPolicies
    private struct File: Decodable {
        let language: String
        let catalog: [QualifiedWorkerProfile]
        let receiverContracts: [DerivationReceiverContract]?
        let allowBaselineReceiverProfiles: Bool?
    }
    public static func load(directory: URL) throws -> DerivationReceiverConfiguration? {
        let url = directory.appendingPathComponent("qualified-workers.json")
        guard FileManager.default.fileExists(atPath: url.path) else { return nil }
        return try decode(Data(contentsOf: url))
    }
    public static func decode(_ data: Data) throws -> DerivationReceiverConfiguration {
        let file = try JSONDecoder().decode(File.self, from: data)
        guard !file.language.isEmpty else { throw DerivationStoreError.invalid("missing receiver language") }
        let trusted = file.catalog.filter { profile in
            profile.language == file.language && profile.contractVersion == 1 &&
                !profile.packageID.isEmpty && !profile.providerRecipeID.isEmpty &&
                !profile.qualityProfileID.isEmpty && !profile.shapeIDs.isEmpty &&
                (profile.rank > 0 || (profile.rank == 0 && file.allowBaselineReceiverProfiles == true))
        }
        var accepted: [DerivationAcceptancePolicy] = []
        var lattice: [LatticeReceiverProfile] = []
        for profile in trusted where profile.taskID == FactDerivationAdapter.taskID {
            let rank = trusted.filter { $0.taskID == profile.taskID && $0.qualityProfileID == profile.qualityProfileID }
                .map(\.rank).min()!
            // No local model is needed to recognize these already shipped contracts.
            accepted.append(.init(taskID: profile.taskID,
                semanticRecipeID: FactDerivationAdapter.semanticRecipeID,
                catalogID: FactDerivationAdapter.catalogID,
                targetPolicyRevision: FactDerivationAdapter.targetPolicyRevision,
                qualityRanks: [profile.qualityProfileID: rank]))
            accepted.append(.init(taskID: profile.taskID,
                semanticRecipeID: FactDerivationAdapter.typedSemanticRecipeID,
                catalogID: FactShapeCatalog.catalogID,
                targetPolicyRevision: FactDerivationAdapter.typedTargetPolicyRevision,
                qualityRanks: [profile.qualityProfileID: rank]))
        }
        for contract in file.receiverContracts ?? [] {
            guard !contract.targetPolicyRevision.isEmpty else {
                throw DerivationStoreError.invalid("missing receiver policy revision")
            }
            let profiles = trusted.filter { $0.taskID == contract.taskID && $0.qualityProfileID == contract.qualityProfileID }
            guard !profiles.isEmpty else { continue }
            let rank = profiles.map(\.rank).min()!
            if contract.taskID == "fact-qualification" {
                guard contract.semanticRecipeID == "shape-classifier-v1",
                      contract.catalogID == FactShapeCatalog.catalogID else {
                    throw DerivationStoreError.invalid("unknown qualification contract")
                }
            } else if contract.taskID == LatticeSuggestionAdapter.taskID {
                guard contract.semanticRecipeID == LatticeSuggestionAdapter.semanticRecipeID,
                      let catalog = FDC.labelSet(depth: contract.latticeDepth ?? 1, language: file.language),
                      catalog.catalogID == contract.catalogID,
                      let threshold = contract.minimumScore, threshold.isFinite, (0...1).contains(threshold) else {
                    throw DerivationStoreError.invalid("invalid filing receiver contract")
                }
                lattice.append(.init(catalog: catalog, policy: .init(catalogID: catalog.catalogID,
                    policyRevision: contract.targetPolicyRevision, qualityRanks: [contract.qualityProfileID: rank],
                    minimumScoreByProfile: [contract.qualityProfileID: threshold])))
            } else {
                throw DerivationStoreError.invalid("unsupported explicit receiver task")
            }
            accepted.append(.init(taskID: contract.taskID, semanticRecipeID: contract.semanticRecipeID,
                catalogID: contract.catalogID, targetPolicyRevision: contract.targetPolicyRevision,
                qualityRanks: [contract.qualityProfileID: rank]))
        }
        return .init(policies: .init(accepted: accepted, lattice: lattice,
            trustedProfiles: trusted, language: file.language))
    }
}
