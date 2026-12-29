// Over 150 lines: registerDefaultStandingSignals(...) is one function with its parameter docs; splitting it would be a logic change.
import Foundation
import LocusKit
import SynapseKit

/// Registration helper for the standing signals — architecture
/// spec §11.2 plus the contradiction scout (signal 10, the hunter's
/// background half), consolidation sweep (signal 11), the
/// anomaly-flag sweep (signal 12), the span-encode drain
/// (signal 13, ENCODER_RERANK_CONTRACT §10), the harness-gated
/// distilled-fact drain (signal 14), and the contradiction sweep
/// (tiered conflict-tunnel proposals).
/// Signal 8's slot (the stored-distillation sweep) is empty: the distilled
/// rendering is computed inline at read time, so nothing sweeps for it.
///
/// Calling `registerDefaultStandingSignals(in:vectorStore:now:)` registers the six
/// always-on signal specs (`defaultStandingSignalNames`) against the
/// addressed estate's scheduler at their architecture-spec cadences. The
/// eight preference-gated signals (`preferenceGatedStandingSignalNames`:
/// consolidation sweep, contradiction sweep, the maintenance family —
/// maintenance-daemon, decay-sweep, by-reference-validity — and the
/// adaptive-recall trio — temporal-causality-fold, training-daemon,
/// end-of-day-tournament) register only when the caller passes a live cycle closure — the host
/// reads the estate's `.consolidation` / `.contradictionSweep` /
/// `.maintenance` / `.adaptiveRecall` preference and passes nil when it is
/// `.off`, so an opted-out estate carries no such signal at all.
/// The returned dictionary maps
/// each signal's stable name to its freshly-minted `SignalID` so the
/// application can subscribe, inspect, or unregister selectively.
///
/// Order of registration is fixed and stable: the dictionary's keys
/// are the signal-name constants from each signal file. The scheduler
/// itself orders dispatch by `SignalID.rawValue`, so registration
/// order is a property of this helper rather than of the scheduler.
///
/// Signal 7 (TemporalCausalitySignal, T-population fold),
/// signal 9 (TrainingSignal, training-daemon tick) and the daily
/// EndOfDayTournamentSignal are the adaptive-recall trio. The host wraps
/// `kit.runTemporalCausalityFold`, `kit.runTrainingTick` and
/// `kit.endOfDayTournament` and passes them only while the estate's
/// `.adaptiveRecall` preference is not `.off`. The daemon's own threshold
/// gate handles the dormant/active decision; the signal fires the daemon
/// unconditionally and the gate short-circuits below the threshold.
///
/// Signal 12 (AnomalySweepSignal): the current resident `anomalyCycle`
/// enqueues `.anomalySweep` duty and returns zero; a duty worker scores
/// owed containers off the tick, rather than running the sweep inline.
///
/// Signal 13 (SpanEncodeSignal): the current resident `spanEncodeCycle`
/// enqueues `.spanEncode` duty and returns zero; a duty worker pays the
/// encode batch off the tick. Both generic callbacks also permit inline
/// work and return work counts: changed drawers for anomaly sweeps, or
/// units paid for span encoding. They are not enqueue-only contracts.
public extension GeniusLocusKit {

