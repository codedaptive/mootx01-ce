//! `DrainStatus`: A read-only status snapshot of one long-running background drain.

/// A read-only status snapshot of one long-running background drain.
///
/// The substrate reports `"corpus_encode"` (the `corpus_ingest_queue`
/// worker, which encodes captured/imported text into the BM25 + vector lanes
/// asynchronously and runs the encode rider before each job replies),
/// `"corpus_encode_blocked"` (records that worker gave up on and that still
/// lack their index; rendered only while non-zero),
/// `"dreaming"` (the persistent dreaming queue's depth), the rider-gated
/// row-eligibility lanes `"subject_backfill"`, `"span_encode"` and
/// `"facts.vectors"` (active kg-facts owed their two span vectors), and the
/// always-present row-debt lane `"fact_extraction"` (drawers whose bit 28 is
/// clear for the active recipe). There is no distillation drain: the
/// distilled rendering is computed inline at read time, so no row ever owes
/// one.
/// `EstateCoordinator::drain_statuses_at` returns a `Vec<DrainStatus>` so that
/// when additional drains are added later, each appends its own entry and the
/// report surfaces all of them with no wire reshape. The list is built from
/// the drains that actually exist — no speculative drain machinery.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrainStatus {
    /// Stable identifier for the drain (e.g. `"corpus_encode"`). Lets a status
    /// reader tell drains apart when more than one exists.
    pub name: String,
    /// Jobs submitted to the drain but not yet claimed for processing.
    pub pending: usize,
    /// Jobs claimed and currently being processed.
    pub in_flight: usize,
    /// Optional drain-specific context, human-readable (e.g. the corpus drain
    /// reports `"encoded_chunks: 7218"` so forward progress is visible). `None`
    /// when a drain has no extra detail to report.
    pub detail: Option<String>,
    /// Rows the lane settled by REJECTING them (fact extraction: bit 29).
    /// Settled, so never part of `pending`; reported so a caller can see the
    /// rejected corpus. `None` for lanes that have no such outcome.
    pub rejected: Option<usize>,
}

impl DrainStatus {
    /// Stable name of the corpus encode/ingest drain. The single source of
    /// truth for the string — `drain_statuses_at` and `encode_settled` both key
    /// on it.
    pub const CORPUS_ENCODE_NAME: &'static str = "corpus_encode";

    /// Canonical name of the blocked-encode lane: content records the encode
    /// drain gave up on (its retry budget spent on a failure that was not a
    /// busy store) and that still lack their index. A `Blocked` queue reply is
    /// terminal, so `corpus_encode` reads idle while these records are
    /// missing; this lane carries them as `pending` so a settle loop or a
    /// build barrier that reads every lane cannot call the estate complete.
    /// Rendered only while the count is non-zero. It is NOT part of
    /// `encode_settled`, which keys on `corpus_encode` alone: the finisher's
    /// lease tenure is bounded by the queue, and nothing the finisher does
    /// repairs a blocked record (an explicit reindex does).
    pub const CORPUS_ENCODE_BLOCKED_NAME: &'static str = "corpus_encode_blocked";

    /// Canonical name of the subject-backfill drain lane. The
    /// lane renders ONLY while a subject producer is registered for the
    /// estate — an always-present eligibility-count lane would hold the
    /// benchmarker's encode barrier open on healthy estates. A rider that ships
    /// enabled must add this name to the benchmarker's non-gating denylist. No
    /// producer ships in Rust; tests inject stubs.
    pub const SUBJECT_BACKFILL_NAME: &'static str = "subject_backfill";

    /// Canonical name of the dreaming-queue drain lane. A
    /// GENUINE queue drain paid down out-of-band; NON-GATING for the
    /// benchmarker's encode barrier (its non-gating denylist).
    pub const DREAMING_NAME: &'static str = "dreaming";

    /// Canonical name of the span-encode row-debt lane. It is present only
    /// while a span encoder is registered for the estate and remains
    /// non-gating for the corpus-only detached finisher.
    pub const SPAN_ENCODE_NAME: &'static str = "span_encode";

    /// Canonical name of the fact-vector row-debt lane. The lane name is the
    /// recall signal id `facts.vectors`: the fact-vector work is one recall
    /// signal, and the lane reporting its debt carries that id. `pending` is
    /// the count of active kg-facts whose bit 14 (`FACT_VECTORS_INDEXED_FLAG`)
    /// is clear, the facts still owed their two span vectors (subject half,
    /// body half). The span-encode duty pays it after its drawer batch.
    /// Rendered under exactly the condition `span_encode` is, so a settle
    /// loop sees the fact debt whenever it sees the drawer debt. `in_flight`
    /// is 0 (bounded batches, no queue). Non-gating for `encode_settled`,
    /// like every row-debt lane.
    pub const FACT_VECTORS_NAME: &'static str = "facts.vectors";

    /// Canonical name of the fact-extraction row-debt lane. `pending` is
    /// `Estate::count_fact_extraction_debt()` — drawers whose bit 28 (facts
    /// extracted for the active recipe) is clear. Always rendered, extractor
    /// or not: a caller settling an estate reads this lane to learn whether
    /// extraction is finished, and an absent lane would read as "nothing
    /// owed". `in_flight` is 0 — extraction is a bounded batch inside a
    /// dreaming cycle, never a queued job. Non-gating for `encode_settled`,
    /// like every row-debt lane.
    pub const FACT_EXTRACTION_NAME: &'static str = "fact_extraction";

    /// The derived-signal lanes: the duty's row debt as the duty
    /// queue counts it, rendered whenever a Corpus is registered (the signals
    /// live in CorpusKit's tables): the LSA basis with RI (`retrain_basis`,
    /// 1 while a retrain is owed), the PPMI wing lexicon (`wing_lexicon`,
    /// wings owed), the NMF room topics (`room_topics`, rooms owed) and the
    /// lattice score (`lattice_score`, drawers owed plus provider upgrades).
    /// None gates the encode barrier.
    pub const RETRAIN_BASIS_NAME: &'static str = "retrain_basis";
    pub const WING_LEXICON_NAME: &'static str = "wing_lexicon";
    pub const ROOM_TOPICS_NAME: &'static str = "room_topics";
    pub const LATTICE_SCORE_NAME: &'static str = "lattice_score";

    /// True while the drain has outstanding work on either frontier. False
    /// means idle: everything submitted has been processed.
    pub fn is_draining(&self) -> bool {
        self.pending + self.in_flight > 0
    }

    /// Finisher gate: true when the ENCODE drain is idle (or absent), so a
    /// detached `mootx01 drain` finisher may exit and release the encode
    /// DrainLease.
    ///
    /// Deliberately ignores every drain except "corpus_encode": the finisher's
    /// contract is the encode queue and its DrainLease, nothing else.
    /// The gate stays encode-only so the finisher's lease tenure is bounded
    /// by its own queue, not by any other lane's accounting (the subject and
    /// span-encode lanes are row-eligibility counts that can be non-zero
    /// without anything enqueued).
    pub fn encode_settled(statuses: &[DrainStatus]) -> bool {
        !statuses
            .iter()
            .any(|s| s.name == Self::CORPUS_ENCODE_NAME && s.is_draining())
    }
}
