// CorpusGrowthProbe.swift
//
// Seam for the dreaming daemon's auto-reindex step: a protocol the daemon
// calls to (1) read the current vocabulary anchor via `vocabAnchor()` and
// (2) trigger a full basis retrain via `reindex(now:)` when vocabulary
// growth crosses the configured fraction/floor threshold.
//
// ── Which providers are retrained ─────────────────────────────────────────
// This probe pays GLK's retrain-basis duty, whose drain runs
// `GeniusLocusKit.reindexCorpus`, which retrains whatever providers are
// registered in the estate's Corpus. The estate default ensemble,
// `CorpusEnsemble.defaultEnsemble()`, is Random Indexing only. GLK owns the
// wing-scoped LSA bases, so LSA is retrained only where GLK registers it; the
// `GeniusLocusKit.wingLSAEnabled` flag does not bound that path (GLK documents a
// retrain-path leak in GeniusLocusKit+ScopedLSA.swift).
//
// ── Design rationale ─────────────────────────────────────────────────────
// Distributional embedding bases (RI / LSA) train on the
// vocabulary present at first ingest and never grow incrementally — their
// basis is frozen until an explicit `reindex`. Terms ingested AFTER the
// last retrain are OOV (out-of-vocabulary) and produce only zero-vectors
// in the dense recall lane, silently missing novel content. The daemon is
// the natural auto-trigger: it already runs on a background cadence and
// has access to the GLK seam surface. Adding the growth probe here keeps
// the retrain policy inside the autonomic governor (NeuronKit) where it
// belongs, rather than in app code or the GLK verb surface.
//
// ── Separation from existing seams ───────────────────────────────────────
// `DreamingSubstrateReader` and `DreamingProposalSink` are untouched so
// their conformance contracts remain stable. The probe is a separate
// injected seam — optional (nil = no auto-reindex, correct for test fakes
// that do not wire a Corpus) — so existing tests need no changes.
//
// ── B-1 compliance ───────────────────────────────────────────────────────
// The production adapter (`EstateCorpusGrowthProbe`) calls GLK surface
// methods: `maintainScopedLSA(_:now:)`, `corpusVocabAnchor(handle:)`, and
// `enqueueRetrainBasis`/`drainDuty` for the retrain-basis duty, whose drain runs
// `reindexCorpus(handle:now:)`. The daemon never touches CorpusKit directly.

import Foundation
import GeniusLocusKit
import OSLog

// MARK: - Protocol

/// Read-and-trigger seam for corpus auto-reindex (NEURONKIT_SPEC § 12.6.1,
/// the ALPHA corpus-growth probe).
///
/// Injected into `DreamingDaemon`. The daemon calls `vocabAnchor()` at
/// every cycle to measure vocabulary growth since the last retrain, then calls
/// `reindex(now:)` when growth crosses the vocab-growth fraction/floor.
/// `EstateCorpusGrowthProbe` is the production adapter; in-memory fakes
/// satisfy this protocol in tests.
public protocol CorpusGrowthProbe: Sendable {

    /// Check persisted wing baselines at every ALPHA/THETA opportunity. This
    /// also catches missing bases and source removals. GLK owns scope selection
    /// and advances only published wings.
    /// False leaves maintenance debt for the next opportunity.
    func maintainScopedBasis(now: Date) async throws -> Bool

    /// Current maintained vocabulary anchor for the probe's estate corpus — the
    /// maximum maintained vocabulary size across its trainable providers. Returns
    /// 0 when no Corpus is wired (e.g. a LocusOnly estate) or no trainable
    /// provider is present, so the growth delta is always zero and the gate never
    /// fires for un-wired estates.
    func vocabAnchor() async throws -> Int

    /// Trigger a full basis retrain on the probe's estate corpus.
    ///
    /// - Parameter now: Deterministic timestamp from the caller (never
    ///   `Date()` inside the engine; engine determinism rule).
    /// - Returns: `true` for a full retrain; `false` when a backstop was
    ///   reached and the serving basis was kept (DEGRADED), or when no
    ///   retrain job ran here, normally because another process holds the
    ///   retrain-basis claim lease. The caller (the dreaming daemon's growth
    ///   gate) must not advance its vocabulary baseline on `false`, so the
    ///   retrain re-fires on the next cycle instead of being silently
    ///   accepted as caught up.
    /// - Throws: when the retrain-basis enqueue or claim fails (GeniusLocusKit
    ///   `counterExhausted` for a refused stamp, `estateNotOpen` for a stale
    ///   handle, or a failed claim; nothing runs), or when the retrain itself
    ///   throws (its claimed job is completed with concerns).
    @discardableResult
    func reindex(now: Date) async throws -> Bool
}
