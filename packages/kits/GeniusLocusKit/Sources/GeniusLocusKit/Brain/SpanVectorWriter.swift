import Foundation
import MootProductIdentity
import CorpusKit
import LocusKit
import OSLog
import SubstrateKernel
import SynapseKit

// MARK: - SpanVectorWriter (seam over VectorStore.writeSpanVectors)
//
// The duty writes through a protocol so tests inject a recording writer; the
// production writer is the estate's SynapseKit store, stamping every row with
// the cycle's `now` (the house rule: no clock inside an engine).
internal protocol SpanVectorWriter: Sendable {
    func writeSpanVectors(
        itemID: String,
        modelID: String,
        modelVersion: String,
        spans: [SpanVectorInput]
    ) async throws
    /// The batch's writes are one publication: opened before the first
    /// drawer's write and closed after the last, so the store stages the
    /// batch in its deferred window and pays one sidecar write and one index
    /// publication per batch instead of one per drawer. Per-drawer publication
    /// made every drawer cost the size of the array.
    func beginBatch() async throws
    func endBatch() async throws
    /// Write several drawers' span sets as ONE storage transaction, all or
    /// nothing, each exactly as `writeSpanVectors(itemID:...)` would. The
    /// batch's drawers go through this so a span batch pays one commit (and
    /// on SQLite one WAL autocheckpoint check) instead of one per drawer.
    func writeSpanVectors(_ writes: [SpanVectorWrite]) async throws
}
