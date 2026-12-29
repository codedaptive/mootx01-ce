// DrainStatus.swift
//
// A read-only status snapshot for a long-running background drain (the drains: GeniusLocusKit+drainStatuses.swift).

import CorpusKit
import Foundation
import LocusKit
import SubstrateML

/// A read-only status snapshot of one long-running background drain.
public struct DrainStatus: Sendable, Equatable {
    /// Stable identifier for the drain (e.g. `"corpus_encode"`). Lets a status
    /// reader tell drains apart when more than one exists.
    public let name: String

    /// Jobs submitted to the drain but not yet claimed for processing.
    public let pending: Int

    /// Jobs claimed and currently being processed.
    public let inFlight: Int

    /// Optional drain-specific context, human-readable (e.g. the corpus drain
    /// reports `"encoded_chunks: 7218"` so forward progress is visible). Nil
    /// when a drain has no extra detail to report.
    public let detail: String?

    /// Rows the lane settled by REJECTING them (fact extraction: bit 29).
    /// Settled, so never part of `pending`; reported so a caller can see the
    /// rejected corpus. Nil for lanes that have no such outcome.
    public let rejected: Int?

    public init(name: String, pending: Int, inFlight: Int, detail: String? = nil, rejected: Int? = nil) {
        self.name = name
        self.pending = pending
        self.inFlight = inFlight
        self.detail = detail
        self.rejected = rejected
    }

    /// True while the drain has outstanding work on either frontier. False
    /// means idle: everything submitted has been processed.
    public var isDraining: Bool { pending + inFlight > 0 }

    /// Stable name of the corpus encode/ingest drain (drain 1 in the header
    /// comment). The single source of truth for the string — `drainStatuses`
    /// and `encodeSettled` both key on it.
    public static let corpusEncodeName = "corpus_encode"

    /// Canonical name of the blocked-encode lane: content records the encode
    /// drain gave up on (its retry budget spent on a failure that was not a
    /// busy store) and that still lack their index. A `.blocked` queue reply
    /// is terminal, so `corpus_encode` reads idle while these records are
    /// missing; this lane carries them as `pending` so a settle loop or a
    /// build barrier that reads every lane cannot call the estate complete.
    /// Rendered only while the count is non-zero. It is NOT part of
    /// `encodeSettled`, which keys on `corpus_encode` alone: the finisher's
    /// lease tenure is bounded by the queue, and nothing the finisher does
    /// repairs a blocked record (an explicit reindex does).
    public static let corpusEncodeBlockedName = "corpus_encode_blocked"

    /// Canonical name of the dreaming-queue drain lane. A
    /// GENUINE queue drain: `pending` is the persistent `dreaming` stream's
    /// job depth (recall-event dreaming debt), worked down out-of-band by
    /// the dreamer (in-session, resident daemon, or the detached
    /// finisher). NON-GATING for the benchmarker's encode barrier — the
    /// debt is paid outside the measured session, so a gating lane would
    /// hang every encode barrier on healthy estates.
    public static let dreamingName = "dreaming"

    /// Canonical name of the subject-backfill drain lane. The lane renders ONLY
    /// while a subject producer is registered for the estate (the Apple miniLLM
    /// rider, or test stubs); an always-present eligibility-count lane would hold
    /// the benchmarker's encode barrier open on healthy estates. The benchmarker's
    /// non-gating denylist must include this name whenever the rider is enabled.
    /// Its detail is "pipeline: <version>, refused: <count>", followed by
    /// "; blocked reason: <reason>" while a wait recorded by an `.unavailable`
    /// producer answer is held, until a sweep past the wait clears it.
    /// The Rust twin `DrainStatus::SUBJECT_BACKFILL_NAME` (rust/src/coordinator/drain_status.rs) must match this name.
    public static let subjectBackfillName = "subject_backfill"

    /// Canonical name of the span-encode row-debt lane. It is rendered only
    /// while a span encoder is registered for the estate; `pending` is the
    /// count of active, non-empty drawers whose span-indexed bit is clear.
    /// This lane remains non-gating for `encodeSettled` because the detached
    /// corpus finisher does not own the standing span duty.
    public static let spanEncodeName = "span_encode"

    /// Canonical name of the fact-vector row-debt lane. The lane name is the
    /// recall signal id `facts.vectors`: the fact-vector work is one recall
    /// signal, and the lane reporting its debt carries that id. `pending` is the count
    /// of active kg-facts whose bit 14 (`factVectorsIndexed`) is clear, the
    /// facts still owed their two span vectors (subject half, body half). The
    /// span-encode duty pays it after its drawer batch. Rendered under exactly
    /// the condition `span_encode` is, so a settle loop sees the fact debt
    /// whenever it sees the drawer debt. `in_flight` is 0 (bounded batches,
    /// no queue). Non-gating for `encodeSettled`, like every row-debt lane.
    public static let factVectorsName = "facts.vectors"

    /// Canonical name of the fact-extraction row-debt lane. `pending` is the
    /// runnable, retrying and blocked work owed to the active recipe (bit 28
    /// clear); a rejected source is settled (bits 28 and 29) and is reported
    /// in `rejected`, never in `pending`. Always rendered, extractor
    /// or not: a caller settling an estate (the benchmark bulk build, a
    /// `mootx01 dream` loop) reads this lane to learn whether extraction is
    /// finished, and an absent lane would read as "nothing owed". `in_flight`
    /// is 0 — extraction is a bounded batch inside a dreaming cycle, never a
    /// queued job. Non-gating for `encodeSettled`, like every row-debt lane.
    public static let factExtractionName = "fact_extraction"

    /// The derived-signal lanes. Each reports the duty's row
    /// debt as the duty queue counts it (`dutyDebt`), rendered whenever a
    /// Corpus is registered (the signals live in CorpusKit's tables), so a
    /// settle loop and an operator see every signal the estate pays: the LSA
    /// basis with RI (`retrain_basis`: 1 while a retrain is owed), the PPMI
    /// wing lexicon (`wing_lexicon`: wings owed), the NMF room topics
    /// (`room_topics`: rooms owed) and the lattice score (`lattice_score`:
    /// drawers owed plus provider upgrades). None gates the encode barrier
    /// (`encodeSettled` reads only `corpus_encode`).
    public static let retrainBasisName = "retrain_basis"
    public static let wingLexiconName = "wing_lexicon"
    public static let roomTopicsName = "room_topics"
    public static let latticeScoreName = "lattice_score"

    /// Finisher gate: true when the ENCODE drain is idle (or absent), so a
    /// detached `mootx01 drain` finisher may exit and release the encode
    /// DrainLease, and a stdio serve need not spawn one.
    ///
    /// Deliberately ignores every drain except "corpus_encode" — the finisher's
    /// CONTRACT is the encode queue and its DrainLease, nothing else.
    /// The gate stays encode-only so the finisher's lease tenure is bounded
    /// by its own queue, not by any other lane's accounting (the subject and
    /// span-encode lanes are row-eligibility counts that can be non-zero
    /// without anything enqueued).
    public static func encodeSettled(_ statuses: [DrainStatus]) -> Bool {
        !statuses.contains { $0.name == corpusEncodeName && $0.isDraining }
    }
}
