// GeniusLocusKit+drainStatuses.swift
//
// Over 150 lines: drainStatuses(_:now:) is one function; splitting its body would be a logic change.
//
// The GeniusLocusKit accessor that assembles the status (`DrainStatus`, a
// read-only snapshot of one long-running background drain) of every drain the
// estate currently runs.
//
// The substrate reports these drains:
//
//   1. "corpus_encode" — CorpusKit's encode drain (BM25 + vector lanes).
//      The encode rider (room rollup, A2 marker, structural fingerprint
//      lane entry) runs BEFORE each job is replied, so this stream's
//      frontiers cover the rider's work too.
//      "corpus_encode_blocked" accompanies it while records the drain gave
//      up on (a terminal `.blocked` reply) still lack their index.
//   2. "dreaming" — the persistent dreaming queue's job depth.
//   3. "subject_backfill" — the subject producer's NULL-only debt, rendered
//      only while a producer is registered.
//   4. "span_encode" — drawers whose bit 27 is clear, rendered only while
//      an encoder is active for the estate.
//   5. "facts.vectors" — active kg-facts whose bit 14 is clear (owed their
//      two span vectors), rendered under the same condition as span_encode.
//   6. "fact_extraction" — drawers whose bit 28 (facts extracted for the
//      active recipe) is clear. Always rendered: a caller settling an
//      estate needs to know extraction is finished even when no extractor
//      is registered, so the detail names the missing extractor instead.
//
// There is no distillation drain: the distilled rendering is computed
// inline at read time (Encoder Rerank contract sheet §9), so no row ever
// owes one.
//
// `drainStatuses(_:now:)` returns a LIST so future drains append entries with
// no wire reshape.

import CorpusKit
import Foundation
import LocusKit
import SubstrateML

