import Foundation
import MootProductIdentity
import CorpusKit
import LocusKit
import OSLog
import SubstrateKernel
import SynapseKit

// MARK: - SpanEncodeDuty

/// Drain duty for the `spanEncode` standing signal (signal 13, REM-ALPHA, 30 s).
///
/// Encodes unindexed drawers into int8 span vectors during REM-ALPHA cycles
/// and sets bit 27 (spanIndexed, contract §5) when the write completes.
///
/// Registered in `registerDefaultStandingSignals` as signal 13. The duty never blocks
/// the query path; it runs only when the encoder is non-nil. `now` is always
/// a parameter; no `Date()` is called inside.
public enum SpanEncodeDuty {

    public static let defaultBatchSize = 64
    static let spanWriteChunkSize = 8

    /// One drawer's plan in a batch: the drawer, the word bounds of its
    /// spans, and its range in the batch's text list (`planSpanBatch`).
    typealias SpanBatchPlan = (item: SpanDrawerItem, bounds: [(start: Int, end: Int)], range: Range<Int>)

    /// One drawer's span set encoded and waiting for the liveness recheck
    /// and the write.
    typealias StagedSpanWrite = (item: SpanDrawerItem, write: SpanVectorWrite)

    // MARK: - Public entry point (contract signature)

    public static func encodeBatch(
        estate: LocusKit.Estate,
        encoder: (any SpanEncoder)?,
        store: VectorStore,
        limit: Int = defaultBatchSize,
        gate: ForegroundGate? = nil,
        now: Date
    ) async throws -> SpanEncodeBatchResult {
        let context = EstateSpanContext(estate: estate)
        let writer = VectorStoreSpanWriter(store: store, filedAt: now)
        return try await _encodeBatch(
            context: context, encoder: encoder, writer: writer, limit: limit, gate: gate, now: now)
    }
}
