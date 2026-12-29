import CorpusKit
import Foundation
import PersistenceKit
import SynapseKit

extension ScopedLSAIndex {
    /// The serving counts row is the durable per-wing training baseline. A
    /// missing basis or changed/removed trained member is immediate debt;
    /// otherwise only vocabulary growth of at least ten percent retrains.
    public func needsRebuild(wingID: String, cohort: [ScopedLSADocument],
                             threshold: Double = 0.10) async throws -> Bool {
        let model = try Self.modelID(wingID: wingID)
        let epoch = try await servingGeneration(model)
        guard epoch > 0,
              let baseline = try await counts.load(modelID: basisKey(model, epoch), modelVersion: "1.1.0"),
              try await basis.load(modelID: basisKey(model, epoch), modelVersion: "1.1.0") != nil else {
            return !cohort.isEmpty
        }
        let references = try await counts.references(modelID: basisKey(model, epoch), modelVersion: "1.1.0")
        let live = Dictionary(uniqueKeysWithValues: cohort.map { ($0.id, $0) })
        if references.contains(where: { ref in
            guard let row = live[ref.contentID] else { return true }
            return row.revision != ref.revision || row.digest != ref.digest
        }) { return true }
        let vocabulary = Set(cohort.flatMap { defaultKeywordTokens($0.text) }).count
        return baseline.vocabSize == 0 ? vocabulary > 0 :
            Double(vocabulary - baseline.vocabSize) >= Double(baseline.vocabSize) * threshold
    }
}
