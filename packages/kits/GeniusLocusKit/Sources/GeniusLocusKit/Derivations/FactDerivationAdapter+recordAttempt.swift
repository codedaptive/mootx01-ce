import FactExtractionKit
import Foundation
import LocusKit
import os
import PersistenceKit
import SubstrateTypes

extension FactDerivationAdapter {
    /// Stages the duty's attempt record for one chunk: no artifact, coverage
    /// not complete, covering the bytes processed so far. A chunk that
    /// finished inference (a complete outcome) is recorded as partial: the
    /// source is complete only once a publication is accepted, and fact
    /// coverage reads these records when none is.
    public static func recordAttempt(estateID: String, source: Drawer, recipeID: String,
                                     spec: FactExtractorModelSpec, outcome: FactExtractionOutcome,
                                     processedEndUTF8Byte: Int, reason: String,
                                     derivations: DerivationStore, now: Date, typed: Bool = false) async throws {
        let finished = self.outcome(outcome)
        let mapped: DerivationOutcome = finished == .completeWithResults || finished == .completeEmpty ? .partial : finished
        let end = min(max(0, processedEndUTF8Byte), source.content.utf8.count)
        let shapes = typed ? FactShapeCatalog.shapes.map(\.id) : [shapeID]
        let coverage = DerivationCoverage(requestedShapeIDs: shapes,
            coveredRangesByShape: end > 0 ? Dictionary(uniqueKeysWithValues: shapes.map { ($0, [SourceByteRange(start: 0, end: end)]) }) : [:],
            omittedRanges: end < source.content.utf8.count
                ? [.init(start: end, end: source.content.utf8.count)] : [], complete: false, reason: reason)
        let work = typed ? typedWorkKey(estateID: estateID, source: source) : workKey(estateID: estateID, source: source)
        let result = try DerivationResult(workKey: work,
            producerDeviceID: "local", packageID: "\(spec.modelID)@\(spec.modelVersion)",
            providerRecipeID: recipeID, qualityProfileID: qualityProfileID(spec),
            outcome: mapped, coverage: coverage, artifactRefs: [],
            createdAt: EpochMillis.from(now))
        try await derivations.stage(result)
    }
}
