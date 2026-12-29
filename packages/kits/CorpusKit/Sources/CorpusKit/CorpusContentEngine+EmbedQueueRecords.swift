// CorpusContentEngine+EmbedQueueRecords.swift
// Embeds a queue batch's records off the actor.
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
    /// Embed `records` using bounded parallelism (≤ `cap` tasks active at once),
    /// returning one `PreparedStructuralRecord` per input record in the SAME
    /// ORDER as the input. No storage writes occur — this is pure compute: each
    /// worker calls `embedPair` for every active provider slot and accumulates
    /// keyword tokens from `record.lexicalIndexText` (the verbatim text plus
    /// the ssc_facts supplement), the same document the per-record path writes.
    ///
    /// The provider snapshot is built once from the current actor state before
    /// any tasks are spawned, so there is no actor re-entry during the parallel
    /// phase. Callers are responsible for the subsequent serial storage writes
    /// (BM25, vectorStore.addPayloads, coverageStore.markCovered).
    ///
    /// `slotScope` follows the same semantics as `indexWholeContentBatch`:
    ///   - `.all`: embed across every active provider slot.
    ///   - `.statelessOnly`: skip trainable slots (migration / backfill path).
    ///   - `.slot(String)`: embed exactly one provider by model ID.
    ///
    /// `laneScope` selects which derived lanes are written:
    ///   - `.all`: BM25 tokens + binary (vectorIndex 0) + dense (vectorIndex 1).
    ///   - `.dense`: dense float lane only; BM25 tokens are returned empty
    ///     (the caller skips the BM25 write), binary rows are not produced,
    ///     and non-trainable slots are excluded.
    ///
    /// `desiredClaims` is the set the caller's registration step returned: a slot
    /// writes its dense (vectorIndex 1) row only when the set holds its lane-1 key,
    /// and is marked covered either way.
    ///
    /// `coveredBySlot`: optional pre-fetched coverage keyed by modelID.
    ///   When provided, (record, slot) pairs already covered under the active
    ///   basis digest are skipped — their vectors are current and re-embedding
    ///   is waste.
    ///
    /// `onRecordEncoded` runs once per prepared record: in its worker task, or
    /// serially on the actor when no provider slot is active. Drain-only: direct
    /// indexing and reindexing must not advance the drain's progress counter.
    ///
    /// Every vector row is filed at its own record's `filedAt`, never at the
    /// instant of the pass that re-embeds it, so a reindex, retrain or drain
    /// keeps each record's date and recency stays the order of the records'
    /// dates (S-202).
    func embedQueueRecords(
        _ records: [CorpusContentRecord],
        desiredClaims: Set<VectorRepresentationKey>,
        slotScope: SlotScope,
        laneScope: LaneScope = .all,
        coveredBySlot: [String: Set<CorpusContentID>] = [:],
        cap: Int,
        onRecordEncoded: (@Sendable () -> Void)? = nil
    ) async throws -> [PreparedStructuralRecord] {
        guard !records.isEmpty else { return [] }
        // Build an immutable provider snapshot from current actor state once,
        // so the parallel tasks never re-enter the actor for slot reads.
        let providers = slots.enumerated().compactMap { index, slot -> StructuralProvider? in
            if slotScope == .statelessOnly, slot.freshBasisBlob != nil { return nil }
            if case .slot(let targetModelID) = slotScope,
               slot.provider.modelID != targetModelID { return nil }
            // Dense-only lane excludes non-trainable providers (deterministic, NL):
            // their vectors are item-local and unchanged by a basis retrain.
            if laneScope == .dense, slot.freshBasisBlob == nil { return nil }
            // A trainable slot with no trained basis cannot embed yet.
            if slot.freshBasisBlob != nil, slot.basisDigest == Self.untrainedDigest { return nil }
            // Binary (Hamming) lane: default slot in attached mode, all slots in standalone.
            // Dense-only lane omits binary entirely — only vectorIndex 1 rows are written.
            let writeBinary = (index == 0 || configuration.mode == .standalone)
                && laneScope == .all
            return StructuralProvider(
                provider: slot.provider,
                modelID: slot.provider.modelID,
                modelVersion: slot.provider.modelVersion,
                basisDigest: slot.basisDigest,
                writeBinary: writeBinary,
                writeFloat: desiredClaims.contains(VectorRepresentationKey(
                    modelID: slot.provider.modelID,
                    modelVersion: slot.provider.modelVersion,
                    vectorIndex: 1)))
        }
        // No active providers: return skeleton records (BM25 will still run for .all).
        guard !providers.isEmpty else {
            return records.map { record in
                let prepared = PreparedStructuralRecord(
                    record: record,
                    tokens: laneScope == .dense
                        ? [] : CorpusDefaultTokenizer().keywordTokens(record.lexicalIndexText),
                    vectorRows: [],
                    covered: [])
                onRecordEncoded?()
                return prepared
            }
        }
        return try await boundedConcurrentMap(records, cap: cap) { record in
            var rows: [VectorPayloadInput] = []
            rows.reserveCapacity(providers.count * 2)
            var covered: [(CorpusContentID, String, String)] = []
            covered.reserveCapacity(providers.count)
            // Dense lane uses effectiveDenseText (denseCompositionText when set,
            // text otherwise). BM25 tokens always use the lexical text.
            let denseText = record.effectiveDenseText
            for target in providers {
                // Coverage gate: skip (record, slot) pairs already current under
                // the active basis digest. Their vectors are durable — re-embedding
                // produces the same result at wasted compute cost.
                if coveredBySlot[target.modelID]?.contains(record.id) == true { continue }
                let (engram, floats) = try await target.provider.embedPair(denseText)
                if target.writeBinary {
                    rows.append(VectorPayloadInput(
                        itemID: record.id, vectorIndex: 0,
                        payload: VectorPayload(engram: engram),
                        modelID: target.modelID, modelVersion: target.modelVersion,
                        filedAt: record.filedAt))
                }
                if target.writeFloat, !floats.isEmpty {
                    rows.append(VectorPayloadInput(
                        itemID: record.id, vectorIndex: 1,
                        payload: try RIRepresentation.storagePayload(floats: floats, modelID: target.modelID),
                        modelID: target.modelID, modelVersion: target.modelVersion,
                        filedAt: record.filedAt))
                }
                covered.append((record.id, target.modelID, target.basisDigest))
            }
            let prepared = PreparedStructuralRecord(
                record: record,
                // Dense-only lane: BM25 IDF weights are unchanged by a basis retrain;
                // return empty tokens so the caller skips the BM25 write. This keeps
                // existing IDF state intact — the same invariant recomposeDenseFloat
                // enforces for the single-ID distillation path.
                tokens: laneScope == .dense
                    ? [] : CorpusDefaultTokenizer().keywordTokens(record.lexicalIndexText),
                vectorRows: rows,
                covered: covered)
            onRecordEncoded?()
            return prepared
        }
    }
}
