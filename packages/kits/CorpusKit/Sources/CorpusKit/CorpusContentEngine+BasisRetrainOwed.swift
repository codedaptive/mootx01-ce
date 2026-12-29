// CorpusContentEngine+BasisRetrainOwed.swift
//
// Whether a basis retrain is owed (`basisRetrainOwed`), the read the drain
// finisher asks, with the growth gate's constants it alone uses
// (`basisRetrainGrowthFloor`, `basisRetrainGrowthFraction`).
//
// Tests: Tests/CorpusKitTests/BasisOwedStatusTests.swift,
// CorpusRetrainingProgressTests.swift and CountsRestoreMissRetrainTests.swift.

import Foundation

extension CorpusContentEngine {
    /// Documents a corpus must have grown by, since its bases were trained,
    /// before a caller that asks (`mootx01 drain`) retrains them: the larger of
    /// this floor and `basisRetrainGrowthFraction` of the trained count. The
    /// same 25 / 10% the resident's vocabulary-drift gate uses, measured here
    /// in documents because that is what the persisted basis records.
    public static let basisRetrainGrowthFloor = 25
    public static let basisRetrainGrowthFraction = 0.10

    /// Whether a basis retrain is owed. Per trainable slot, in order: the slot
    /// has never been trained; it has no persisted basis row; it has no counts
    /// row under its current key (owed whatever the growth, because a train
    /// attempt cannot restore counts that are not there); or the indexed corpus
    /// has grown past the retrain gate since the slot's basis was trained. A
    /// read; it retrains nothing. The drain finisher asks this and pays the
    /// retrain-basis duty when it answers true.
    ///
    /// The counts clause reads row presence only. A row holding the
    /// invalidation sentinel or a stale codec frame is not seen here; the
    /// next train attempt detects it as a restore miss.
    public func basisRetrainOwed() async throws -> Bool {
        var indexedCount: Int? = nil
        for slot in slots where slot.provider is (any TrainableEmbeddingBasis) {
            if slot.basisDigest == Self.untrainedDigest { return true }
            // Metadata-only read: the status poll must not load the basis
            // payload (hundreds of MB on a large estate) to learn a count.
            guard let trained = try await basisStore.trainedChunkCount(
                modelID: slot.provider.modelID, modelVersion: slot.provider.modelVersion)
            else { return true }
            // Column-projected presence read: the poll never loads the counts blob.
            let hasCounts = try await countsStore.hasCountsRow(
                modelID: slot.provider.modelID, modelVersion: slot.provider.modelVersion)
            if !hasCounts { return true }
            let count: Int
            if let cached = indexedCount { count = cached }
            else {
                // One SELECT COUNT(*), not a read of every state row.
                count = try await indexState.activeIndexedCount()
                indexedCount = count
            }
            let gate = max(Self.basisRetrainGrowthFloor,
                           Int((Double(trained) * Self.basisRetrainGrowthFraction).rounded(.up)))
            if count - trained >= gate { return true }
        }
        return false
    }
}
