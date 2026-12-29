import Foundation
import MootProductIdentity
import CorpusKit
import LocusKit
import OSLog
import SubstrateKernel
import SynapseKit

extension SpanVectorWriter {
    func beginBatch() async throws {}
    func endBatch() async throws {}
    /// A writer with no batch form writes the drawers one by one.
    func writeSpanVectors(_ writes: [SpanVectorWrite]) async throws {
        for write in writes {
            try await writeSpanVectors(itemID: write.itemID, modelID: write.modelID,
                                       modelVersion: write.modelVersion, spans: write.spans)
        }
    }
}
