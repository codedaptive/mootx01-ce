import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import CryptoKit
import CorpusKit
import EngramLib
import FactExtractionKit
import LocusKit
import PersistenceKit
import SynapseKit
import SubstrateTypes

public extension GeniusLocusKit {
    /// Delete the span rows of `rowID` under every encoder lane of `handle`
    /// (`encoderLaneModelIDs(for:)`). Fail-closed: a delete failure surfaces
    /// as `VerbError.crossKitVectorDeleteFailed` naming the row and the lane,
    /// so the caller seals the orphan audit instead of a success. Called by
    /// `expunge` step 2 and by `runExpungeIntegritySweep`.
    func scrubEncoderLanes(
        _ handle: EstateHandle, vectorStore: VectorStore, rowID: String
    ) async throws {
        for modelID in await encoderLaneModelIDs(for: handle) {
            do {
                try await vectorStore.deleteSpanVectors(itemID: rowID, modelID: modelID)
            } catch {
                throw VerbError.crossKitVectorDeleteFailed(
                    rowID: rowID,
                    reason: "encoder lane \(modelID) span delete failed: \(error.localizedDescription)"
                )
            }
        }
    }
}
