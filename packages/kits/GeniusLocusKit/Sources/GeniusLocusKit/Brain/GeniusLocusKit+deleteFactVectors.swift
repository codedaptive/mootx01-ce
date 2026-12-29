import Foundation
import MootProductIdentity
import CorpusKit
import LocusKit
import OSLog
import SubstrateKernel
import SubstrateTypes
import SynapseKit

extension GeniusLocusKit {
    /// Delete `factID`'s span rows under every encoder lane of `handle`
    /// (`encoderLaneModelIDsStrict(for:)`: every registry model plus the
    /// registered encoder), then clear its bit 14. The estate is resolved
    /// first, then the lanes. The bit is cleared only after rows were
    /// deleted under every lane the estate's encoder registry or the
    /// registered encoder names, because the retired-fact sweep selects
    /// holders on bit 14: a bit cleared while rows remain orphans them for
    /// good. Rows written under a model that neither names are outside every
    /// lane read and are not covered: they are not deleted, and the bit is
    /// cleared regardless. So this throws, leaving the bit
    /// set for the sweep or the next open to retry, when the lane read
    /// throws (the registry cannot be read, or the handle is not in the estate registry),
    /// when it names no lane, or on the first failed delete.
    func deleteFactVectors(_ handle: EstateHandle, store: VectorStore, factID: String) async throws {
        let estate = try estate(for: handle)
        let lanes = try await encoderLaneModelIDsStrict(for: handle)
        guard !lanes.isEmpty else {
            throw GeniusLocusKitError.underlyingEstateFailure(
                reason: "deleteFactVectors: no encoder lane is known for fact \(factID); bit 14 left set")
        }
        for modelID in lanes {
            try await store.deleteSpanVectors(itemID: factID, modelID: modelID)
        }
        _ = try await estate.setFactVectorsIndexed(factID: factID, indexed: false)
    }
}
