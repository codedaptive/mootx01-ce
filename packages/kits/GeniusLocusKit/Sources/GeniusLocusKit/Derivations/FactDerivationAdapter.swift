import FactExtractionKit
import Foundation
import LocusKit
import os
import PersistenceKit
import SubstrateTypes

/// Bridges the Tiny/extract-all duty to shared result identities. The
/// extractor host and its continuation remain unchanged.
public enum FactDerivationAdapter {
    public static let taskID = "fact-extraction"
    public static let semanticRecipeID = "extract-all-grounded-v1"
    public static let catalogID = "legacy-extract-all-v1"
    public static let targetPolicyRevision = "fact-source-v1"
    public static let shapeID = "legacy.extract_all"
    /// The quality rank this device's own publication carries when no
    /// qualified worker profile names one (every non-upgrade source). A peer
    /// result this device accepted at this rank or above may settle the source
    /// here (the fact duty's peer settle).
    public static let localPublicationRank = 1
    /// Bits 0-5 of an adjective bitmap: the lifecycle state field (cookbook
    /// §2.3). The publication guard compares
    /// the bits outside it (sensitivity, exportability, trust and the flag bits
    /// 24-27), which are copied onto the staged facts; the state field is left
    /// out so a source moved inside the active cluster during inference still
    /// publishes.
    static let stateFieldMask: Int64 = 63

    public static func outcome(_ progress: FactExtractionOutcome) -> DerivationOutcome {
        switch progress {
        case .completed: .completeWithResults
        case .completedEmpty: .completeEmpty
        case .notApplicable: .unsupported
        case .rejected: .rejected
        case .pending, .partial, .needsSubdivision: .partial
        case .retryScheduled, .blockedProvider: .failed
        case .filteredNegative: .filteredNegative
        }
    }

    public static func sourceRevision(estateID: String, source: Drawer) -> SourceRevision {
        SourceRevision(estateID: estateID, sourceID: source.id,
            contentDigest: DerivationIdentity.contentDigest(source.content),
            contextRevision: "content-kind:\(source.contentKind.rawValue)")
    }

    public static func workKey(estateID: String, source: Drawer) -> WorkKey {
        WorkKey(sourceRevision: sourceRevision(estateID: estateID, source: source), taskID: taskID,
                semanticRecipeID: semanticRecipeID, catalogID: catalogID,
                targetPolicyRevision: targetPolicyRevision)
    }

    public static func qualityProfileID(_ spec: FactExtractorModelSpec) -> String {
        "\(spec.providerID):\(spec.modelID):\(spec.modelVersion)"
    }

    public static let typedSemanticRecipeID = "canonical-shaped-grounded-v1"
    /// The typed fact work key's target policy revision. Receivers accept a typed
    /// fact result only under a policy whose revision equals this value.
    public static var typedTargetPolicyRevision: String { "fact-catalog-v1:" + FactShapeCatalog.digest + ":partial-facts-v1" }
    public static func typedWorkKey(estateID: String, source: Drawer) -> WorkKey {
        WorkKey(sourceRevision: sourceRevision(estateID: estateID, source: source), taskID: taskID,
            semanticRecipeID: typedSemanticRecipeID, catalogID: FactShapeCatalog.catalogID,
            targetPolicyRevision: typedTargetPolicyRevision)
    }
}
