// Over 150 lines: runExpungeIntegritySweep(_:now:) is one function; splitting its body would be a logic change.
import Foundation
import IntellectusLib
import CryptoKit
import CorpusKit
import EngramLib
import FactExtractionKit
import LocusKit
import PersistenceKit
import SynapseKit
import SubstrateTypes

public extension GeniusLocusKit {
    // MARK: - Expunge integrity sweep

    /// Run the expunge integrity sweep for a single estate.
    ///
    /// The sweep detects tombstoned rows that have no sealed "tombstone" or
    /// "expungeOrphan" audit event — the crash-window scenario where step 1
    /// of the §B-2a expunge (LocusKit storage tombstone+scrub) ran, but the
    /// process crashed before step 3 (the audit seal) completed.
    ///
    /// For each crash-window row, the sweep:
    ///   1. Re-attempts the cross-kit vector+corpus delete. This includes:
    ///      - `corpus.removeContent` — scrubs BM25 + semantic-embedding index
    ///      - `vectorStore.deleteAllVectors(distillation-features-v1)` — scrubs
    ///        the structural fingerprint lane, unconditional on corpus presence
    ///      - `vectorStore.deleteSpanVectors(encoder model id)` for every
    ///        `encoder_models` registry id plus the registered encoder — scrubs
    ///        the int8 span rows the `spanEncode` duty wrote, unconditional on
    ///        corpus presence
    ///      - `vectorStore.deleteAllVectors(corpus model id)` — scrubs the
    ///        semantic embedding lane (requires corpus for model id)
    ///   2. Seals a synthetic "expungeOrphan" audit event via
    ///      `sealExpungeOrphanAuditSynthetic` to close the audit gap.
    ///      Both the success and failure paths seal the orphan event — the
    ///      original gate event was lost in the crash and cannot be recovered.
    ///
    /// Returns a partial-success result: per-row errors are collected rather
    /// than propagated, so a single-row failure does not abort the sweep.
    /// A fatal error (the orphan query itself fails) propagates directly.
    ///
    /// This is a maintenance function, not a verb. Callers should invoke it
    /// at application startup or on a periodic maintenance timer, AFTER all
    /// per-estate Corpus and VectorStore instances have been registered (they
    /// are registered after `open`, not during it).
    ///
    /// Deterministic: `now` is the caller's wall-clock snapshot; the sweep
    /// does not call `Date()` internally.
    ///
    /// - Parameters:
    ///   - handle: the open estate to sweep.
    ///   - now: sweep wall-clock snapshot.
    /// - Returns: a `ExpungeIntegritySweepResult` with counts and any
    ///   per-row seal errors.
    /// - Throws: `GeniusLocusKitError.underlyingEstateFailure` when the
    ///   orphan-set query itself fails (estate is unusable for sweep).
    func runExpungeIntegritySweep(
        _ handle: EstateHandle,
        now: Date
    ) async throws -> ExpungeIntegritySweepResult {
        let estate = try estate(for: handle)

        // Query for tombstoned rows without an expunge audit. Fatal on error:
        // we cannot enumerate the orphan set to sweep it.
        let orphanedRows: [LocusKit.Drawer]
        do {
            orphanedRows = try await estate.tombstonedRowsWithoutExpungeAudit()
        } catch {
            throw GeniusLocusKitError.underlyingEstateFailure(
                reason: "expunge integrity sweep: orphan-query failed for estate \(handle.estateUUID.uuidString): \(error)"
            )
        }

        guard !orphanedRows.isEmpty else {
            // No-op: every tombstoned row already has an audit. Common case
            // on a healthy estate; zero work done.
            return ExpungeIntegritySweepResult()
        }

        let corpus = corpusKits[handle]
        let vectorStore = vectorStores[handle]
        let nowMillis = EpochMillis.from(now)
        var result = ExpungeIntegritySweepResult()

        for drawer in orphanedRows {
            let rowID = drawer.id

            // Re-attempt the cross-kit vector+corpus delete (step 2 of the
            // §B-2a expunge). The sweep also scrubs chunk text: it enforces the
            // full destruction contract, not only recall suppression.
            var deleteError: Error? = nil
            if corpus != nil || vectorStore != nil {
                do {
                    if let corpus {
                        // Shared-content 1.1: clear derived state (no second copy
                        // exists to scrub — the Drawer row is the only text home).
                        try await corpus.removeContent(id: rowID, now: now)
                    }
                    if let vectorStore {
                        // Distillation lane scrub (GENIUSLOCUSKIT_SPEC § B-2b step 3a):
                        // the distillation-features-v1 entry is keyed
                        // by the SOURCE drawer id. UNCONDITIONAL on the corpus
                        // handle — the lane exists independently of the semantic
                        // embedding lane, and an orphaned structural fingerprint
                        // leaks a content-derived signature past the destruction
                        // contract. Runs BEFORE the corpus-model delete so the
                        // fingerprint lane is scrubbed even when the corpus-less
                        // branch below would fail the semantic-lane delete.
                        try await vectorStore.deleteAllVectors(
                            itemID: rowID,
                            modelID: Self.distillationLaneModelID
                        )
                        // SECURITY: encoder-lane scrub, same invariant as the
                        // live expunge step 2 — the crash-window row's int8
                        // span rows live under the encoder model id(s), which
                        // neither the distillation nor the corpus-model delete
                        // reaches. Unconditional on the corpus handle.
                        try await scrubEncoderLanes(
                            handle, vectorStore: vectorStore, rowID: rowID)
                        if let corpus {
                            let modelID = await corpus.modelID
                            try await vectorStore.deleteAllVectors(itemID: rowID, modelID: modelID)
                        } else {
                            // Standalone VectorStore without Corpus: modelID unavailable.
                            // The delete cannot complete; this row remains orphaned.
                            // Mirrors the live expunge path (§B-2a), which raises
                            // crossKitVectorDeleteFailed in the same scenario.
                            throw VerbError.crossKitVectorDeleteFailed(
                                rowID: rowID,
                                reason: "standalone VectorStore registered without a Corpus — modelID unavailable for deleteAllVectors; manual cleanup required"
                            )
                        }
                    }
                } catch {
                    deleteError = error
                }
            } else {
                // Neither corpus nor vectorStore is registered for this estate.
                // No cross-kit stores are active, so there is no in-scope data to
                // delete. The audit seal below closes the gap. Note: if corpus or
                // vector stores were registered at capture time but have since been
                // deprovisioned (e.g. after a restart), any residual data in those
                // stores is outside the sweep's reach — the estate operator must
                // ensure consistent provisioning across restarts.
                GLKLog.kit.info(
                    "expunge integrity sweep: neither corpus nor vectorStore registered for estate \(handle.estateUUID.uuidString, privacy: .public) — sealing audit without cross-kit cleanup for rowID=\(rowID, privacy: .public)"
                )
            }

            // Seal a synthetic "expungeOrphan" audit in both cases.
            // The original gate event was lost in the crash window; the
            // "expungeOrphan" verb closes the audit gap honestly.
            do {
                try await estate.sealExpungeOrphanAuditSynthetic(rowID: rowID, now: nowMillis)
                if deleteError == nil {
                    result.remediatedCount += 1
                } else {
                    result.orphanedCount += 1
                }
            } catch {
                // Seal also failed: note the per-row error; do not abort the sweep.
                let desc: String
                if let de = deleteError {
                    desc = "\(rowID): re-delete failed (\(de)); sweep audit-seal also failed: \(error)"
                } else {
                    desc = "\(rowID): re-delete succeeded but sweep audit-seal failed: \(error)"
                }
                result.perRowErrors.append(desc)
            }
        }

        return result
    }
}
