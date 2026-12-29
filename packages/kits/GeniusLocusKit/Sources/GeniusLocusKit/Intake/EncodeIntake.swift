// EncodeIntake.swift
//
// Dual-Path Intake — the capture→encode ORCHESTRATION.
//
// Connects capture to the estate's Corpus, which feeds the semantic
// (BM25 + vector) recall lanes via two paths:
//
//   • REGULAR: capture returns immediately; the drawer is enqueued
//     onto the Corpus's OWN ingest queue (`CorpusContentEngine.enqueueChange`); the Corpus's
//     drain worker pool ingests it. After the queue drains, the drawer is
//     BM25/vector searchable.
//
//   • IMPATIENT: capture ingests the drawer into the Corpus INLINE before
//     returning, skipping the queue — searchable the instant the write returns.
//
// LAYERING: the encode QUEUE + DRAIN + WORKER POOL live in CorpusKit (a Corpus
// queues, drains, and encodes itself — see CorpusContentEngine+QueueEnqueue.swift in CorpusKit).
// GeniusLocusKit is ONLY the orchestrator: it enqueues work into the Corpus, and
// — through the Corpus's `onEncoded` callback wired at provision — rolls up the
// touched LocusKit rooms for the encoded drawers. GLK never performs the encode.
//
// D-A: the write mode is an EXECUTION OPTION on the write verb (a GLK param),
//      not a field on CaptureFrame — mirroring how `scoring` is an option on the
//      recall verb.
//
// G4: the drawer is ingested with `sourceID = drawer.id` so BM25/vector hits
//     hydrate back to the real Drawer row (RecallDirector hydration by drawer id).
//
// This file holds the shared intake constants. Each
// intake verb sits beside it in a file of its own: `WriteMode.swift`,
// `GeniusLocusKit+captureWithMode.swift` (with its helpers
// `+foldCapturedDrawerCentroids` and `+ingestDrawerIntoCorpus`),
// `GeniusLocusKit+captureBatch.swift`, `GeniusLocusKit+awaitEncodeDrain.swift`,
// `GeniusLocusKit+missingDrawerChanges.swift`, `GeniusLocusKit+reindexMissing.swift`
// (with `+reindexMissingDrawers`, `+reindexMissingDeferred` and
// `+payOwedFactVectorsDetached`), `GeniusLocusKit+rollupRoomsCoalesced.swift`,
// `GeniusLocusKit+wireCorpusRoomRollup.swift` and `GeniusLocusKit+writeSSCFacts.swift`.

import CorpusKit
import EideticLib
import Foundation
import LocusKit
import SubstrateML

public extension GeniusLocusKit {

    /// The canonical unclassified-content sentinel UDC code. A drawer that
    /// carries this code arrived at the capture seam without a real
    /// classification. The seam attempts FDC classification on the content
    /// and replaces this sentinel with the resolved code; when the content is
    /// unresolvable the sentinel remains so the drawer still files cleanly.
    ///
    /// "000" is the three-digit root per the FDC code grammar (see LatticeLib
    /// Code.swift): all subject-matter spine codes descend from it. Using the
    /// root (not a child like "000.000") as the sentinel is correct because
    /// a classified drawer never resolves to the bare root — every resolved
    /// code is a spine code or a decimal extension thereof, always more
    /// specific than "000". This gives callers a reliable way to detect
    /// unclassified content without a separate boolean flag.
    static let unclassifiedSentinel: String = "000"

    /// Whether encode-completion audit markers are recorded (A2). ON by default; `MOOTX01_ENCODE_MARKERS=off`
    /// disables. Because recording is flag-gated, "markers present" is a
    /// BUILD INPUT for benchmark artifacts (B2 provenance manifest): an
    /// artifact built with recording off cannot yield INGEST/CYCLE timings
    /// and must fail loudly at measurement, not report nothing.
    /// Read once per process — the flag is an operator decision, not a
    /// per-unit one.
    static let encodeMarkersEnabled: Bool =
        ProcessInfo.processInfo.environment["MOOTX01_ENCODE_MARKERS"] != "off"

    // MARK: - reindexMissing (backfill for pre-wiring drawers)

    /// The default per-pass cap on the number of drawers `reindexMissing`
    /// enqueues in one pass: the starting value of each coordinator's
    /// `reindexMaxJobs`, which only the test seam `setReindexMaxJobsForTests(_:)`
    /// lowers.
    ///
    /// Without a cap, a sufficiently large estate (e.g. a 200k-drawer palace
    /// import) causes `reindexMissing` to enqueue all missing drawers in one
    /// pass, flooding the encode queue and starving live captures of encode
    /// capacity for minutes. 10,000 drawers ≈ 10 MiB of typical content —
    /// enough to make a meaningful dent in a backfill while keeping the queue
    /// drain bounded.
    ///
    /// `reindexMissing` enqueues the missing drawers in passes of at most
    /// `reindexMaxJobs`. Each pass waits for the gated worker until the queue
    /// empties or stalls for `reindexStallWindow`. A call runs at most 1000 passes.
    /// The cap only bounds each pass, not the total. 10,000
    /// keeps each pass's drain bounded (no memory blow-up from an
    /// unpublished vector window); enqueuing the whole corpus at once would
    /// stall the encode.
    static let reindexMaxJobsDefault = 10_000

    /// A `reindexMissing` sweep whose missing set is under this percentage of
    /// the already-indexed sources is a SMALL DELTA: its drawers ride the
    /// encode stream (embedded through the live basis at drain, like any live
    /// capture) and the O(corpus) full-retrain tail is skipped. 5% of a 50k
    /// estate is 2,500 drawers — comfortably inside what the encode drain
    /// handles in near-realtime, while the skipped tail costs tens of minutes
    /// of full-corpus FDC re-encode. Basis freshness for the delta's new
    /// vocabulary arrives with the next large import, explicit `moot_reindex`,
    /// or scheduled maintenance. An empty corpus is never a small delta (cold
    /// initial loads always take the full train-once+embed-once path).
    static let deltaReindexThresholdPercent = 5

    /// Page size for `reindexMissing`'s upfront sweep of the drawers table
    /// via `Estate.activeDrawersAfter(id:limit:)`. Bounds how many full
    /// (content-hydrated) `Drawer` rows any single storage-tier query call
    /// materializes; the sweep walks the whole table in pages of this size.
    /// Independent of `reindexMaxJobs`, which
    /// bounds how many jobs are ENQUEUED per pass, not how many rows are
    /// SCANNED per storage query.
    static let reindexScanPageSize = 2_000

    /// How long each `reindexMissing` pass waits for the gated worker while the
    /// queue makes no progress.
    /// After this window only the pass's wait ends; outstanding jobs stay
    /// queued for the next drainer. Tests lower `reindexStallWindow` on the instance.
    static let defaultReindexStallWindow: TimeInterval = 600

    // MARK: - Internals

    static let roomRollupPendingMetaKey = "merkle_rollup_pending"
}
