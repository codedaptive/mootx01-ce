// CorpusContentEngine+OperationalBitmaps.swift
// Operational bitmaps for content checkpoints and coverage rows.
import EngramLib
import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import SubstrateTypes
import SynapseKit
import Synchronization

extension CorpusContentEngine {
    // MARK: - Operational bitmap helpers

    /// Build the operational bitmap for a real content checkpoint.
    /// Sets `lexically_indexed=1`, `has_dense_text=` from the record,
    /// and stamps the coverage mask + generation for any registered-slot
    /// providers in `covered` and the coverage bits in `carried`.
    func checkpointBitmap(
        record: CorpusContentRecord,
        covered: [(contentID: CorpusContentID, modelID: String, basisDigest: String)], carried: Int64 = 0
    ) -> Int64 {
        var bitmap = freshCheckpointBitmap()
        if record.denseCompositionText != nil {
            bitmap |= indexBitHasDenseText
        }
        // Fold coverage bits for any registered slots covered in this pass.
        var coverageBits = carried
        for (cid, modelID, _) in covered where cid == record.id {
            guard let k = coverageMaskBitOffset(for: modelID) else { continue }
            coverageBits |= 1 << (indexCoverageMaskShift + k)
        }
        if coverageBits != 0 {
            bitmap |= coverageBits
            let genField = (currentBasisGeneration & (indexGenerationModulus - 1))
                << indexGenerationShift
            bitmap |= genField
        }
        return bitmap
    }

    /// Update the operational_bitmap for every content row in `covered` to
    /// stamp the newly covered slots and the current basis generation.
    /// Called AFTER coverageStore.markCovered to keep the bitmap in sync.
    /// Unregistered providers (no slot in the registry) are silently skipped —
    /// their coverage is tracked only in corpus_provider_coverage.
    func stampCoverageBitmaps(
        covered: [(contentID: CorpusContentID, modelID: String, basisDigest: String)]
    ) async throws {
        // Aggregate coverage additions per contentID.
        var additions: [CorpusContentID: Int64] = [:]
        for (contentID, modelID, _) in covered {
            guard let k = coverageMaskBitOffset(for: modelID) else { continue }
            additions[contentID, default: 0] |= 1 << (indexCoverageMaskShift + k)
        }
        guard !additions.isEmpty else { return }
        let genField = (currentBasisGeneration & (indexGenerationModulus - 1))
            << indexGenerationShift
        for (contentID, coverageBits) in additions {
            guard let state = try await indexState.state(for: contentID) else { continue }
            // Clear old generation field and OR in new coverage bits + new generation.
            let clearedGen = state.operationalBitmap & ~indexGenerationMask
            let newBitmap = clearedGen | coverageBits | genField
            guard newBitmap != state.operationalBitmap else { continue }
            try await indexState.updateBitmap(contentID: contentID, bitmap: newBitmap)
        }
    }
}