extension GeniusLocusKit {
    /// Status of every long-running drain the estate addressed by `handle`
    /// currently runs, for AI/operator monitoring (the `moot_drain_status`
    /// tool and the `mootx01 query drain_status` CLI surface).
    ///
    /// The lanes, in report order: `corpus_encode` (queue depth plus the live
    /// encoded-chunk count as detail; present only when a Corpus is
    /// registered), `dreaming` (present only when the queue is mounted),
    /// `subject_backfill`, `span_encode` and `facts.vectors` (row debt; present
    /// only while their rider is registered), and `fact_extraction` (row debt owed to
    /// the active recipe; always present so a caller can settle an estate on
    /// it). A bare LocusKit estate with no Corpus registered runs no encode
    /// drain, so its list carries only the always-present lanes.
    ///
    /// Read-only: assembles the report by OBSERVING each drain's frontiers; it
    /// never claims, drains, or mutates, so it is safe to poll while drains run.
    ///
    /// - Parameter now: the caller's instant (GENIUSLOCUSKIT_SPEC I-8); the
    ///   fact-extraction work status and the census lanes' ages are taken at it.
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if `handle` is stale.
    public func drainStatuses(_ handle: EstateHandle, now: Date) async throws -> [DrainStatus] {
        // Validate the handle up front so a stale handle surfaces estateNotOpen
        // rather than silently returning an empty list — an empty list means
        // "this estate runs no drains", which must not be confused with "this
        // handle is dead".
        _ = try estate(for: handle)

        var statuses: [DrainStatus] = []

        // Drain 1 of N: the corpus encode/ingest drain, then its blocked lane.
        // Present only when a Corpus is registered for this estate (a
        // provisioned/wired GLK estate).
        //
        // `pending` is the queue's pending depth PLUS the drawers owed an index
        // that no job covers (`encodeUnqueuedOwed`): a drawer with neither index
        // state nor a queue job is owed work the queue depth cannot show, and
        // reading idle there would let a settle loop pass with it unindexed.
        // While jobs are queued or claimed the count is skipped (see
        // `encodeUnqueuedOwedForStatus`).
        if let corpus = corpusKits[handle] {
            // Read once per poll: both lanes use it, and each read walks the
            // blocked map and prunes the records that have since been indexed.
            let blocked = try await corpus.ingestBlockedOwed()
            let depth = try await corpus.ingestQueueDepth()
            let encodedChunks = try await corpus.count()
            let unqueued = try await encodeUnqueuedOwedForStatus(
                handle, pending: depth.pending, inFlight: depth.inFlight,
                indexed: encodedChunks, blocked: blocked)
            statuses.append(DrainStatus(
                name: DrainStatus.corpusEncodeName,
                pending: depth.pending + unqueued,
                inFlight: depth.inFlight,
                detail: unqueued > 0
                    ? "encoded_chunks: \(encodedChunks), unqueued: \(unqueued)"
                    : "encoded_chunks: \(encodedChunks)"
            ))

            // Drain 1b: the blocked-encode lane. Records the encode drain gave
            // up on are off both queue frontiers, so `corpus_encode` above
            // cannot show them; the engine's own count (read against the
            // durable index state, so a repaired record drops out) does.
            // Rendered only while non-zero.
            if blocked > 0 {
                statuses.append(DrainStatus(
                    name: DrainStatus.corpusEncodeBlockedName,
                    pending: blocked,
                    inFlight: 0,
                    detail: "records the encode drain gave up on; run a reindex to index them"
                ))
            }
        }

        // No distillation lane: the distilled rendering is computed inline at
        // read time (Encoder Rerank contract sheet §9), so no row owes one.
        let estate = try estate(for: handle)

        // Drain 2 of N: the dreaming queue. Rendered only when
        // the handle's queue is mounted — absent ≠ 0, as in the corpus lane.
        // On a frozen handle the queue is transient for the handle, so a pending
        // count or drain status of 0 says nothing about the durable backlog.
        // `in_flight` is 0: the queue's claim window is inside the dreamer's
        // own drain call, not observable from a non-claiming peek.
        if let dreamingPending = await dreamingQueuePendingCount(for: handle) {
            statuses.append(DrainStatus(
                name: DrainStatus.dreamingName,
                pending: dreamingPending,
                inFlight: 0,
                detail: "stream: dreaming"
            ))
        }

        // Drain 3 of N: subject backfill. Rendered ONLY while a
        // subject producer is registered (rider-gated — see
        // `subjectBackfillName`). `pending` is the NULL-only presence
        // debt (`countSubjectDebt`), a row-level eligibility count like
        // the distillation lane's; `in_flight` is 0 — sweeps are
        // synchronous bounded batches, never a queue.
        if let producer = subjectProducers[handle] {
            let debt = try await estate.countSubjectDebt(
                includingPipelines: producer.regeneratesPipelines,
                refusedBy: producer.pipelineVersion)
            let refused = try await estate.countSubjectRefused(pipelineVersion: producer.pipelineVersion)
            statuses.append(DrainStatus(
                name: DrainStatus.subjectBackfillName,
                pending: debt,
                inFlight: 0,
                detail: "pipeline: \(producer.pipelineVersion), refused: \(refused)"
                    + (subjectBackfillWaits[handle]?.laneDetailSuffix ?? "")
            ))
        }

        let encoder = spanEncoders[handle]
        let encoderProvisioned =
            (try? await provisionedEmbeddingProvider(for: handle)) == Self.encoderProviderID
        if encoder != nil || encoderProvisioned {
            let encoderDetail: String
            if let cause = spanEncoderLaneDeadCause(for: handle) {
                encoderDetail = "encoder off: \(cause)"
            } else if let encoder {
                let unit: String
                if encoderComputeUnits.sharesOneEncoder {
                    unit = await encoder.computePlacement().map { " on \($0)" } ?? ""
                } else if case .loaded(let bulk)? = bulkSpanEncoders[handle] {
                    unit = await bulk.computePlacement().map { " on \($0)" } ?? ""
                } else {
                    unit = " on \(encoderComputeUnits.bulk.rawValue) (bulk lane, not loaded)"
                }
                encoderDetail = "model: \(encoder.spec.modelID)\(unit)"
                    + (spanEncodeFailing[handle]?.laneDetailSuffix ?? "")
            } else {
                do {
                    encoderDetail = try await activeEncoderModelRecord(for: handle) == nil
                        ? "encoder off: no active encoder recorded"
                        : "encoder not loaded"
                } catch {
                    encoderDetail = "encoder off: active encoder record unreadable"
                }
            }
            let debt = try await heldSpanLaneDebt(
                in: handle, estate: estate, laneOff: await spanEncodeLaneOffReason(for: handle) != nil)
            statuses.append(DrainStatus(
                name: DrainStatus.spanEncodeName,
                pending: debt.drawers,
                inFlight: 0,
                detail: encoderDetail
            ))
            statuses.append(DrainStatus(
                name: DrainStatus.factVectorsName,
                pending: debt.facts,
                inFlight: 0,
                detail: encoderDetail
            ))
        }

        // With the master preference off, or the fact-extraction gate
        // refusing, nothing is owed: the lane reads idle and says why, so a
        // settle loop on an estate where extraction is off finishes.
        let masterOff = (try? await provisionedPreference(.factExtraction, for: handle)) == .off
        let permitted = try await factExtractionPermitted(for: handle)
        if masterOff || !permitted {
            statuses.append(DrainStatus(
                name: DrainStatus.factExtractionName, pending: 0, inFlight: 0,
                detail: "fact_extraction off"))
        } else {
            let facts = try await factExtractionWorkStatus(handle, now: now)
            statuses.append(DrainStatus(
                name: DrainStatus.factExtractionName,
                pending: facts.runnable + facts.retrying + facts.blocked,
                inFlight: facts.inFlight,
                detail: facts.detail,
                rejected: facts.rejected
            ))
        }

        if corpusKits[handle] != nil {
            let basisOwed = try await basisRetrainOwed(for: handle)
            let providerOwed = try await providerTrainOwed(for: handle)
            statuses.append(DrainStatus(
                name: DrainStatus.retrainBasisName, pending: basisOwed || providerOwed ? 1 : 0, inFlight: 0,
                detail: "signal: lsa basis with ri"))
            for (name, kind, signal) in [
                (DrainStatus.wingLexiconName, DutyKind.wingLexicon, "signal: ppmi wing lexicon"),
                (DrainStatus.roomTopicsName, DutyKind.roomTopics, "signal: nmf room topics"),
                (DrainStatus.latticeScoreName, DutyKind.latticeScore, "signal: lattice score"),
            ] {
                let lane = dutyCensusLane(kind, in: handle, detail: signal, now: now)
                statuses.append(DrainStatus(name: name, pending: lane.pending, inFlight: 0, detail: lane.detail))
            }
        }

        return statuses
    }
}
