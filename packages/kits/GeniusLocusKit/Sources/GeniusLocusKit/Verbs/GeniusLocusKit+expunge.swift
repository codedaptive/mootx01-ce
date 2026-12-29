// Over 150 lines: expunge(_:_:now:) is one function; splitting its body would be a logic change.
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
    // MARK: - expunge

    /// Tombstone a drawer in the estate addressed by `handle`, zeroize its
    /// content blob, and purge its vector embedding(s) from SynapseKit/CorpusKit.
    ///
    /// Raises `VerbError.expungeNotConfirmed` at the GLK boundary when
    /// `frame.confirmation` is false; the substrate is not reached.
    ///
    /// With confirmation, dispatches in two steps followed by an audit seal.
    /// The audit seal ordering satisfies §B-2a: the success audit event is
    /// appended ONLY after both steps complete, so the audit log never
    /// records success when the cross-kit vector delete failed.
    ///
    /// **Step 1 — Storage expunge (LocusKit):** tombstones the drawer row and
    /// zeroes its content blob atomically. The audit event is NOT sealed here;
    /// it is returned for the deferred seal in step 3.
    /// Failure raises `VerbError` via `remap` and the cross-kit step is not
    /// attempted. Validation (confirmation flag, LocusKit S-3 ever-accepted check, row existence) runs
    /// inside LocusKit before any mutation — the vector is not touched until
    /// step 2 confirms the storage half completed.
    ///
    /// **Step 2 — Cross-kit vector delete (GLK orchestration, fail-closed):**
    /// when an engine is registered, calls `corpus.removeContent(id:now:)`, passing the verb's `now`, to purge
    /// BM25 index entries and Drawer-keyed vector embeddings by exact key
    /// (shared-content 1.1: no second text copy exists to scrub). When a standalone
    /// `VectorStore` is also registered (`.glk` estate), additionally scrubs
    /// three vector lanes keyed by the drawer id: the distillation
    /// fingerprint lane (`deleteAllVectors(distillation-features-v1)`), the
    /// encoder span lanes (`deleteSpanVectors` under every `encoder_models`
    /// registry id plus the session's registered encoder — the `spanEncode`
    /// duty's int8 span rows live under the encoder's own model id, not the
    /// corpus model id) and the corpus model lane (`deleteAllVectors(corpus
    /// model id)`, which also invalidates the standalone store's resident
    /// array; the corpus and the standalone store share backing storage but
    /// maintain separate in-memory indexes). Failure in any lane seals an
    /// `"expungeOrphan"` audit event (the record of partial completion)
    /// and then raises `VerbError.crossKitVectorDeleteFailed`.
    ///
    /// **Step 3 — Audit seal:** on success, seals the gate-produced `"tombstone"`
    /// event from step 1. On step-2 failure, seals an `"expungeOrphan"` event
    /// that bridges to `UnifiedAuditVerb.expunge` in the GLK unified log, making
    /// the partial outcome detectable via the substrate audit trail.
    ///
    /// When no Corpus or VectorStore is registered (`.locusOnly`), Step 2 is a
    /// no-op and the success audit seals immediately after step 1.
    ///
    /// **`now` threading:** the same `Date` value flows through all three steps
    /// so HLC stamps are monotone and deterministic — `Date()` is never called
    /// inside the engine (spec I-6).
    ///
    /// **The caller's unlock (LOCUSKIT_SPEC § B-8c):**
    /// `frame.sensitivityCeiling` goes down to the storage tombstone, which
    /// reads each record's tier, read up, inside its own transaction. A
    /// record above the unlock is skipped and counted in
    /// `ExpungeVerbOutcome.skippedAboveUnlock`, never a not-found error.
    /// `frame.exportableOnly` goes down the same way: under it a record that
    /// is not public is skipped and counted in
    /// `ExpungeVerbOutcome.skippedNotExportable`. A skipped target ends the
    /// verb after step 1: nothing was written, so no vector, checkpoint or
    /// dataset table is touched and no audit is sealed.
    ///
    /// **Partial outcome (SPEC B-8b):** the storage expunge refuses
    /// some lineage siblings within the unlock (ever accepted (LocusKit S-3), an id
    /// that is not a UUID, or refused by the gate (a corrupt row only)) and
    /// preserves them byte-identical. The returned `ExpungeVerbOutcome` names
    /// those refused members; step 2 deletes vectors ONLY for members that were actually
    /// scrubbed, so a refused sibling keeps both its content and its vector
    /// (deleting the vector of a surviving row would make it readable by id
    /// but invisible to search — a third inconsistent state). The result is
    /// deliberately NOT `@discardableResult`: an expunge that refused a
    /// sibling is not a success, and a caller that summarises it as one is
    /// the defect.
    func expunge(
        _ handle: EstateHandle, _ frame: ExpungeFrame, now: Date
    ) async throws -> ExpungeVerbOutcome {
        try requireMounted(handle, verb: "expunge")
        guard frame.confirmation else {
            throw VerbError.expungeNotConfirmed(rowID: frame.rowID)
        }
        let estate = try estate(for: handle)

        // Step 0.5 — Pre-read for the dataset cascade.
        //
        // The storage expunge (step 1) zeroes the content blob, so any
        // DatasetHandleContent JSON must be decoded BEFORE tombstoning.
        // If the pre-read returns no row, or the drawer is not a dataset
        // handle, we proceed without a cascade — step 1 will surface a
        // drawerNotFound error if the row genuinely doesn't exist. A pre-read
        // that ERRORS does not reach here; it is remapped and thrown below
        // (fail-closed). The pre-read decides nothing about access: the
        // caller's unlock is checked by the storage tombstone inside its own
        // transaction (LOCUSKIT_SPEC § B-8c), and the cascade below runs only
        // when that tombstone scrubbed the target.
        let preReadDrawer: Drawer?
        do {
            preReadDrawer = try await estate.drawerById(rowID: frame.rowID)
        } catch {
            throw remap(verb: "expunge", estateID: handle.estateUUID.uuidString, error: error)
        }

        let datasetIdToErase: UUID?
        if let datasetDrawer = preReadDrawer,
           datasetDrawer.contentKind == .dataset,
           let handleContent = try? DatasetHandleContent.decode(from: datasetDrawer.content) {
            datasetIdToErase = handleContent.datasetId
        } else {
            datasetIdToErase = nil
        }

        // Snapshot before content is scrubbed, for the wing-lexicon fold; the
        // fold runs only over the set the storage expunge scrubbed
        // (`scrubbedIDs`). A sibling filed between this read and the expunge's
        // transaction is erased but has no snapshot here, so its lexicon terms
        // are not folded out (open ruling R-LEX).
        let priorLineage = try await estate.lineageChain(for: frame.rowID)
        var priorByID: [String: Drawer] = [:]
        for id in priorLineage.isEmpty ? [frame.rowID] : priorLineage {
            if let row = try await estate.drawerById(rowID: id) { priorByID[id] = row }
        }

        // Step 1 — LocusKit storage expunge (deferred seal).
        //
        // The audit event is NOT sealed here. It is returned for the deferred
        // seal in step 3 so the audit log only records success after the
        // cross-kit delete (§B-2a ordering). Storage failure remaps via remap
        // and aborts; the cross-kit step is never reached.
        // expungeReturningUnsealedEvent returns the full ExpungeOutcome:
        // the unsealed audit event, the count of records skipped above the
        // caller's unlock (read up, inside the transaction), the ids of
        // siblings within the unlock left untouched — refused as ever
        // accepted (LocusKit S-3), refused for an id that is not a UUID, or refused by
        // the gate (a corrupt row only) — and the ids it scrubbed. A target
        // within the unlock that was ever accepted throws here, before any
        // vector is touched (LocusKit S-3 protects the row).
        let storageOutcome: DrawerStore.ExpungeOutcome
        do {
            storageOutcome = try await estate.expungeReturningUnsealedEvent(
                rowID: frame.rowID,
                reason: frame.reason,
                confirmation: frame.confirmation,
                sensitivityCeiling: frame.sensitivityCeiling,
                exportableOnly: frame.exportableOnly,
                now: now
            )
        } catch let e as LocusKitError {
            throw remap(verb: "expunge", estateID: handle.estateUUID.uuidString, error: e)
        } catch {
            throw remap(verb: "expunge", estateID: handle.estateUUID.uuidString, error: error)
        }

        // A target outside the caller's unlock (above its tier, or not
        // public under its exportable-only posture) was skipped: nothing was
        // written, so there is nothing to delete, cascade or seal. The skip
        // is a count in the outcome, never an error (LOCUSKIT_SPEC § B-8c).
        guard !storageOutcome.scrubbedIDs.isEmpty else {
            return ExpungeVerbOutcome(
                refusedSiblingIDs: storageOutcome.refusedSiblingIDs,
                skippedAboveUnlock: storageOutcome.skippedAboveUnlock,
                skippedNotExportable: storageOutcome.skippedNotExportable,
                tombstonedCount: 0)
        }
        // Force-unwrap is a deliberate programmer-error trap: the storage
        // tombstone always returns the unsealed event when it scrubbed the
        // target; nil beside a non-empty scrubbedIDs is a contract violation
        // in DrawerStore that must not be silently swallowed. The named
        // method is the only valid deferred-seal path.
        let unsealedEvent: AuditEvent = storageOutcome.auditEvent!

        // Step 2 — Cross-kit vector delete (fail-closed; must not be silent).
        //
        // GLK is the composition layer responsible for coordinating the cross-kit
        // vector delete on expunge (GENIUSLOCUSKIT_SPEC §B-2a). The audit
        // seal is in step 3, so the audit log reflects the true outcome of the
        // full two-step delete.
        //
        // Fan-out: delete vectors for every lineage member the storage
        // expunge ACTUALLY scrubbed — the outcome's `scrubbedIDs`, the head
        // and each scrubbed sibling as the expunge's own transaction read the
        // lineage (SPEC B-8b). It is never a second
        // read of the lineage: a sibling filed after the expunge committed
        // keeps its vectors with its row. A refused sibling's content
        // survives byte-identical, so its vector must survive too; deleting
        // it would leave the row readable by id but invisible to search.
        let idsToDelete = storageOutcome.scrubbedIDs

        // Step 1.5 — Fact-extraction checkpoint cleanup. Best-effort and
        // independent of corpus/vectorStore registration: a retained
        // checkpoint (QueueKit's "fact-extraction-checkpoints" stream) holds
        // domain evidence — GroundedFactCandidate evidence quotes — keyed by
        // source drawer id. The fact-extraction debt scan that would
        // otherwise revisit and clean up a source's checkpoint excludes
        // tombstoned drawers, so an un-deleted row for an expunged source is
        // retained forever with no future pass that will ever look at it
        // again. Runs for every lineage member the storage expunge actually
        // scrubbed (idsToDelete — a refused sibling's checkpoint, if any,
        // survives with the rest of its content). A checkpoint-store
        // failure here must never abort the erase that already committed —
        // logged and swallowed, matching the orphan-audit posture below.
        do {
            let checkpoints = try await factCheckpoints(handle)
            for deleteId in idsToDelete {
                _ = try await checkpoints.delete(
                    id: Self.factWorkID(deleteId), stream: Self.factWorkStream)
            }
        } catch {
            GLKLog.kit.error(
                "expunge fact-extraction checkpoint cleanup failed — rowID=\(frame.rowID, privacy: .public) estate=\(handle.estateUUID.uuidString, privacy: .public) error=\(error.localizedDescription, privacy: .public)"
            )
        }

        let corpus = corpusKits[handle]
        let vectorStore = vectorStores[handle]

        if corpus != nil || vectorStore != nil {
            do {
                if vectorStore != nil {
                    try await removeContainerCentroidSources(handle, sourceIDs: idsToDelete, now: now)
                }
                for deleteId in idsToDelete {
                    try await foldWingLexiconMutation(handle, previous: priorByID[deleteId], current: nil, now: now)
                    if let corpus {
                        // Shared-content 1.1: the canonical text lives ONLY in the
                        // Drawer row LocusKit just tombstoned/zeroed — there is no
                        // second copy to scrub. Clearing the engine's derived state
                        // (BM25 postings + Drawer-keyed vectors, by exact key)
                        // completes the destruction contract.
                        try await corpus.removeContent(id: deleteId, now: now)
                    }
                    if let vectorStore {
                        // Distillation lane scrub (GENIUSLOCUSKIT_SPEC § B-2a step 2):
                        // the distillation-features-v1 entry is keyed by the
                        // SOURCE drawer id, so every expunged drawer may carry
                        // one. UNCONDITIONAL on the corpus handle — the lane
                        // exists independently of the semantic embedding lane,
                        // and an orphaned structural fingerprint would leak a
                        // content-derived signature past the destruction
                        // contract. Runs BEFORE the corpus-model delete so the
                        // lane is scrubbed even when the corpus-less branch
                        // below fails the semantic-lane delete.
                        try await vectorStore.deleteAllVectors(
                            itemID: deleteId,
                            modelID: Self.distillationLaneModelID
                        )
                        // SECURITY: encoder-lane scrub (destruction contract,
                        // GENIUSLOCUSKIT_SPEC §B-2a step 2). The spanEncode
                        // duty stores up to maxSpans int8 span vectors per
                        // drawer under the ENCODER's model id
                        // (`<model>-w<window>`), which is neither the
                        // distillation lane nor the corpus model id, so the
                        // two deletes around this one never touch them.
                        // Every registered encoder model id is scrubbed so no
                        // content-derived span embedding, dequantisation
                        // scale, word bound or content-version fingerprint
                        // outlives the erase. Same fail-closed block: a
                        // failure seals the orphan audit, never a success.
                        try await scrubEncoderLanes(
                            handle, vectorStore: vectorStore, rowID: deleteId)
                    }
                    if let vectorStore, let corpus {
                        // Invalidate the registered VectorStore's resident slot
                        // (Corpus's shared store) so findNearest does not
                        // surface the deleted vector.
                        let modelID = await corpus.modelID
                        try await vectorStore.deleteAllVectors(
                            itemID: deleteId,
                            modelID: modelID
                        )
                    } else if vectorStore != nil {
                        throw VerbError.crossKitVectorDeleteFailed(
                            rowID: deleteId,
                            reason: "standalone VectorStore registered without a Corpus — modelID unavailable for deleteAllVectors; manual cleanup required for estate \(handle.estateUUID.uuidString)"
                        )
                    }
                }
            } catch let e as VerbError {
                // Step 2 failed: seal an "expungeOrphan" audit event (honest record
                // that storage succeeded but cross-kit delete did not), then rethrow.
                // The row is tombstoned and its content is zeroed; the caller must not
                // report it as fully deleted because the vector embedding survived.
                do {
                    try await estate.sealExpungeOrphanAudit(
                        rowID: frame.rowID,
                        successEvent: unsealedEvent,
                        now: now
                    )
                } catch {
                    // Orphan-seal failure: the storage expunge is committed and the
                    // vector delete failed, but the audit trail also could not record
                    // the orphan state. Log at fault level so operators can identify
                    // and remediate dangling vectors via the row ID + estate.
                    GLKLog.kit.fault(
                        "expunge orphan-audit seal failed — rowID=\(frame.rowID, privacy: .public) estate=\(handle.estateUUID.uuidString, privacy: .public) sealError=\(error.localizedDescription, privacy: .public)"
                    )
                }
                throw e
            } catch {
                // Wrap unknown cross-kit errors, seal the orphan audit, then rethrow.
                do {
                    try await estate.sealExpungeOrphanAudit(
                        rowID: frame.rowID,
                        successEvent: unsealedEvent,
                        now: now
                    )
                } catch let sealError {
                    // Same as the VerbError path above: log at fault level so operators
                    // can scrape the log for dangling-vector remediation.
                    GLKLog.kit.fault(
                        "expunge orphan-audit seal failed — rowID=\(frame.rowID, privacy: .public) estate=\(handle.estateUUID.uuidString, privacy: .public) sealError=\(sealError.localizedDescription, privacy: .public)"
                    )
                }
                throw VerbError.crossKitVectorDeleteFailed(
                    rowID: frame.rowID,
                    reason: error.localizedDescription
                )
            }
        }

        // Step 2.5 — Dataset table cascade.
        //
        // When the erased drawer is a dataset handle (contentKind == .dataset),
        // drop the backing dataset table from the DatasetStore and append a
        // supplementary "datasetTableDrop" audit event. Both the handle erase
        // (sealed in step 3 as "tombstone") and the table drop land in the audit
        // log for the same drawer row so the full erase is auditable.
        //
        // Semantics:
        //   - `dropDataset` uses DROP TABLE IF EXISTS — a missing table is a
        //     no-op, not an error. The table may be absent if the dataset was
        //     created without ever populating it, or if the backing store was
        //     separately cleared.
        //   - The datasetStore accessor throws `featureGated` when the storage
        //     backend does not support datasets. In that case the cascade is
        //     skipped silently — the handle erase still completes normally.
        //   - Failures in the cascade (non-featureGated errors) are logged at
        //     fault level and allowed to propagate so callers learn of partial
        //     erase. The tombstone audit (step 3) is NOT sealed when the cascade
        //     fails, preserving the audit gap that the integrity sweep detects.
        if let datasetId = datasetIdToErase,
           let storage = storages[handle] {
            let datasetStore: (any PersistenceKit.DatasetStore)?
            do {
                datasetStore = try storage.datasetStore
            } catch {
                // featureGated or other accessor error: no DatasetStore on
                // this backend. Skip the cascade; the handle erase continues.
                datasetStore = nil
            }
            if let datasetStore {
                do {
                    try await datasetStore.dropDataset(id: datasetId)
                } catch {
                    // Table drop failed after the handle was already tombstoned.
                    // Log at fault level; propagate so callers learn of the
                    // partial state. Step 3 (tombstone audit seal) is not reached.
                    GLKLog.kit.fault(
                        "dataset table drop failed — rowID=\(frame.rowID, privacy: .public) datasetId=\(datasetId.uuidString, privacy: .public) estate=\(handle.estateUUID.uuidString, privacy: .public) error=\(error.localizedDescription, privacy: .public)"
                    )
                    throw VerbError.crossKitVectorDeleteFailed(
                        rowID: frame.rowID,
                        reason: "dataset table drop failed for datasetId \(datasetId.uuidString): \(error.localizedDescription)"
                    )
                }
                // Append a supplementary audit event recording the table drop.
                // A missing table (IF EXISTS no-op) and a present table that dropped
                // cleanly both produce this event. The verb string "datasetTableDrop"
                // distinguishes it from the "tombstone" event sealed in step 3.
                let tableDrop = AuditEvent(
                    estateUuid: unsealedEvent.estateUuid,
                    rowId: unsealedEvent.rowId,
                    // Reuse the unsealed event's HLC — a new stamp is not required
                    // here because appendAuditEvent does not enforce ordering at the
                    // call site, and the verb string distinguishes the two events.
                    hlc: unsealedEvent.hlc,
                    verb: "datasetTableDrop",
                    beforeBitmaps: nil,
                    afterBitmaps: unsealedEvent.afterBitmaps,
                    beforeLatticeAnchor: nil,
                    afterLatticeAnchor: unsealedEvent.afterLatticeAnchor,
                    actor: unsealedEvent.actor,
                    reason: "dataset table dropped on handle erase: \(datasetId.uuidString)"
                )
                do {
                    try await estate.appendAuditEvent(tableDrop)
                } catch {
                    // Audit append failure after a successful table drop.
                    // Log at error level (not fault: the destructive work is done;
                    // only the audit record is missing). Do NOT abort — proceed to
                    // step 3 so the tombstone audit still seals.
                    GLKLog.kit.error(
                        "datasetTableDrop audit append failed — rowID=\(frame.rowID, privacy: .public) datasetId=\(datasetId.uuidString, privacy: .public) error=\(error.localizedDescription, privacy: .public)"
                    )
                }
            }
        }

        // Step 3 — Seal the success audit event.
        //
        // Both the storage expunge (step 1) and the cross-kit vector delete
        // (step 2) succeeded for every gate-admitted member. Seal the
        // gate-produced "tombstone" event now so the audit log truthfully
        // records what was actually erased. This ordering satisfies §B-2a:
        // success audit only after the full two-step delete. Refused siblings
        // were never scrubbed, never vector-deleted, and never ledgered —
        // the returned outcome is the caller's only honest summary.
        try await estate.sealExpungeAudit(unsealedEvent)

        return ExpungeVerbOutcome(
            refusedSiblingIDs: storageOutcome.refusedSiblingIDs,
            skippedAboveUnlock: storageOutcome.skippedAboveUnlock,
            skippedNotExportable: storageOutcome.skippedNotExportable,
            tombstonedCount: storageOutcome.scrubbedIDs.count)
    }
}
