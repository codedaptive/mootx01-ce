// CorpusContentEngine+PrepareIndex.swift
// One function of 122 lines (141 with its doc comment); with the module imports the file passes 150 lines.
// It stays whole under the small-files conversion's no-logic-change rule.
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
    /// Produce every derived row and return the final checkpoint without
    /// committing it. The durable queue uses this seam to publish maintained
    /// counts and all corresponding checkpoints atomically at batch close.
    ///
    /// `drainBatchNow` is non-nil only for a record the queue drain indexes on
    /// this per-record path (a token-window passage record: passage units
    /// replace and delete durable rows per record, so it cannot join the
    /// drain's parallel whole-content embed). Coverage is a write about the
    /// batch: it takes the batch instant while the returned checkpoint keeps `now`.
    ///
    /// `desiredClaims` is the claim set the record is written under. The drain
    /// passes the set it registered once at the batch instant, so this call does
    /// not refresh the claims at the job's instant; nil registers the desired set
    /// here at `now` and uses the set that returns. A slot writes its float
    /// (vectorIndex 1) rows only when the set holds its lane-1 key, and is marked
    /// covered either way.
    ///
    /// `passHeld` says the caller holds the reindex pass gate (first ingest then
    /// trains without it). `onlyModelIDs` is applied as `settleSlotFilter` says.
    func prepareIndex(
        record: CorpusContentRecord, appliedCursor: String?, force: Bool, now: Date,
        slotScope: SlotScope, passHeld: Bool, drainBatchNow: Date? = nil,
        desiredClaims: Set<VectorRepresentationKey>? = nil, onlyModelIDs: Set<String>? = nil
    ) async throws -> CorpusIndexState? {
        // Idempotence anchor: when the checkpoint already covers this exact
        // (revision, digest, indexVersion) AND the row is not soft-deleted,
        // the derived rows are complete — replaying the change writes NOTHING.
        // `force` (reindex after a retrain) bypasses the short-circuit.
        // !existing.isRemoved: a removed row must always be re-indexed on
        // re-ingest regardless of revision/digest (the remove path resets
        // revision to 0, so this guard fires naturally — the explicit check
        // is belt-and-suspenders for future callers).
        let existing = !force || onlyModelIDs != nil ? try await indexState.state(for: record.id) : nil
        if !force,
           let existing,
           !existing.isRemoved,
           existing.revision == record.revision,
           existing.digest == record.digest,
           existing.indexVersion == Self.indexVersion {
            return nil
        }
        let claimSet: Set<VectorRepresentationKey>
        if let desiredClaims {
            claimSet = desiredClaims
        } else {
            claimSet = try await registerDesiredClaims(now: now)
        }
        if slotScope == .all {
            try await firstIngestTrainIfNeeded(now: now, passHeld: passHeld, onlyModelIDs: onlyModelIDs)
        }
        let filter = try await settleSkippedSlots(onlyModelIDs: onlyModelIDs, existing: existing, record: record)

        // Determine this record's index units.
        let units = try await replaceUnits(for: record, now: now)

        // BM25: replace the record's postings with the new units'.
        for unit in units {
            try await invertedIndex.index(
                itemID: unit.key,
                tokens: CorpusDefaultTokenizer().keywordTokens(unit.text)
            )
        }

        // Vectors: exact-key scoped replace per model — delete the
        // record's PRIOR keys (previous units), then upsert fresh rows.
        // Attached mode writes the binary (Hamming) row for the DEFAULT
        // slot only: every GLK binary reader probes `corpus.modelID`
        // (slots[0]); non-default binary rows would be unreachable weight.
        // Standalone keeps per-slot binary lanes (its recall surface can
        // probe any slot).
        var rows: [VectorPayloadInput] = []
        var covered: [(contentID: CorpusContentID, modelID: String, basisDigest: String)] = []
        rows.reserveCapacity(units.count * slots.count * 2)
        for (slotIndex, slot) in slots.enumerated() {
            switch slotScope {
            case .all: break
            case .statelessOnly:
                if slot.freshBasisBlob != nil { continue }
            case .slot(let targetModelID):
                if slot.provider.modelID != targetModelID { continue }
            }
            if filter.skipped.contains(slot.provider.modelID) { continue }
            // A trainable slot with no trained basis cannot embed; the
            // train + backfill phases cover it (never write vectors or
            // coverage under the untrained digest).
            if slot.freshBasisBlob != nil && slot.basisDigest == Self.untrainedDigest {
                continue
            }
            let writeBinary = slotIndex == 0 || configuration.mode == .standalone
            let writeFloat = claimSet.contains(VectorRepresentationKey(
                modelID: slot.provider.modelID, modelVersion: slot.provider.modelVersion,
                vectorIndex: 1))
            for unit in units {
                // Dense lane: use effectiveDenseText (denseText when set,
                // which it is for every whole-content unit; a passage unit's
                // verbatim sub-span otherwise). BM25 tokenisation above always
                // uses unit.text (the lexical surface) — the two paths are
                // kept independent.
                let (engram, floats) = try await slot.provider.embedPair(unit.effectiveDenseText)
                if writeBinary {
                    rows.append(VectorPayloadInput(
                        itemID: unit.key, vectorIndex: 0,
                        payload: VectorPayload(engram: engram),
                        modelID: slot.provider.modelID,
                        modelVersion: slot.provider.modelVersion,
                        filedAt: record.filedAt))
                }
                if writeFloat, !floats.isEmpty {
                    rows.append(VectorPayloadInput(
                        itemID: unit.key, vectorIndex: 1,
                        payload: try RIRepresentation.storagePayload(floats: floats, modelID: slot.provider.modelID),
                        modelID: slot.provider.modelID,
                        modelVersion: slot.provider.modelVersion,
                        filedAt: record.filedAt))
                }
            }
            covered.append((record.id, slot.provider.modelID, slot.basisDigest))
        }
        if !rows.isEmpty {
            try await vectorStore.addPayloads(rows)
        }
        // Coverage rows AFTER the vector rows are durable — coverage never
        // overstates the vectors table (and the checkpoint below never
        // overstates coverage).
        try await coverageStore.markCovered(covered, now: drainBatchNow ?? now)

        // Build the checkpoint bitmap: lexically_indexed=1, has_dense_text from
        // record, and coverage bits + generation for any registered-slot providers
        // covered in this pass. All three facts are included in the initial write
        // so the checkpoint row is authoritative without a subsequent bitmap update.
        let bitmap = checkpointBitmap(record: record, covered: covered, carried: filter.carried)
        // The caller publishes this checkpoint LAST.
        let checkpoint = CorpusIndexState(
            contentID: record.id, revision: record.revision, digest: record.digest,
            indexVersion: Self.indexVersion, appliedCursor: appliedCursor, updatedAt: now,
            operationalBitmap: bitmap)
        Intellectus.report(.metric(
            name: "corpus.content.indexed", value: 1.0,
            tags: ["kit": "CorpusKit"], ts: Date().timeIntervalSince1970))
        return checkpoint
    }
}
