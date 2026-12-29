// ThetaBasisRetrainHook.swift
//
// Seam for the dreaming daemon's THETA-gate basis-retrain duty: a protocol
// the daemon calls once per THETA cycle (daily cadence) to trigger a full
// corpus basis retrain so distributional embedding bases do not stale without
// a manual `moot_reindex`.
//
// ── Which providers are retrained ─────────────────────────────────────────
// This hook pays GLK's retrain-basis duty, whose drain runs
// `GeniusLocusKit.reindexCorpus`. That retrains whatever providers are
// registered in the estate's Corpus. The estate default ensemble,
// `CorpusEnsemble.defaultEnsemble()`, is Random Indexing only. GLK owns the
// wing-scoped LSA bases, so LSA is retrained only where GLK registers it; the
// `GeniusLocusKit.wingLSAEnabled` flag does not bound that path (GLK documents a
// retrain-path leak in GeniusLocusKit+ScopedLSA.swift).
//
// ── Design rationale ─────────────────────────────────────────────────────
// Distributional embedding bases (RI / LSA) freeze their
// vocabulary at training time. The corpus-growth probe (`CorpusGrowthProbe`)
// fires a retrain on vocabulary GROWTH within ALPHA cycles, but that gate
// can be silent on quiescent estates where content changes in kind rather
// than in raw word count. Attaching a drift-gated daily retrain to the
// existing THETA gate (24 h cadence) provides a backstop: if ALPHA has been
// keeping the basis current the drift delta is under the threshold and THETA
// skips the retrain; if ALPHA has been failing or the estate was quiescent,
// THETA fires and refreshes the basis.
//
// ── Failure handling ─────────────────────────────────────────────────────
// Retrain failures are caught and reported as `theta_retrain_error` but do NOT
// abort the THETA cycle — a stale basis degrades dense recall; it does not
// break the daemon's proposal and diary functions.

import Foundation
import GeniusLocusKit
import OSLog

// MARK: - Protocol

/// Seam for the THETA-gate corpus basis retrain
/// (NEURONKIT_SPEC § 12.6.1).
///
/// Injected into `DreamingDaemon`. The daemon calls `retrain(now:)` when
/// the vocabulary-drift gate warrants it on a THETA cadence (24 h). If a
/// `CorpusGrowthProbe` is also wired, the daemon applies the same drift
/// threshold the ALPHA step uses and skips the retrain when ALPHA has already
/// kept the basis current. Without a probe the retrain fires unconditionally
/// (correct for LocusOnly estates and injectionless tests).
/// `EstateThetaBasisRetrainHook` is the production adapter; tests use
/// in-memory fakes.
///
/// - Note: A nil `thetaRetrainHook` in `DreamingDaemon.init` silently
///   disables the duty (correct for LocusOnly estates and tests).
public protocol ThetaBasisRetrainHook: Sendable {

    /// Trigger a full corpus basis retrain for this hook's estate.
    ///
    /// Called once per THETA cycle, after the consolidation diary entry is
    /// written and `lastThetaRunAt` has been advanced. Failures are caught
    /// by the daemon and reported, so this method may throw without aborting
    /// the cycle.
    ///
    /// - Parameter now: Deterministic timestamp from the caller (never
    ///   `Date()` inside the engine; engine determinism rule).
    /// - Returns: `true` for a full retrain run here; `false` when the
    ///   retrain degraded (a backstop was reached and the serving basis was
    ///   kept), or no retrain job ran here (normally because another process
    ///   holds the claim lease). The caller must not advance its vocabulary
    ///   baseline on `false`.
    /// - Throws: when the retrain-basis enqueue or claim fails (GeniusLocusKit
    ///   `counterExhausted` for a refused stamp, `estateNotOpen` for a stale
    ///   handle, or a failed claim; nothing runs), or when the retrain itself
    ///   throws (its claimed job is completed with concerns); the daemon
    ///   reports `theta_retrain_error` and keeps its baseline.
    @discardableResult
    func retrain(now: Date) async throws -> Bool
}

// MARK: - Production adapter

/// Production `ThetaBasisRetrainHook` that pays GLK's retrain-basis duty
/// (`DutyKind.retrainBasis`), whose drain runs
/// `GeniusLocusKit.reindexCorpus(handle:now:)`.
///
/// Lives in NeuronKit — it imports both NeuronKit (the `ThetaBasisRetrainHook`
/// protocol) and GeniusLocusKit (the composition surface), which is the same
/// layering used by `EstateCorpusGrowthProbe`. The daemon never touches
/// GeniusLocusKit or CorpusKit directly.
public struct EstateThetaBasisRetrainHook: ThetaBasisRetrainHook {

    private let handle: EstateHandle
    private let kit: GeniusLocusKit

    private static let log = Logger(
        subsystem: NeuronKitLogging.subsystem,
        category: "NeuronKit"
    )

    /// Construct a hook over the addressed estate.
    ///
    /// - Parameters:
    ///   - handle: The estate whose Corpus basis this hook retrains daily.
    ///   - kit: The GeniusLocusKit actor that owns the estate registry.
    public init(handle: EstateHandle, kit: GeniusLocusKit) {
        self.handle = handle
        self.kit = kit
    }

    @discardableResult
    public func retrain(now: Date) async throws -> Bool {
        try await runRetrainBasisDuty(
            kit: kit, handle: handle, reason: .vocabularyDrift, now: now, log: Self.log,
            prefix: "theta-retrain", retrained: "corpus basis retrained"
        )
    }
}
