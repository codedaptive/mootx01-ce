import Foundation

extension WorkKey {
    /// Whether every work-key and source-revision field is ASCII, as
    /// `DerivationResult` requires of an envelope. A worker
    /// checks it before it runs a model, so one source whose identity cannot be
    /// an envelope is deferred on its own.
    var identifiersAreASCII: Bool {
        [taskID, semanticRecipeID, catalogID, targetPolicyRevision, sourceRevision.estateID, sourceRevision.sourceID,
         sourceRevision.contentDigest, sourceRevision.contextRevision].allSatisfy { $0.utf8.allSatisfy { $0 < 0x80 } }
    }
}
