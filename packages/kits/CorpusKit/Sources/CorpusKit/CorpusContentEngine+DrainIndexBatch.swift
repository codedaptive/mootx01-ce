// CorpusContentEngine+DrainIndexBatch.swift
// `drainIndexBatch`: one function of 394 lines; stays whole under the small-files conversion's no-logic-change rule.
// Its result type is in CorpusContentEngine+DrainIndexBatchResult.swift.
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
    // MARK: - Parallel queue drain kernel

    /// The indexing kernel for `drainClaimedBatch`. Takes the claimed job array
    /// and returns the assembled batch result; `drainClaimedBatch` handles
    /// `commitQueueBatch` and `queue.reply` after this returns.
    ///
    /// Four-phase pipeline:
    ///   Phase 0 — once-per-batch: countsReload guard, batchTrainIfNeeded,
    ///             registerDesiredClaims (its set gates the float rows).
    ///   Phase 1 — serial per-job: decode, validate, record fetch, idempotence
    ///             check; remove jobs handled here entirely.
    ///   Phase 2 — bounded parallel embed (≤ activeProcessorCount tasks):
    ///             embedQueueRecords over pending upserts.
    ///   Phase 3 — serial storage writes: BM25, one vectorStore.addPayloads,
    ///             one coverageStore.markCovered for the whole batch.
    /// A token-window passage policy replaces Phases 2 and 3 with a serial
    /// `prepareIndex` per record (see the branch after Phase 1).
    ///
    /// The batch keeps the job contract: same indexed outputs, idempotence,
    /// AT-LEAST-ONCE delivery and cursor-checkpoint semantics. Only the
    /// execution schedule differs.
    func drainIndexBatch(_ jobs: [Job]) async throws -> DrainIndexBatchResult {
        // Phase 0: once-per-batch housekeeping — hoisted out of the per-job loop.
        // countsReloadRequired is set on a failed commitQueueBatch; heal before
        // any new fold.
        if countsReloadRequired {
            try await reloadCountsFromStorage()
            countsReloadRequired = false
        }
        // batchTrainIfNeeded: three-state auto-train. Cases:
        //   (1) first ingest — no persisted basis; trained here;
        //   (2) growth retrain — young basis: not here, settleYoungBasisIfGrown;
        //   (3) fold-in — stable basis, no retrain.
        // Called once per batch (not per job); decisions are serialized here
        // before the Phase 2 parallel embed fan-out.
        //
        // The batch instant is DERIVED FROM THE JOBS, never from Date():
        // the MAX of the batch's submission HLC physical times, the same
        // submission-derived instant the per-job workNow uses below. A job's
        // submission physical time is, for a non-negative write instant,
        // equal to the write instant while no earlier submission on the
        // estate's queue clock carried a later instant; otherwise it is the later
        // instant (a fresh clock starts at physical 0, so a negative write
        // instant yields physical 0; one opener's enqueues at 1000 then 999 both
        // stamp physical 1000; interleaved openers can do the same). The queue
        // clock sends the caller instant as given, with no explicit clamp
        // (SPEC I-26).
        // This instant dates the writes ABOUT the batch: training, claims, the
        // batch coverage write and the counts commit. Checkpoints take each job's
        // workNow; the batch's vectors are filed at their records' `filedAt` (S-202).
        // A wall-clock read here would stamp training and those rows with
        // load-dependent times, breaking the pass-`now`-in determinism rule.
        let batchNow = Date(timeIntervalSince1970:
            Double(jobs.map(\.submittedAt.physicalTime).max() ?? 0) / 1000.0)
        try await batchTrainIfNeeded(now: batchNow)
        // Registration once per batch refreshes claimed_at at the batch instant
        // and avoids N×slots registration writes in the per-job loop. Its desired
        // set decides which slots get a float row on both write paths below.
        let desiredClaims = try await registerDesiredClaims(now: batchNow)

        // Phase 1: serial per-job decode, record resolution, and idempotence gate.
        // Source reads and the indexed-state store must be serialized on the actor.
        var result = DrainIndexBatchResult(
            completions: [], checkpoints: [], countsUpdates: [],
            encodedIDs: [], batchNow: batchNow)
        result.completions.reserveCapacity(jobs.count)
        var preparedUpserts: Set<String> = []

        // Pre-scan Phase 1 upsert jobs to batch-fetch all source records in one
        // WHERE…IN call instead of N serial record(for:) calls.
        // Over-fetching is harmless — stale/deduped jobs just leave entries unused.
        var upsertContentIDs: [CorpusContentID] = []
        var seenUpsertIDs = Set<CorpusContentID>()
        for job in jobs {
            if let payload = try? JSONDecoder().decode(ContentIndexJob.self, from: job.payload),
               payload.kind == .upsert,
               seenUpsertIDs.insert(payload.contentID).inserted
            {
                upsertContentIDs.append(payload.contentID)
            }
        }
        let sourceRecords = try await source.records(for: upsertContentIDs)
        // The durable idempotence gate below reads every upsert's checkpoint:
        // read the whole claimed batch's checkpoints in one batched indexed
        // statement here instead of one query per record inside the loop. A
        // remove job drops its content from the map (its `clearDerivedState`
        // rewrites that checkpoint), so a later job for it reads live.
        var knownStates = try await indexState.states(for: upsertContentIDs)
        var preReadIDs = Set(upsertContentIDs)

        // Upsert records validated in Phase 1, queued for Phase 2 parallel embed.
        struct PendingEmbedWork: Sendable {
            let record: CorpusContentRecord
            let workNow: Date
            let cursor: String?
            let jobID: JobID
            let upsertKey: String
        }
        var pendingWork: [PendingEmbedWork] = []
        // Content IDs with a job deferred for a busy store. A later job for the
        // same content in this batch waits behind it: running a newer job ahead
        // of a deferred older one would let the older one (a remove, say) clear
        // what the newer one just indexed.
        var busyContent = Set<CorpusContentID>()

        for job in jobs {
            let completedBefore = result.completions.count
            defer {
                // Removes, stale jobs and idempotent skips complete here rather
                // than in the parallel encoder. Busy deferrals are not progress.
                let completed = result.completions.count - completedBefore
                if completed > 0 { noteIngestDrainProgress(UInt64(completed)) }
            }
            guard let payload = try? JSONDecoder().decode(
                ContentIndexJob.self, from: job.payload)
            else {
                contentEngineLog.error("content job decode failed; replying blocked")
                result.completions.append((job.id, .blocked))
                continue
            }
            if busyContent.contains(payload.contentID) {
                result.deferredBusy.append(job.id)
                continue
            }
            // The work instant: the job's submission HLC physical time. It is
            // submission-derived: for a non-negative write instant it equals
            // the write instant while no earlier submission on the estate's
            // queue clock carried a later instant; otherwise it is the later
            // instant (a fresh clock starts at physical 0, so a negative write
            // instant yields physical 0; one opener's enqueues at 1000 then 999 both
            // stamp physical 1000; interleaved openers can do the same). The queue
            // clock sends the caller instant as given, with no explicit clamp
            // (SPEC I-26).
            // Deterministic, no Date() in the per-job path.
            let workNow = Date(timeIntervalSince1970:
                Double(job.submittedAt.physicalTime) / 1000.0)

            switch payload.kind {
            case .remove:
                // Remove: cancel any pending upsert for the same content (queue
                // order preserved — a later remove supersedes an earlier upsert),
                // then clear derived state serially on the actor.
                for work in pendingWork where work.record.id == payload.contentID {
                    result.completions.append((work.jobID, .done))
                }
                pendingWork.removeAll { $0.record.id == payload.contentID }
                knownStates[payload.contentID] = nil
                preReadIDs.remove(payload.contentID)
                result.checkpoints.removeAll { $0.contentID == payload.contentID }
                result.countsUpdates.removeAll { $0.contentID == payload.contentID }
                let upsertPrefix = "\(payload.contentID)\u{1F}"
                preparedUpserts = preparedUpserts.filter { !$0.hasPrefix(upsertPrefix) }
                // Retried in place up to `contentIngestMaxAttempts` for any
                // failure except a busy store: that is not a job failure, so
                // the job is deferred (returned to pending, attempt budget
                // untouched) and the worker backs off before the next pass. A
                // permanent refusal is not retried either: it ends the loop and
                // the job is replied blocked below with the refusal kept.
                var removed = false
                var storeBusy = false
                var refusal: CorpusKitError?
                for _ in 0..<Self.contentIngestMaxAttempts {
                    do {
                        try _ingestFailureHook?(payload.contentID)
                        try await clearDerivedState(id: payload.contentID, now: workNow)
                        if let cursor = payload.cursor {
                            result.checkpoints.append(CorpusIndexState(
                                contentID: Self.feedCursorRowID, revision: 0, digest: "",
                                indexVersion: Self.indexVersion, appliedCursor: cursor,
                                updatedAt: workNow,
                                operationalBitmap: feedCursorBitmap))
                        }
                        removed = true
                        break
                    } catch {
                        if Self.isStoreBusy(error) {
                            storeBusy = true
                            break
                        }
                        if let permanent = error as? CorpusKitError, permanent.isPermanentRefusal {
                            refusal = permanent
                            break
                        }
                        contentEngineLog.error("content remove failed for \(payload.contentID, privacy: .public): \(error, privacy: .public)")
                    }
                }
                if storeBusy {
                    busyContent.insert(payload.contentID)
                    result.deferredBusy.append(job.id)
                } else if removed {
                    result.completions.append((job.id, .done))
                } else {
                    // Retry budget spent on a non-busy failure, or a permanent
                    // refusal that skipped the budget: terminal. The queue
                    // forgets the job, so remember the content as owed.
                    noteBlockedContent(payload.contentID, kind: .remove, refusal: refusal)
                    result.completions.append((job.id, .blocked))
                }

            case .upsert:
                guard let digest = payload.digest else {
                    result.completions.append((job.id, .blocked))
                    continue
                }
                // Test seam: a non-nil hook simulates a failure of the index
                // work for this job. Same policy as the remove path: a busy
                // store defers the job; any other failure is retried in place
                // up to `contentIngestMaxAttempts`, then replied blocked. A
                // permanent refusal skips the budget and is replied blocked at once.
                var hookPassed = false
                var storeBusy = false
                var refusal: CorpusKitError?
                for _ in 0..<Self.contentIngestMaxAttempts {
                    do {
                        try _ingestFailureHook?(payload.contentID)
                        hookPassed = true
                        break
                    } catch {
                        if Self.isStoreBusy(error) {
                            storeBusy = true
                            break
                        }
                        if let permanent = error as? CorpusKitError, permanent.isPermanentRefusal {
                            refusal = permanent
                            break
                        }
                        contentEngineLog.error("content index hook failure for \(payload.contentID, privacy: .public): \(error, privacy: .public)")
                    }
                }
                if storeBusy {
                    busyContent.insert(payload.contentID)
                    result.deferredBusy.append(job.id)
                    continue
                }
                guard hookPassed else {
                    noteBlockedContent(payload.contentID, kind: .upsert, refusal: refusal)
                    result.completions.append((job.id, .blocked))
                    continue
                }

                // Within-batch deduplication: a (id, revision, digest) already
                // prepared in this drain pass is a no-op.
                let upsertKey =
                    "\(payload.contentID)\u{1F}\(payload.revision)\u{1F}\(digest)"
                if preparedUpserts.contains(upsertKey) {
                    result.encodedIDs.append(payload.contentID)
                    if let cursor = payload.cursor {
                        result.checkpoints.append(CorpusIndexState(
                            contentID: Self.feedCursorRowID, revision: 0, digest: "",
                            indexVersion: Self.indexVersion, appliedCursor: cursor,
                            updatedAt: workNow,
                            operationalBitmap: feedCursorBitmap))
                    }
                    result.completions.append((job.id, .done))
                    continue
                }

                // Resolve the current content record from the pre-fetched batch.
                // A nil hit means the ID is no longer live in the source — stale job.
                guard let record = sourceRecords[payload.contentID] else {
                    contentEngineLog.info("content job for \(payload.contentID, privacy: .public) rev \(payload.revision, privacy: .public) stale — ID gone")
                    result.completions.append((job.id, .done))
                    continue
                }
                guard record.revision == payload.revision, record.digest == digest else {
                    contentEngineLog.info("content job for \(payload.contentID, privacy: .public) rev \(payload.revision, privacy: .public) stale — superseded")
                    result.completions.append((job.id, .done))
                    continue
                }

                // Durable idempotence: skip records whose checkpoint already covers
                // this exact (revision, digest, indexVersion) AND are not removed
                // (a removed row must be re-indexed even when revision/digest match —
                // the remove path soft-deletes with revision=0 so this guard fires
                // naturally, but the explicit !existing.isRemoved is belt-and-suspenders).
                let existingState: CorpusIndexState?
                if preReadIDs.contains(record.id) {
                    existingState = knownStates[record.id]
                } else {
                    existingState = try await indexState.state(for: record.id)
                }
                if let existing = existingState,
                   !existing.isRemoved,
                   existing.revision == record.revision,
                   existing.digest == record.digest,
                   existing.indexVersion == Self.indexVersion
                {
                    preparedUpserts.insert(upsertKey)
                    result.encodedIDs.append(payload.contentID)
                    if let cursor = payload.cursor {
                        result.checkpoints.append(CorpusIndexState(
                            contentID: Self.feedCursorRowID, revision: 0, digest: "",
                            indexVersion: Self.indexVersion, appliedCursor: cursor,
                            updatedAt: workNow,
                            operationalBitmap: feedCursorBitmap))
                    }
                    result.completions.append((job.id, .done))
                    continue
                }

                // Record passed all gates — enqueue for bounded parallel embedding.
                pendingWork.append(PendingEmbedWork(
                    record: record, workNow: workNow, cursor: payload.cursor,
                    jobID: job.id, upsertKey: upsertKey))
            }
        }

        // Phase 2: bounded parallel embed — pure compute, no storage writes.
        // embedQueueRecords builds an immutable provider snapshot, then spawns
        // up to activeProcessorCount tasks; results arrive in input order.
        guard !pendingWork.isEmpty else { return result }

        // A token-window policy (trait StandalonePassages) indexes passage
        // units, not whole content. `replaceUnits` replaces and deletes durable
        // passage rows and derived keys per record, which cannot interleave with
        // the batched whole-content writes below, so each record takes the
        // direct path's `prepareIndex` serially: the same unit computation,
        // postings, per-unit vectors (filed at the record's `filedAt`) and
        // coverage the direct path writes, with coverage at `batchNow` and the
        // checkpoint at the job's `workNow` (Rust's drain does the same per record
        // in `prepare_index_record`). `prepareIndex` also reports the indexed metric.
        if configuration.indexUnit != .wholeContent {
            for work in pendingWork {
                let checkpoint = try await prepareIndex(
                    record: work.record, appliedCursor: work.cursor, force: false,
                    now: work.workNow, slotScope: .all, passHeld: false, drainBatchNow: batchNow,
                    desiredClaims: desiredClaims)
                noteIngestDrainProgress()
                if let checkpoint {
                    result.checkpoints.append(checkpoint)
                    result.countsUpdates.append((
                        contentID: work.record.id, revision: work.record.revision,
                        digest: work.record.digest, text: work.record.text))
                }
                if let cursor = work.cursor {
                    result.checkpoints.append(CorpusIndexState(
                        contentID: Self.feedCursorRowID, revision: 0, digest: "",
                        indexVersion: Self.indexVersion, appliedCursor: cursor,
                        updatedAt: work.workNow,
                        operationalBitmap: feedCursorBitmap))
                }
                preparedUpserts.insert(work.upsertKey)
                result.encodedIDs.append(work.record.id)
                result.completions.append((work.jobID, .done))
            }
            return result
        }

        let cap = max(1, ProcessInfo.processInfo.activeProcessorCount)
        let embedded = try await embedQueueRecords(
            pendingWork.map(\.record), desiredClaims: desiredClaims, slotScope: .all, cap: cap,
            onRecordEncoded: { self.noteIngestDrainProgress() })

        // Phase 3: serial storage writes for the embedded batch.
        // BM25: one index call per record, ALL inside ONE storage
        // transaction. index() deletes a record's rows, then inserts one row
        // per distinct term and one length row. Rows committed one at a time
        // make SQLite's WAL autocheckpoint fsync the volume every ~1000 frames
        // (sampled at 98% of drain wall time on an external drive, freezing
        // large-estate encode backfills). One commit per batch = one
        // checkpoint's worth of WAL growth, and the batch lands atomically.
        let batchIndex = self.invertedIndex
        let batchPairs = zip(pendingWork, embedded).map {
            (id: $1.record.id, tokens: $1.tokens)
        }
        await batchIndex.beginWrites()
        do {
            let committed = try await storage.transaction(isolation: .serializable) { txn in
                var changes = [KeywordPostingsChange]()
                for pair in batchPairs {
                    changes.append(try await batchIndex.index(
                        itemID: pair.id, tokens: pair.tokens,
                        into: txn.rowStore))
                }
                return changes
            }
            await batchIndex.commitWrites(committed)
        } catch {
            await batchIndex.abandonWrites()
            throw error
        }
        // Vector rows — ONE addPayloads call for the entire batch.
        let allVectorRows = embedded.flatMap(\.vectorRows)
        if !allVectorRows.isEmpty {
            try await vectorStore.addPayloads(allVectorRows)
        }
        // Coverage — ONE markCovered call for the entire batch.
        let batchCovered = embedded.flatMap(\.covered)
        try await coverageStore.markCovered(batchCovered, now: batchNow)

        // Assemble checkpoints and countsUpdates for the embedded records.
        for (work, item) in zip(pendingWork, embedded) {
            let bitmap = checkpointBitmap(record: item.record, covered: batchCovered)
            result.checkpoints.append(CorpusIndexState(
                contentID: item.record.id, revision: item.record.revision,
                digest: item.record.digest, indexVersion: Self.indexVersion,
                appliedCursor: work.cursor, updatedAt: work.workNow,
                operationalBitmap: bitmap))
            if let cursor = work.cursor {
                result.checkpoints.append(CorpusIndexState(
                    contentID: Self.feedCursorRowID, revision: 0, digest: "",
                    indexVersion: Self.indexVersion, appliedCursor: cursor,
                    updatedAt: work.workNow,
                    operationalBitmap: feedCursorBitmap))
            }
            result.countsUpdates.append((
                contentID: item.record.id, revision: item.record.revision,
                digest: item.record.digest, text: item.record.text))
            preparedUpserts.insert(work.upsertKey)
            result.encodedIDs.append(item.record.id)
            result.completions.append((work.jobID, .done))
            Intellectus.report(.metric(
                name: "corpus.content.indexed", value: 1.0,
                tags: ["kit": "CorpusKit"], ts: Date().timeIntervalSince1970))
        }
        return result
    }
}