    /// Register every architecture-spec §11.2 standing signal against
    /// the addressed estate's scheduler at its default cadence.
    ///
    /// - Parameters:
    ///   - handle: the estate to register against. Must be an open
    ///     handle in `handles`.
    ///   - vectorStore: the estate's `VectorStore`, required with no default.
    ///     It is passed to `VectorSimilaritySignal.spec(vectorStore:modelID:)`
    ///     so the signal can query real row embeddings on each fire.
    ///   - dreamingCycle: the daemon cycle closure forwarded to
    ///     `DreamingSignal.spec(daemonCycle:)`. The caller constructs a
    ///     `DreamingDaemon` (NeuronKit) with production adapters and wraps
    ///     `daemon.triggerDreamingCycle(now:sessionID:).proposalsEmitted.count`,
    ///     with a session id the caller supplies (the scheduler supplies `now`).
    ///     The daemon writes proposals via `EstateDreamingSink`; the closure
    ///     returns only the count so the scheduler records activity without
    ///     re-dispatching already-persisted frames (single-write invariant).
    ///     Defaults to nil, which registers `DreamingSignal.defaultSpec()`:
    ///     a not-wired diagnostic on each fire, with no daemon cycle run.
    ///   - huntCycle: async closure forwarded to
    ///     `ContradictionScoutSignal.spec(huntCycle:)`. The caller wraps
    ///     `kit.huntContradictions` with the estate handle and model ID;
    ///     the hunt persists proposed contradicts tunnels itself and the
    ///     closure returns (proposed, borderline) counts. Defaults to a
    ///     no-op returning zeros — correct for test registration where no
    ///     live hunter is wired.
    ///   - anomalyCycle: async closure forwarded to
    ///     `AnomalySweepSignal.spec(anomalyCycle:)`. It may run
    ///     `kit.anomalyFlagSweep(handle:now:)` inline, returning the number of
    ///     changed drawers. The current resident instead enqueues `.anomalySweep`
    ///     duty and returns zero; the worker performs the sweep off the tick.
    ///     Defaults to a no-op returning zero, suitable for test registration.
    ///   - spanEncodeCycle: async closure forwarded to
    ///     `SpanEncodeSignal.spec(spanEncodeCycle:)`. It may run
    ///     `kit.runSpanEncodeBatch(handle:encoder:store:now:)` inline and
    ///     return its work count. The current resident instead enqueues
    ///     `.spanEncode` duty and returns zero; the worker pays the encode batch
    ///     off the tick. Defaults to a no-op returning zero.
    ///     Defaults to a no-op returning zero — correct for test registration
    ///     where no live encoder is wired.
    ///   - factExtractionCycle: async closure forwarded to
    ///     `FactExtractionSignal.spec(factExtractionCycle:)`. It runs one
    ///     bounded batch under the active extractor recipe. The default is
    ///     inert while the feature remains in harness qualification.
    ///   - consolidationCycle: optional async closure forwarded to
    ///     `ConsolidationSignal.spec(consolidationCycle:)`. The host wraps
    ///     `kit.consolidationSweepReport(handle:distillFn:now:)` with the
    ///     estate handle and `GeniusLocusKit.consolidationDistillFn`, and
    ///     passes it only when the estate's `.consolidation` preference is
    ///     not `.off`. nil (the default) registers no consolidation signal.
    ///   - contradictionSweepCycle: optional async closure forwarded to
    ///     `ContradictionSweepSignal.spec(sweepCycle:)`. The host wraps
    ///     `kit.proposeConflictTunnels(in:now:)` with the estate handle and
    ///     passes it only when the estate's `.contradictionSweep` preference
    ///     is not `.off`. nil (the default) registers no contradiction-sweep
    ///     signal.
    ///   - maintenanceCycle: optional async closure forwarded to
    ///     `MaintenanceSignal.spec(maintenanceCycle:)`. The host wraps the
    ///     governor's `MaintenanceDaemon.triggerMaintenanceCycle(now:categories:
    ///     [.tombstone])` and returns `tombstoneCandidates`; passed only when
    ///     the estate's `.maintenance` preference is not `.off`. nil (the
    ///     default) registers no maintenance-daemon signal.
    ///   - decayCycle: optional async closure forwarded to
    ///     `DecaySweepSignal.spec(decayCycle:)` — the same call with
    ///     `[.decay]`, returning `decayCandidates`. Same gate as above.
    ///   - byReferenceCycle: optional async closure forwarded to
    ///     `ByReferenceValiditySignal.spec(byReferenceCycle:)` — the same
    ///     call with `[.byReference]`, returning `byReferenceDrifts`. Same
    ///     gate as above.
    ///   - foldCycle: optional async closure forwarded to
    ///     `TemporalCausalitySignal.spec(foldCycle:)`. The host wraps
    ///     `kit.runTemporalCausalityFold(_:now:)` and passes it only when
    ///     the estate's `.adaptiveRecall` preference is not `.off`. nil (the
    ///     default) registers no temporal-causality-fold signal.
    ///   - trainingCycle: optional async closure forwarded to
    ///     `TrainingSignal.spec(trainingCycle:)`. The host wraps
    ///     `kit.runTrainingTick(_:now:)`, which runs `TrainingDaemon.runOnce`
    ///     over the estate's audit log, matrix tier and calibration registry;
    ///     the daemon's threshold gate decides whether to enrich on each
    ///     invocation. Same `.adaptiveRecall` gate as `foldCycle`. nil (the
    ///     default) registers no training-daemon signal.
    ///   - tournamentCycle: optional async closure forwarded to
    ///     `EndOfDayTournamentSignal.spec(tournamentCycle:)`. The host wraps
    ///     `kit.endOfDayTournament(_:now:)`, which folds the day's recall
    ///     traces into `recall_ratings` rows and returns the report. Same
    ///     `.adaptiveRecall` gate as `foldCycle`. nil (the default) registers
    ///     no end-of-day-tournament signal.
    ///   - modelID: the embedding model whose stored vectors are scanned
    ///     by the vector-similarity signal. Default `"minilm-v6"`.
    ///   - now: the deterministic clock — flowed through to the
    ///     scheduler's registration so interval triggers schedule
    ///     their first run relative to a known time.
    /// - Returns: a name → SignalID map, one entry per signal.
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if the handle is
    ///   not in the registry.
    @discardableResult
    func registerDefaultStandingSignals(
        in handle: EstateHandle,
        vectorStore: VectorStore,
        dreamingCycle: (@Sendable (Date) async throws -> Int)? = nil,
        huntCycle: @escaping @Sendable (Date) async throws -> (proposed: Int, borderline: Int)
            = { _ in (0, 0) },
        anomalyCycle: @escaping @Sendable (Date) async throws -> Int = { _ in 0 },
        spanEncodeCycle: @escaping @Sendable (Date) async throws -> Int = { _ in 0 },
        factExtractionCycle: @escaping @Sendable (Date) async throws -> Int = { _ in 0 },
        consolidationCycle: (@Sendable (Date) async throws -> ConsolidationSweepReport)? = nil,
        contradictionSweepCycle: (@Sendable (Date) async throws -> ConflictTunnelProposalReport)? = nil,
        maintenanceCycle: (@Sendable (Date) async throws -> Int)? = nil,
        decayCycle: (@Sendable (Date) async throws -> Int)? = nil,
        byReferenceCycle: (@Sendable (Date) async throws -> Int)? = nil,
        foldCycle: (@Sendable (Date) async throws -> Void)? = nil,
        trainingCycle: (@Sendable (Date) async throws -> String)? = nil,
        tournamentCycle: (@Sendable (Date) async throws -> TournamentReport)? = nil,
        modelID: String = "minilm-v6",
        now: Date
    ) async throws -> [String: SignalID] {
        let dreamingSpec: SignalSpec
        if let dreamingCycle {
            dreamingSpec = DreamingSignal.spec(daemonCycle: dreamingCycle)
        } else {
            dreamingSpec = DreamingSignal.defaultSpec()
        }
        var specs: [SignalSpec] = [
            dreamingSpec,
            // The estate's Corpus, when registered, enables lane 2: drawer-keyed
            // rows under the Corpus's own model ID, each indexed under its
            // Drawer's ID by EncodeIntake. Lane 1 scans rows under `modelID`.
            // The two are one population only when the IDs match, as with the
            // default "minilm-v6". Without a Corpus, only lane 1 runs.
            VectorSimilaritySignal.spec(
                vectorStore: vectorStore, modelID: modelID,
                corpus: corpusKits[handle], corpusIndexState: corpusIndexStates[handle]),
            ContradictionScoutSignal.spec(huntCycle: huntCycle),
        ]
        if let consolidationCycle {
            specs.append(ConsolidationSignal.spec(consolidationCycle: consolidationCycle))
        }
        specs.append(contentsOf: [
            // AnomalySweepSignal (signal 12, ENCODER_RERANK_CONTRACT §12):
            // sweep setting/clearing bit 26 (isAnomalous).
            AnomalySweepSignal.spec(anomalyCycle: anomalyCycle),
            // SpanEncodeSignal (ENCODER_RERANK_CONTRACT §10, signal 13):
            // REM-ALPHA drain encoding bit-27-clear drawers into int8 span vectors.
            SpanEncodeSignal.spec(spanEncodeCycle: spanEncodeCycle),
            // Signal 14: bounded fact extraction over bit-28 debt. The host
            // closure calls runFactExtractionBatch only after explicit recipe
            // activation; otherwise the default is a diagnostic no-op.
            FactExtractionSignal.spec(factExtractionCycle: factExtractionCycle),
        ])
        if let contradictionSweepCycle {
            specs.append(ContradictionSweepSignal.spec(sweepCycle: contradictionSweepCycle))
        }
        // Maintenance family: tombstone, decay, by-reference.
        if let maintenanceCycle {
            specs.append(MaintenanceSignal.spec(maintenanceCycle: maintenanceCycle))
        }
        if let decayCycle {
            specs.append(DecaySweepSignal.spec(decayCycle: decayCycle))
        }
        if let byReferenceCycle {
            specs.append(ByReferenceValiditySignal.spec(byReferenceCycle: byReferenceCycle))
        }
        // Adaptive-recall trio: T-population fold (signal 7) and
        // training-daemon tick (signal 9) keep the matrix tier learning;
        // end-of-day tournament (daily) folds recall traces into recall_ratings.
        if let foldCycle {
            specs.append(TemporalCausalitySignal.spec(foldCycle: foldCycle))
        }
        if let trainingCycle {
            specs.append(TrainingSignal.spec(trainingCycle: trainingCycle))
        }
        if let tournamentCycle {
            specs.append(EndOfDayTournamentSignal.spec(tournamentCycle: tournamentCycle))
        }
        var registered: [String: SignalID] = [:]
        for spec in specs {
            let id = try await registerStandingSignal(spec, in: handle, now: now)
            registered[spec.name] = id
        }
        return registered
    }
}
