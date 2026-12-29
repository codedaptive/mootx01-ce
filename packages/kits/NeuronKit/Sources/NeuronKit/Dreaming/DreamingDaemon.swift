// DreamingDaemon.swift
// Over 150 lines: the actor's methods read and write its private stored state, so they stay in the actor's file (S-551 item 4).
//
// The dreaming daemon mines substrate state for latent associations the
// user has not explicitly made. REM-ALPHA routes passing drawer pairs to
// the dreamed-tunnel sink; REM-THETA emits consolidation proposals. It is
// autonomic: it ticks on a schedule and on demand. Its write surface
// (DreamingProposalSink) covers dreamed-tunnel writes, proposals, diary
// entries, recall-trace pruning, retirement (OMEGA), and cycle markers.
//
// ── Why this daemon talks to seams, not to GLK verbs ──────────────────
// MOOTx01 invariant B-1: NeuronKit never executes SQL and never calls
// LocusKit / SynapseKit / CorpusKit directly; the estate handle is the only
// write surface. Even with `propose` live (Brain layer), no estate verb
// reads RecallTraceItem rows, reads existing
// Tunnels, or writes a DiaryEntry. So the daemon depends on
// NeuronKit-owned seam protocols (`DreamingSubstrateReader` for reads,
// `DreamingProposalSink` for writes (dreamed tunnels, proposals, diary,
// trace-prune, retire, cycle markers),
// for the manifest-resident policy, `RewardSource` for the reward
// signal). The production adapters (`EstateDreamingReader`,
// `EstateDreamingSink`) bind these seams to real estate calls through
// the GLK surface. The daemon references the substrate VALUE types
// (RecallTraceItem, DiaryEntry, Tunnel, ProposeFrame) but calls no
// substrate method, so B-1 holds.
//
// ── Determinism ───────────────────────────────────────────────────────
// Every computation is deterministic: the daemon never
// calls `Date()` internally. The caller passes `now` into every cycle
// and pump. The conformance tests drive an injected clock by advancing
// the `now` they pass; there are no wall-clock sleeps anywhere.

import Foundation
import GeniusLocusKit
import IntellectusLib
import SubstrateTypes

/// The dreaming daemon — a background actor so it never blocks the
/// caller (§ 3 autonomic contract). Idempotent across cycles (B-4):
/// active dreamed tunnels and declared tunnels (retired ones included) suppress ALPHA
/// duplicates; active dreamed and active declared tunnels suppress THETA duplicates; THETA
/// proposal keys persist until their pair has an active tunnel.
public actor DreamingDaemon {

    // MARK: - Injected seams

    private let reader: DreamingSubstrateReader
    private let sink: DreamingProposalSink
    private let rewardSource: RewardSource
    private let policyStore: DreamingPolicyStore

    /// Writes daemon state through `policyStore`, one save at a time, and
    /// skips a save whose state equals the last one saved.
    private let stateWriter: DreamingDaemonStateWriter

    /// Optional corpus growth probe for the auto-reindex step. When non-nil,
    /// the daemon measures VOCABULARY growth at the end of each cycle and triggers
    /// `CorpusGrowthProbe.reindex(now:)` when growth since the last retrain
    /// crosses the vocab-growth fraction/floor. Nil disables auto-reindex (correct
    /// for test environments that do not wire a live Corpus).
    private let growthProbe: (any CorpusGrowthProbe)?

    /// Optional hook for the THETA-gate daily basis retrain. When non-nil,
    /// the daemon calls `ThetaBasisRetrainHook.retrain(now:)` once per THETA
    /// cycle — regardless of whether consolidation produced proposals — so the
    /// embedding basis stays current with ingested content on a daily cadence.
    /// Nil disables the duty (correct for LocusOnly estates and tests). Failures
    /// are reported as `theta_retrain_error` but do not abort the THETA cycle.
    private let thetaRetrainHook: (any ThetaBasisRetrainHook)?

    /// Optional HNSW graph maintenance seam for the cadence duties.
    ///
    /// When non-nil the daemon calls `HNSWGraphMaintenance` methods at BETA only:
    ///   • ALPHA growth-gate reindex → no seam call. The retrain publishes through
    ///     CorpusKit's `publishShadowRegistry(modelIDs:into:)`, and CorpusKit's
    ///     post-publish loop calls `rebuildHNSWIndex(for:)` for each trainable model.
    ///   • THETA basis retrain → no seam call, for the same reason: the retrain's
    ///     publish is followed by CorpusKit's per-model graph rebuild.
    ///   • BETA compaction fires → `compactFloatIndexTombstones(now:)` (tombstones
    ///     swept) and `reclaimSupersededGenerations(now:)` (superseded vector rows
    ///     deleted from the estate, clearing 'pending-reclaim' registry state).
    /// Nil safely disables all HNSW duties (correct for estates with no float
    /// lane and for tests that do not require approximate NN).
    private let hnswMaintenance: (any HNSWGraphMaintenance)?

    /// Fractional vocabulary growth above which the daemon triggers a corpus
    /// basis retrain. Defaults to `autoReindexVocabGrowthFraction` (0.10). See
    /// that constant for the vocabulary-drift rationale.
    private let reindexVocabGrowthFraction: Double

    /// Absolute floor on new vocabulary terms before a retrain, regardless of the
    /// fraction. Defaults to `autoReindexVocabGrowthFloor` (25 terms).
    private let reindexVocabGrowthFloor: Int

    // MARK: - Mutable state (actor-isolated)

    /// Current discovery parameters. Mutated by `registerDreamingPolicy`,
    /// persisted through `policyStore`.
    private var policy: DreamingPolicy

    /// The current trigger mode, updated by the bandit after each cycle.
    /// Starts at the injected value (default `.timer`); the bandit
    /// re-selects each cycle via Thompson Sampling once reward is observed.
    private var triggerMode: DreamingTriggerMode

    /// Thompson-Sampling Beta bandit that selects the trigger mode per
    /// estate from observed dreaming-cycle reward (trigger modes: NEURONKIT_SPEC § 12.7).
    /// Mutable because each cycle updates the selected arm's posterior
    /// and re-selects. Persisted by the daemon after each cycle via
    /// `policyStore.saveBandit(bandit)`; restored on restart via
    /// `policyStore.loadBandit()`.
    private var bandit: SolverBandit

    /// Last timer-path cycle time, for the tick-cadence decision in `pump`.
    /// Tracks only timer-triggered fires so event-path fires in `.hybrid`
    /// mode do not reset the timer countdown; the two paths are independent.
    private var lastTickAt: Date?

    /// Candidate keys already proposed in a prior cycle. The idempotency
    /// memory (B-4): a key here is suppressed until a THETA cycle sees an
    /// active tunnel for its pair, which removes it from this set.
    private var proposedKeys: Set<String> = []

    /// Vocabulary size at the time of the most recent corpus basis retrain (or
    /// at daemon initialisation, whichever is later). The auto-reindex gate fires
    /// when `liveVocab − lastReindexVocab` crosses the vocab-growth fraction/floor.
    /// Initialised to −1 (sentinel) so the first cycle always reads the live
    /// vocabulary and establishes the baseline before any threshold comparison.
    private var lastReindexVocab: Int = -1

    /// EWC++ consolidated confidence by candidate key (step 4).
    private var consolidated: [String: Float] = [:]

    /// Number of cycles run. Recorded in the cycle diary entry.
    private var cycleCount: Int = 0

    /// Per-pair co-recall counts: how many distinct recall events have co-recalled
    /// the drawer pair (a, b). Keyed by the canonical pair key (same "min|max"
    /// format as `consolidated` and `proposedKeys`). Bumped by the drain step,
    /// not by this module, via `bumpCoRecall(_:_:at:)`. Consumed by the decision
    /// step for the `minAttempts` gate. Persisted through
    /// `DreamingDaemonState.coRecallCounts` so counts survive daemon restarts.
    private var coRecallCounts: [String: Int] = [:]

    /// Time each pair was last co-recalled, by canonical pair key. Set by
    /// `bumpCoRecall(_:_:at:)`; pairs with no time are stamped at the start of
    /// ALPHA, THETA and BETA. Read by REM-BETA's age prune. Persisted through
    /// `DreamingDaemonState.lastCoRecalledAt`.
    private var lastCoRecalledAt: [String: Date] = [:]

    // MARK: - Periodic cycle last-run timestamps (REM dispatch table)

    /// Wall-clock instant of the last REM-THETA (daily consolidation) run.
    /// Nil = never run. The dispatch table's THETA due-check gates on
    /// `now >= lastThetaRunAt + 24 h`. Persisted in
    /// `DreamingDaemonState.lastThetaRunAt` so the gate survives restarts
    /// (stdio-only estates consolidate lazily on invocation, not on a clock).
    private var lastThetaRunAt: Date? = nil

    /// Wall-clock instant of the last REM-BETA (weekly prune) run.
    /// Nil = never run. Driven by `runBetaCycle`. Persisted
    /// alongside THETA and OMEGA.
    private var lastBetaRunAt: Date? = nil

    /// Wall-clock instant of the last REM-OMEGA (biweekly retire) run.
    /// Nil = never run. Driven by `runOmegaCycle`. Persisted
    /// alongside THETA and BETA.
    private var lastOmegaRunAt: Date? = nil

    // MARK: - Init

    /// Construct a daemon over the injected seams.
    ///
    /// - Parameters:
    ///   - reader: substrate read seam.
    ///   - sink: dreamed-tunnel, proposal, diary, and housekeeping write seam.
    ///   - rewardSource: reward-signal seam. Defaults to the v1
    ///     single-source `RecallTraceRewardSource` (`RecallTraceItem.used`).
    ///   - policyStore: manifest-resident policy persistence seam.
    ///   - triggerMode: trigger seam. Defaults to `.timer`.
    ///   - policy: initial in-memory policy. Defaults to the spec
    ///     defaults; `loadPersistedPolicy()` overrides it from the store.
    ///   - growthProbe: optional corpus-growth probe for the auto-reindex
    ///     step. When non-nil, each cycle measures vocabulary growth and
    ///     triggers a basis retrain when growth crosses the fraction/floor.
    ///     Defaults to nil (auto-reindex disabled). Production callers pass
    ///     an `EstateCorpusGrowthProbe` to light the auto-reindex lane.
    ///   - reindexVocabGrowthFraction: fractional vocabulary growth above which a
    ///     corpus basis retrain is triggered. Defaults to
    ///     `autoReindexVocabGrowthFraction` (0.10).
    ///   - reindexVocabGrowthFloor: absolute floor on new vocabulary terms before
    ///     a retrain, regardless of the fraction. Defaults to
    ///     `autoReindexVocabGrowthFloor` (25 terms).
    ///   - thetaRetrainHook: optional hook for the THETA-gate daily basis retrain.
    ///     When non-nil, the daemon calls `ThetaBasisRetrainHook.retrain(now:)` once
    ///     per THETA cycle so the embedding basis stays current on a daily cadence.
    ///     Defaults to nil (duty disabled). Production callers pass an
    ///     `EstateThetaBasisRetrainHook` to activate the daily retrain lane.
    ///   - hnswMaintenance: optional HNSW graph maintenance seam. When non-nil,
    ///     the daemon calls `compactFloatIndexTombstones` and
    ///     `reclaimSupersededGenerations` on BETA. THETA and ALPHA call nothing on
    ///     the seam: their retrain publishes through CorpusKit's
    ///     `publishShadowRegistry(modelIDs:into:)`, and CorpusKit's post-publish
    ///     loop calls `rebuildHNSWIndex(for:)` for each trainable model.
    ///     Defaults to nil (all HNSW duties disabled). Production callers pass an
    ///     `EstateHNSWGraphMaintenance` to activate the approximate NN maintenance lane.
    public init(
        reader: DreamingSubstrateReader,
        sink: DreamingProposalSink,
        rewardSource: RewardSource = RecallTraceRewardSource(),
        policyStore: DreamingPolicyStore,
        triggerMode: DreamingTriggerMode = .default,
        bandit: SolverBandit = SolverBandit(),
        policy: DreamingPolicy = .default,
        growthProbe: (any CorpusGrowthProbe)? = nil,
        reindexVocabGrowthFraction: Double = autoReindexVocabGrowthFraction,
        reindexVocabGrowthFloor: Int = autoReindexVocabGrowthFloor,
        thetaRetrainHook: (any ThetaBasisRetrainHook)? = nil,
        hnswMaintenance: (any HNSWGraphMaintenance)? = nil
    ) {
        self.reader = reader
        self.sink = sink
        self.rewardSource = rewardSource
        self.policyStore = policyStore
        self.stateWriter = DreamingDaemonStateWriter(store: policyStore)
        self.triggerMode = triggerMode
        self.bandit = bandit
        self.policy = policy
        self.growthProbe = growthProbe
        self.reindexVocabGrowthFraction = reindexVocabGrowthFraction
        self.reindexVocabGrowthFloor = reindexVocabGrowthFloor
        self.thetaRetrainHook = thetaRetrainHook
        self.hnswMaintenance = hnswMaintenance
    }

    // MARK: - Policy registration

    /// Register the dreaming discovery parameters and persist them to the
    /// manifest seam. Defaults match `DreamingPolicy`'s.
    ///
    /// - Parameters:
    ///   - minSuccessRate: reward threshold above which a row is a success. Default 0.6.
    ///   - minConfidence: minimum contrastive confidence to propose. Default 0.7.
    ///   - minAttempts: minimum co-recall count to be eligible. Default 3.
    ///   - tickIntervalMs: timer cadence in milliseconds. Default 300_000.
    ///   - eventObservationThreshold: pending dreaming-queue job count at which
    ///     an event-mode cycle fires. Default 1, C-1's `pending_count > 0` gate
    ///     (any non-zero pending count triggers).
    ///   - betaPruneWindowSeconds: seconds an unconfident pair may go without a
    ///     co-recall before REM-BETA drops it. Default 1_209_600 (14 days).
    public func registerDreamingPolicy(
        minSuccessRate: Float = 0.6,
        minConfidence: Float = 0.7,
        minAttempts: Int = 3,
        tickIntervalMs: Int = 300_000,
        eventObservationThreshold: Int = 1,
        betaPruneWindowSeconds: Double = DreamingPolicy.defaultBetaPruneWindowSeconds
    ) async throws {
        let next = DreamingPolicy(
            minSuccessRate: minSuccessRate,
            minConfidence: minConfidence,
            minAttempts: minAttempts,
            tickIntervalMs: tickIntervalMs,
            eventObservationThreshold: eventObservationThreshold,
            betaPruneWindowSeconds: betaPruneWindowSeconds
        )
        policy = next
        try await policyStore.savePolicy(next)
    }

    /// Load the persisted policy and bandit state from the manifest seam,
    /// if any. Call once after construction to pick up state a prior run
    /// registered. The bandit reverts to a fresh uniform prior if no
    /// persisted state is found.
    public func loadPersistedPolicy() async throws {
        if let stored = try await policyStore.loadPolicy() {
            policy = stored
        }
        if let stored = try await policyStore.loadBandit() {
            // Guard: a malformed persisted bandit (wrong arm count) could crash
            // select() on arms[0] or silently drop trigger modes. SolverBandit's
            // custom Decodable already resets to a uniform prior in that case,
            // but validate the arm count explicitly before assigning to actor
            // state so even a programmatically-constructed invalid bandit is
            // rejected. A zero-arm bandit must never replace the in-memory prior.
            if stored.arms.count == DreamingTriggerMode.allCases.count {
                bandit = stored
            }
            // else: malformed persisted bandit — keep the in-memory uniform prior
        }
        // Manifest-backed daemon state: restore the daemon's idempotency/cycle memory so a restart
        // does not re-propose already-proposed candidates, re-consolidate, or reset
        // the cycle counter. Absent state leaves the in-memory defaults in place.
        // Also restore the periodic-cycle last-run timestamps so THETA/BETA/OMEGA
        // cadences gate correctly after a restart (stdio-only estates consolidate
        // lazily on invocation using these persisted timestamps).
        if let state = try await policyStore.loadDaemonState() {
            await stateWriter.restored(state)
            lastTickAt = state.lastTickAt
            proposedKeys = Set(state.proposedKeys)
            lastReindexVocab = state.lastReindexVocab
            consolidated = state.consolidated
            cycleCount = state.cycleCount
            coRecallCounts = state.coRecallCounts
            lastCoRecalledAt = state.lastCoRecalledAt
            lastThetaRunAt = state.lastThetaRunAt
            lastBetaRunAt = state.lastBetaRunAt
            lastOmegaRunAt = state.lastOmegaRunAt
        }
    }

    /// Snapshot the current daemon cycle state for persistence. `proposedKeys`
    /// is emitted sorted so the serialized manifest value is byte-stable.
    /// Includes the periodic-cycle last-run timestamps so THETA/BETA/OMEGA
    /// cadences survive restarts.
    private func currentDaemonState() -> DreamingDaemonState {
        DreamingDaemonState(
            lastTickAt: lastTickAt,
            proposedKeys: proposedKeys.sorted(),
            lastReindexVocab: lastReindexVocab,
            consolidated: consolidated,
            cycleCount: cycleCount,
            coRecallCounts: coRecallCounts,
            lastThetaRunAt: lastThetaRunAt,
            lastBetaRunAt: lastBetaRunAt,
            lastOmegaRunAt: lastOmegaRunAt,
            lastCoRecalledAt: lastCoRecalledAt
        )
    }

    /// Testable snapshot accessor — exposes `currentDaemonState()` to
    /// `@testable import NeuronKit` test targets so the persistence round-trip
    /// (CR-4) can assert that co-recall counts and other cycle-state fields are
    /// correctly serialized without running a full dreaming cycle.
    func currentDaemonState_testOnly() -> DreamingDaemonState {
        currentDaemonState()
    }

    /// The current policy. Exposed for the manifest round-trip test.
    public func currentPolicy() -> DreamingPolicy { policy }

    /// The current bandit-selected trigger mode. Updated after each cycle
    /// via Thompson Sampling; callers (e.g. the host loop) read this to
    /// decide scheduling strategy for the next cycle.
    public func currentTriggerMode() -> DreamingTriggerMode { triggerMode }

    /// The current bandit state. Exposed so the host layer can persist
    /// it via the policy seam after each pump/cycle.
    public func currentBandit() -> SolverBandit { bandit }

    /// The wired reward source's kind. Exposed for C-15 (assert the
    /// reward seam is present and defaulted to the recall-trace source).
    public func rewardSourceKind() -> RewardSourceKind { rewardSource.kind }

    // MARK: - Co-recall counts (NEURONKIT_SPEC § 12.4)

    /// Increment the co-recall count for the canonical pair (a, b) by 1 and
    /// record `now` as the pair's last co-recall time.
    ///
    /// The pair is canonicalized order-independently: whichever endpoint
    /// sorts lower lexicographically is placed first, so
    /// `bumpCoRecall("x", "y", at: now)` and `bumpCoRecall("y", "x", at: now)` update the
    /// same counter. The canonical key format is `"min|max"`, identical to
    /// `DreamingDecision.candidateKey` used for `consolidated` and
    /// `proposedKeys`.
    ///
    /// Each call is one increment; the drain step calls once per distinct
    /// recall event. The count and time are persisted in
    /// `DreamingDaemonState.coRecallCounts` and `.lastCoRecalledAt`.
    public func bumpCoRecall(_ a: String, _ b: String, at now: Date) {
        let key = DreamingDecision.candidateKey(a, b)
        coRecallCounts[key, default: 0] += 1
        lastCoRecalledAt[key] = now
    }

    /// Return the co-recall count for the canonical pair (a, b).
    ///
    /// Returns 0 when the pair has not been co-recalled yet. The lookup is
    /// order-independent: `coRecallCount("x", "y")` and
    /// `coRecallCount("y", "x")` return the same value. Consumed by the
    /// decision step for the `minAttempts` gate.
    public func coRecallCount(_ a: String, _ b: String) -> Int {
        let key = DreamingDecision.candidateKey(a, b)
        return coRecallCounts[key] ?? 0
    }

    // MARK: - Tick driving

    /// Cheap predicate: would the timer path of `pump(now:sessionID:)` fire at `now`?
    ///
    /// Lets the resident governor SKIP building the (expensive) substrate-reader
    /// snapshot on ticks where the timer interval has not elapsed. Without this,
    /// the governor builds an EstateDreamingReader — a full `recall_trace` window
    /// scan and dreaming-queue probe — on every base tick (sub-second), even though
    /// dreaming fires only every `tickIntervalMs` (300 s default); on a high-traffic
    /// estate that contends the estate connection with the encode drain. Mirrors the
    /// gate inside `pump`; does NOT mutate state. `.event` mode never fires on the
    /// timer path, so it returns false.
    public func timerDue(now: Date) -> Bool {
        guard triggerMode != .event else { return false }
        guard let last = lastTickAt else { return true }
        return now.timeIntervalSince(last) * 1000.0 >= Double(policy.tickIntervalMs)
    }

    /// Run one cycle iff the trigger-mode timer condition is satisfied.
    ///
    /// - **`.timer`** and **`.hybrid`**: fires when `tickIntervalMs` has
    ///   elapsed since the last TIMER fire (C-1 ±10% jitter allowed), or on
    ///   the first call when no prior timer tick exists. Returns `nil` when
    ///   the interval has not elapsed. Sets `lastTickAt` on fire so the
    ///   cadence tracks only timer fires.
    /// - **`.event`**: the timer path is inactive for this mode. Returns
    ///   `nil` unconditionally; use `pumpOnEvent(observationCount:now:sessionID:)` to
    ///   trigger event-mode cycles.
    ///
    /// The caller advances `now` from its own clock; the daemon performs
    /// no sleeping. Conformance C-1 allows ±10% jitter on the cadence.
    /// `sessionID` is caller-owned and passed unchanged to both cycle markers.
    public func pump(now: Date, sessionID: String) async throws -> DreamingCycleReport? {
        // `.event` mode: timer path is inactive. The caller must use
        // `pumpOnEvent` to drive this mode — a timer that fires for an
        // event-only mode would make `.event` an alias for `.timer`,
        // violating the mode-naming contract.
        guard triggerMode != .event else { return nil }

        if let last = lastTickAt {
            let elapsedMs = now.timeIntervalSince(last) * 1000.0
            guard elapsedMs >= Double(policy.tickIntervalMs) else { return nil }
        }
        // Advance the timer baseline AT THE CADENCE GATE — before running the
        // cycle — so a failed cycle (one that throws) does not leave lastTickAt
        // nil and cause the next pump call to fire again immediately. A skipped
        // or failed cadence slot is still consumed: the interval resets from
        // `now`, preventing a rapid-retry hammering of the substrate on repeated
        // errors. Event-path fires (pumpOnEvent) do NOT update lastTickAt —
        // the two paths are fully independent.
        lastTickAt = now
        let report = try await runCycle(now: now, sessionID: sessionID)
        return report
    }

    /// Run one cycle iff the trigger-mode event condition is satisfied.
    ///
    /// - **`.event`**: fires when `observationCount` is at or above
    ///   `policy.eventObservationThreshold`, indicating the estate has
    ///   accumulated sufficient new activity (dreaming-queue items pending)
    ///   to warrant dreaming. Returns `nil` when below threshold.
    /// - **`.hybrid`**: fires on the event condition in addition to the
    ///   timer path in `pump`. Allows the same daemon to fire from either
    ///   source so neither signal is missed.
    /// - **`.timer`**: the event path is inactive for this mode. Returns
    ///   `nil` unconditionally; use `pump(now:sessionID:)` instead.
    ///
    /// The caller derives `observationCount` from the estate's pending
    /// dreaming-queue job count and passes it here; this keeps the seam
    /// contract intact (the daemon itself drains the queue inside
    /// `runCycle` via `DreamingSubstrateReader.drainDreamingWindow()`).
    ///
    /// - Parameters:
    ///   - observationCount: the current pending dreaming-queue job count
    ///     for the estate, used to gate the event threshold.
    ///   - now: deterministic clock supplied by the caller.
    ///   - sessionID: caller-owned identity passed unchanged to both cycle markers.
    /// - Returns: a `DreamingCycleReport` when the cycle fires, `nil`
    ///   when the event threshold is not met or the mode is `.timer`.
    public func pumpOnEvent(observationCount: Int, now: Date, sessionID: String) async throws -> DreamingCycleReport? {
        // `.timer` mode: event path is inactive. The caller must use
        // `pump(now:sessionID:)` to drive this mode.
        guard triggerMode != .timer else { return nil }

        // Fire when the observation count meets or exceeds the threshold —
        // the estate has accumulated enough activity to warrant dreaming.
        guard observationCount >= policy.eventObservationThreshold else { return nil }

        return try await runCycle(now: now, sessionID: sessionID)
    }

    /// Run one cycle on demand, regardless of the timer or event threshold
    /// (NEURONKIT_SPEC § 12.6). The caller supplies both the cycle timestamp and the session id;
    /// the id is passed unchanged to the start and end audit markers.
    ///
    /// On-demand fires update `lastTickAt` (the timer baseline) so the next
    /// `pump` call measures cadence from this moment. This matches the
    /// spec's intent: an explicit trigger resets the autonomic schedule.
    @discardableResult
    public func triggerDreamingCycle(now: Date, sessionID: String) async throws -> DreamingCycleReport {
        let report = try await runCycle(now: now, sessionID: sessionID)
        lastTickAt = now
        return report
    }

    /// Drain co-recall windows and accumulate attempts before the decision gate.
    private func drainObservations(now: Date) async throws -> [DreamingDecision.Observation] {
        // ── Step 2: drain dreaming-queue windows and build co-recall pairs ─
        // Each window is the drawer-ID set from one DreamingItem (one recall
        // event that co-recalled ≥ 2 drawers). We enumerate every distinct
        // unordered pair within each window and bump `coRecallCounts` once
        // per pair per window — the bump accumulates across drain events so
        // the count reflects how often the estate has co-recalled the pair
        // since the daemon last ran. The drain is non-exclusive (no lease
        // held across calls); consumed jobs are replied Done inside the
        // adapter before the call returns, so they do not reappear.
        let windows = try await reader.drainDreamingWindow()
        // Track the set of distinct pairs seen across ALL windows this cycle
        // so we can build the Observation list for `decide()`. Use String
        // pairs (drawer IDs) because that is what coRecallCount() keys on.
        var distinctPairs: [(a: String, b: String)] = []
        var seenPairKeys: Set<String> = []
        for window in windows {
            // Enumerate all distinct unordered pairs in this window.
            // Inner-loop guard: skip windows with < 2 drawers (cannot form a pair).
            guard window.count >= 2 else { continue }
            for i in 0 ..< window.count {
                for j in (i + 1) ..< window.count {
                    let a = window[i]
                    let b = window[j]
                    // Bump the count for this drain event regardless of whether
                    // the pair is new this cycle — each window is one co-recall
                    // event, and each event is one increment per pair.
                    bumpCoRecall(a, b, at: now)
                    // Collect the pair for the decide() input list; deduplicate
                    // across windows so decide() sees each pair once per cycle.
                    let key = DreamingDecision.candidateKey(a, b)
                    if seenPairKeys.insert(key).inserted {
                        // Canonical order: DreamingDecision.candidateKey places
                        // the lexicographically-smaller endpoint first.
                        let (first, second) = a <= b ? (a, b) : (b, a)
                        distinctPairs.append((a: first, b: second))
                    }
                }
            }
        }

        // Build the Observation list for `decide()`. `attempts` is read from
        // `coRecallCounts` AFTER bumping so it reflects the cumulative count
        // across all drain events, not just this cycle's windows. `evidenceTargets`
        // for a pair is [endpointA, endpointB] — the co-recalled drawers are their
        // own evidence (the reward map is keyed by RowID, same values).
        return distinctPairs.map { pair in
            DreamingDecision.Observation(
                endpointA: pair.a,
                endpointB: pair.b,
                attempts: coRecallCount(pair.a, pair.b),
                evidenceTargets: [pair.a, pair.b]
            )
        }
    }

    // MARK: - The seven-step tick (NEURONKIT_SPEC § 12)

    private func runCycle(now: Date, sessionID: String) async throws -> DreamingCycleReport {
        // Emit cycle-start event. The ts is the caller-supplied `now` converted
        // to epoch seconds — deterministic; no clock called here. When monitoring
        // is off (the default), the autoclosure is never evaluated.
        // `neuronkit.dream.cycle` with status "start" marks the boundary where
        // the daemon begins reading the substrate (Activity view, GUI §4.4).
        // The caller owns the bracket identity. Preserve it verbatim at both
        // ends: start before step 1, end after the cycle's last write.
        await sink.dreamCycleWillStart(sessionID: sessionID, now: now)
        lastCoRecalledAt = DreamingPairLastSeen.stampingUnseen(lastCoRecalledAt, consolidated: consolidated, coRecallCounts: coRecallCounts, at: now)

        let cycleStartTs = now.timeIntervalSince1970
        Intellectus.report(.metric(
            name: "neuronkit.dream.cycle",
            value: 1.0,
            tags: ["status": "start", "cycle": "\(cycleCount + 1)"],
            ts: cycleStartTs
        ))

        let since = policy.remAlphaRewardWindowSince(now: now)
        let traces = try await reader.recentRecallTraces(since: since, now: now)
        var rewardByTarget: [RowID: Float] = [:]
        for trace in traces {
            let r = rewardSource.reward(for: trace)
            // Keep the strongest signal per target: a row used at least
            // once counts as used for reward purposes.
            rewardByTarget[trace.target] = max(rewardByTarget[trace.target] ?? 0, r)
        }

        // ── Post-step-1 prune: delete trace rows older than the retention
        // window so the table does not accumulate unboundedly. The retention
        // constant is in calendar days; the cutoff is derived from `now`
        // (never from Date()) per the deterministic-engine rule.
        //
        // recallTraceRetentionDays = 30: a month of reward signal is sufficient
        // for Bradley-Terry convergence; rows older than this are stale and
        // will never enter a future reward window. Discarded silently so a
        // storage fault does not abort the cycle.
        let recallTraceRetentionDays: Double = 30
        let pruneCutoff = now.addingTimeInterval(-recallTraceRetentionDays * 86400)
        _ = try? await sink.pruneRecallTraces(olderThan: pruneCutoff)

        let observations = try await drainObservations(now: now)

        // ── Step 5 (prep): existing Tunnel keys suppress duplicates.
        // Active dreamed tunnels suppress their pair; retired dreamed tunnels do
        // not, so the sink can revive the pair. Declared tunnels (not tombstoned,
        // not dreamed, retired or not) suppress their pair, so a declared pair is
        // never sent to the sink. ALPHA ignores proposal history: THETA's persisted
        // proposedKeys must not block creation or revival.
        let declaredKeys = try await reader.existingTunnels()
            .filter { $0.tombstonedAt == nil && !$0.isDreamed }
            .compactMap(Self.tunnelKey)
        let tunnelKeys = Set(try await reader.dreamedActiveTunnels().compactMap(Self.tunnelKey))
            .union(declaredKeys)

        // ── Steps 3–6: delegate every DECISION to the pure core ────────
        // The actor only gathers seam inputs and enacts the result; the
        // contrastive score, EWC++ blend, duplicate suppression, and
        // confidence-AND-attempts gate all live in `DreamingDecision` so
        // the math is conformance-gated. See DreamingDecision.swift.
        let outcome = DreamingDecision.decide(
            observations: observations,
            rewardByTarget: rewardByTarget,
            existingTunnelKeys: tunnelKeys,
            alreadyProposedKeys: [],
            consolidated: consolidated,
            minConfidence: policy.minConfidence,
            minAttempts: policy.minAttempts,
            minSuccessRate: policy.minSuccessRate
        )

        // Fold the core's decisions back into actor state and the substrate.
        // `updatedConsolidated` covers every observation considered (EWC++
        // retains scores that did not clear the gate); `emitted` is in the
        // observations' order, so dreamed pairs are sent deterministically.
        consolidated = outcome.updatedConsolidated
        let scores = outcome.scores
        let suppressedDuplicates = outcome.suppressedDuplicates
        let belowThreshold = outcome.belowThreshold

        let emitted: [ProposeFrame] = []
        let dreamedPairs = outcome.emitted.map {
            DreamTunnelPair(sourceDrawerID: $0.endpointA, targetDrawerID: $0.endpointB)
        }
        if !dreamedPairs.isEmpty {
            try await sink.writeDreamedTunnels(dreamedPairs, changedBy: Self.agentName, now: now)
        }

        // ── Step 7: write exactly one diary entry recording the cycle ───
        // Invariant: diary entries must stay COUNTS-ONLY — no drawer content
        // or drawer IDs may appear in `entry`. The `diary` table has no
        // sensitivity column, which is why entries carry counts only. The format-contract test
        // SensitivityInheritanceDiaryTests MIRRORS this format string —
        // when editing the entry text, update the mirror in the same commit.
        cycleCount += 1
        let entry = DiaryEntry(
            agentName: Self.agentName,
            entry: "dreaming cycle \(cycleCount): considered \(observations.count), "
                + "proposed \(emitted.count), suppressed \(suppressedDuplicates), "
                + "below-threshold \(belowThreshold)",
            topic: "dreaming-cycle",
            wing: Self.diaryWing,
            room: "diary",
            filedAt: now,
            embeddingModelID: ""
        )
        try await sink.recordCycleDiary(entry, now: now)

        // Emit cycle-complete event. `drawers_touched` is the number of
        // co-recall observations considered (the dreaming-queue windows the daemon
        // drained this cycle). `proposals` counts proposals actually filed;
        // `dreamed_tunnels` counts pairs sent to the sink, not storage outcomes.
        // All are metadata-only — no drawer content crosses the telemetry boundary.
        // `neuronkit.dream.cycle` with status "complete" closes the boundary
        // pair opened by the "start" event above (GUI §4.4 Activity: blue
        // recall-class lexicon, dreaming-daemon cycle).
        Intellectus.report(.metric(
            name: "neuronkit.dream.cycle",
            value: Double(emitted.count),
            tags: [
                "status": "complete",
                "cycle": "\(cycleCount)",
                "drawers_touched": "\(observations.count)",
                "proposals": "\(emitted.count)",
                "dreamed_tunnels": "\(dreamedPairs.count)",
            ],
            ts: now.timeIntervalSince1970
        ))

        // ── Auto-reindex step: trigger corpus basis retrain on vocab growth ─
        // Distributional embedding providers (RI / LSA) freeze
        // their vocabulary at training time. Terms ingested after the last
        // retrain are OOV and produce zero-vectors in the dense lane, silently
        // missing novel content. The growth probe reads the maintained VOCABULARY
        // anchor (counts table) and fires `probe.reindex(now:)`, a full basis
        // retrain through GLK's retrain-basis duty, when
        // the vocabulary has grown by `reindexVocabGrowthFraction` (or the
        // absolute `reindexVocabGrowthFloor`, whichever is larger) since the last
        // retrain. Vocabulary drift — not raw chunk count — is what degrades
        // dense recall, and the counts table makes the live vocabulary a cheap read.
        //
        // Idempotency / safety:
        //   • On the first cycle, `lastReindexVocab == -1` (sentinel). We read the
        //     live vocabulary and store it as the baseline WITHOUT firing a
        //     retrain — the corpus was just trained on first ingest, or opened
        //     from a persisted basis. Firing on the first cycle would
        //     unconditionally retrain on every daemon restart, which is wasteful.
        //   • After baseline is set, the gate fires when the vocabulary delta
        //     reaches the trigger. After a completed retrain, `lastReindexVocab`
        //     advances to the vocabulary read before it so the next window resets
        //     correctly; a degraded or skipped retrain leaves it unchanged.
        //   • Reindex failures are caught and reported as `auto_reindex_error`
        //     but do not abort the cycle — a stale basis is better than a broken dreaming daemon.
        //   • When no probe is injected (nil), this block is a no-op.
        if let probe = growthProbe {
            await maintainScopedBasis(probe: probe, now: now)
            do {
                let liveVocab = try await probe.vocabAnchor()
                if lastReindexVocab == -1 {
                    // First cycle: establish baseline. No retrain.
                    lastReindexVocab = liveVocab
                } else {
                    // Trigger = max(absolute floor, fraction × baseline). The floor
                    // dominates at small vocabularies (no thrashing); the fraction
                    // dominates at large ones (proportional drift tolerance).
                    let fractional = Int(
                        (Double(lastReindexVocab) * reindexVocabGrowthFraction).rounded(.up))
                    let trigger = max(reindexVocabGrowthFloor, fractional)
                    let delta = liveVocab - lastReindexVocab
                    if delta >= trigger {
                        // Vocabulary drift crossed the trigger — retrain so dense
                        // recall vocabulary stays current with ingested content.
                        Intellectus.report(.metric(
                            name: "neuronkit.dream.auto_reindex",
                            value: Double(delta),
                            tags: [
                                "cycle": "\(cycleCount)",
                                "live_vocab": "\(liveVocab)",
                                "since_last_reindex": "\(delta)",
                                "trigger": "\(trigger)",
                            ],
                            ts: now.timeIntervalSince1970
                        ))
                        let completed = try await probe.reindex(now: now)
                        // A DEGRADED retrain (a backstop was reached, the
                        // serving basis was kept) or a skipped one (no retrain
                        // job ran here, normally because another process holds
                        // the claim lease) must not advance the baseline
                        // — the drift that hit the backstop would otherwise be
                        // silently accepted as caught up, and the next window
                        // would measure growth from a basis that was never
                        // actually retrained. Advance only on a full retrain,
                        // to the vocabulary at retrain time, so the next window
                        // measures growth from this retrain.
                        if completed {
                            lastReindexVocab = liveVocab
                        } else {
                            Intellectus.report(.metric(
                                name: "neuronkit.dream.auto_reindex_degraded",
                                value: Double(delta),
                                tags: ["cycle": "\(cycleCount)", "live_vocab": "\(liveVocab)"],
                                ts: now.timeIntervalSince1970
                            ))
                        }
                        // ALPHA HNSW note: the daemon makes no HNSW seam call
                        // here. probe.reindex() drains the retrain-basis duty,
                        // whose `reindexCorpus` publishes the new basis through
                        // CorpusKit's `publishShadowRegistry(modelIDs:into:)`;
                        // CorpusKit's post-publish loop then calls
                        // `rebuildHNSWIndex(for:)` for each trainable model.
                        // Clearing the graph here would destroy that freshly
                        // rebuilt graph.
                    }
                }
            } catch {
                // Reindex failure (storage error, stale handle, etc.) is non-fatal.
                // Report the error so operators can investigate, but the cycle
                // continues — a stale basis degrades recall, it does not break the
                // daemon's proposal and diary functions.
                Intellectus.report(.metric(
                    name: "neuronkit.dream.auto_reindex_error",
                    value: 1.0,
                    tags: ["cycle": "\(cycleCount)", "error": "\(error)"],
                    ts: now.timeIntervalSince1970
                ))
            }
        }

        // ── Bandit reward observation and re-selection ───────────────────────
        // Reward is the mean recall-trace reward this cycle: high when callers
        // acted on the substrate state the trigger mode surfaced (used → 1.0),
        // low when the substrate returned rows no one acted on (unused → 0.0).
        // An empty reward window (no recall traces) gets a neutral 0.5 so the
        // arm is neither credited nor penalised.
        let cycleReward: Double
        if rewardByTarget.isEmpty {
            cycleReward = 0.5
        } else {
            let sum = rewardByTarget.values.reduce(0.0) { $0 + Double($1) }
            cycleReward = sum / Double(rewardByTarget.count)
        }
        bandit.observe(arm: triggerMode, reward: cycleReward)
        // Re-select the trigger mode for the next cycle. The seed is derived
        // from the cycle timestamp's bit pattern — deterministic for the same
        // `now`, the same pattern as SpreadingActivation's walk seed.
        let banditSeed = UInt64(bitPattern: EpochMillis.from(now))
        triggerMode = bandit.select(seed: banditSeed)
        try await policyStore.saveBandit(bandit)

        // Manifest-backed daemon state: persist the daemon's idempotency/cycle memory at the
        // end of the cycle so a restart resumes from here (no re-proposing, no re-consolidating,
        // no cycle-counter reset). All cycle mutations — cycleCount, consolidated,
        // proposedKeys, lastReindexVocab — are complete by this point; lastTickAt
        // was set by the calling pump path before runCycle. The state writer skips
        // the save when the state equals the last one saved. Default store impl is a
        // no-op, so in-memory/test daemons are unaffected.
        try await stateWriter.save(currentDaemonState())

        // `lastTickAt` is NOT updated here — the calling path (pump vs
        // pumpOnEvent) is responsible: the timer path sets `lastTickAt` so
        // the cadence tracks only timer fires; the event path leaves it
        // unchanged so event fires in `.hybrid` mode do not reset the
        // timer countdown. The two paths are fully independent.
        // Dream-cycle end bracket — same session id as the start marker above.
        await sink.dreamCycleDidEnd(sessionID: sessionID, now: now)

        return DreamingCycleReport(
            tickedAt: now,
            candidatesConsidered: observations.count,
            proposalsEmitted: emitted,
            dreamedTunnelPairs: dreamedPairs,
            suppressedDuplicates: suppressedDuplicates,
            belowThreshold: belowThreshold,
            candidateScores: scores,
            rewardByTarget: rewardByTarget,
            diaryEntry: entry
        )
    }

    // MARK: - REM dispatch table — due-checks

    /// True iff the REM-THETA daily-consolidation cycle is due at `now`.
    ///
    /// Due when `now >= lastThetaRunAt + 24 h`, OR when THETA has never run
    /// (nil → overdue on first invocation, which is the correct cold-start
    /// behaviour — a fresh estate with recall_trace data should consolidate
    /// immediately).
    public func thetaDue(now: Date) -> Bool {
        guard let last = lastThetaRunAt else { return true }
        // THETA cadence: 86 400 s (24 h), the default.
        return now.timeIntervalSince(last) >= Self.thetaCadenceSecs
    }

    /// True iff the REM-BETA weekly-prune cycle is due at `now`.
    ///
    /// Due when `now >= lastBetaRunAt + 7 d`, or when BETA has never run
    /// (nil → overdue on first invocation).
    public func betaDue(now: Date) -> Bool {
        guard let last = lastBetaRunAt else { return true }
        return now.timeIntervalSince(last) >= Self.betaCadenceSecs
    }

    /// True iff the REM-OMEGA biweekly-retire cycle is due at `now`.
    ///
    /// Due when `now >= lastOmegaRunAt + 14 d`, or when OMEGA has never run
    /// (nil → overdue on first invocation).
    public func omegaDue(now: Date) -> Bool {
        guard let last = lastOmegaRunAt else { return true }
        return now.timeIntervalSince(last) >= Self.omegaCadenceSecs
    }

    /// Scoped LSA is independent of the estate RI drift gate. A stable total
    /// vocabulary must not hide one wing's missing basis or revoked members.
    private func maintainScopedBasis(probe: any CorpusGrowthProbe, now: Date) async {
        do {
            let completed = try await probe.maintainScopedBasis(now: now)
            if !completed {
                Intellectus.report(.metric(
                    name: "neuronkit.dream.scoped_basis_degraded",
                    value: 1.0, tags: ["cycle": "\(cycleCount)"],
                    ts: now.timeIntervalSince1970
                ))
            }
        } catch {
            Intellectus.report(.metric(
                name: "neuronkit.dream.scoped_basis_error",
                value: 1.0, tags: ["cycle": "\(cycleCount)", "error": "\(error)"],
                ts: now.timeIntervalSince1970
            ))
        }
    }

    // MARK: - THETA-gate basis-retrain helper

    /// Fire the THETA basis-retrain hook when the drift gate warrants it,
    /// catching any error and reporting it as `theta_retrain_error`.
    ///
    /// Called at both exit paths of `runThetaCycle` so the duty fires at most
    /// once per THETA gate invocation. Failures are non-fatal: a stale basis
    /// degrades dense recall but does not break the daemon's proposal and diary
    /// functions.
    ///
    /// **Drift gate behaviour (when `growthProbe` is wired):**
    ///   - `lastReindexVocab == -1` (first ever cycle): fire immediately.
    ///     THETA acts as a backstop for a dormant ALPHA path on a fresh estate.
    ///   - Subsequent cycles: fire only when vocabulary has grown by at least
    ///     `max(reindexVocabGrowthFloor, ceil(fraction × baseline))` terms
    ///     since the last retrain — the same gate ALPHA's growth probe uses.
    ///   - After a successful retrain: `lastReindexVocab` advances so ALPHA's
    ///     next delta window starts from the post-retrain baseline. The caller
    ///     persists the updated baseline through the state writer after
    ///     `fireTheta` returns.
    ///   - Probe error: fire unconditionally (safe fallback, same as nil-probe path).
    ///
    /// **Without `growthProbe` (nil):** fire unconditionally on every THETA
    /// invocation — correct for LocusOnly estates and tests that do not wire
    /// a Corpus.
    ///
    /// - Parameters:
    ///   - retrainHook: the wired hook, or nil if duty is disabled.
    ///   - now: deterministic timestamp forwarded to `retrain(now:)`.
    private func fireTheta(
        retrainHook: (any ThetaBasisRetrainHook)?,
        now: Date
    ) async {
        if let probe = growthProbe {
            await maintainScopedBasis(probe: probe, now: now)
        }
        guard let hook = retrainHook else { return }

        // Drift gate: when a corpus growth probe is wired, apply the same
        // vocabulary-growth threshold the ALPHA auto-reindex step uses.
        // THETA is a backstop for a failing dreaming daemon, not a second
        // unconditional trigger — if ALPHA has been running correctly the
        // drift delta will be under the threshold and THETA skips the retrain.
        var vocabAtCheckTime: Int? = nil
        if let probe = growthProbe {
            do {
                let liveVocab = try await probe.vocabAnchor()
                if lastReindexVocab != -1 {
                    // Not the first-ever retrain: apply drift gate.
                    let fractional = Int(
                        (Double(lastReindexVocab) * reindexVocabGrowthFraction).rounded(.up))
                    let trigger = max(reindexVocabGrowthFloor, fractional)
                    let delta = liveVocab - lastReindexVocab
                    if delta < trigger {
                        // Drift below threshold — ALPHA is keeping the basis
                        // current; THETA defers this cycle.
                        Intellectus.report(.metric(
                            name: "neuronkit.dream.theta_retrain_skipped",
                            value: Double(delta),
                            tags: [
                                "cycle": "\(cycleCount)",
                                "live_vocab": "\(liveVocab)",
                                "delta": "\(delta)",
                                "trigger": "\(trigger)",
                            ],
                            ts: now.timeIntervalSince1970
                        ))
                        return
                    }
                }
                // Retrain is warranted (first cycle OR drift ≥ trigger).
                // Record the current vocab to advance lastReindexVocab on success.
                vocabAtCheckTime = liveVocab
            } catch {
                // Probe error: fire unconditionally (safe fallback — a probe
                // error cannot silently skip a needed retrain).
            }
        }

        do {
            let completed = try await hook.retrain(now: now)
            // Advance the shared vocabulary baseline after a successful THETA
            // retrain so ALPHA's next delta window starts from this retrain point.
            // Without a probe (vocabAtCheckTime == nil), lastReindexVocab is
            // managed exclusively by ALPHA and must not be touched here.
            // A `completed == false` retrain (DEGRADED: a backstop was
            // reached and the serving basis was kept; or no retrain job ran
            // here, normally because another process holds the claim lease)
            // must not advance the baseline either, for the same reason as
            // the ALPHA gate above:
            // the drift that hit the backstop must still be there on the next
            // cycle, not silently accepted as caught up.
            if completed, let lv = vocabAtCheckTime {
                lastReindexVocab = lv
            }
            Intellectus.report(.metric(
                name: completed ? "neuronkit.dream.theta_retrain" : "neuronkit.dream.theta_retrain_degraded",
                value: 1.0,
                tags: ["status": completed ? "ok" : "degraded", "cycle": "\(cycleCount)"],
                ts: now.timeIntervalSince1970
            ))
        } catch {
            // Report the error so operators can investigate, but the cycle
            // continues — a stale basis degrades recall, it does not break the
            // daemon's proposal and diary functions.
            Intellectus.report(.metric(
                name: "neuronkit.dream.theta_retrain_error",
                value: 1.0,
                tags: ["cycle": "\(cycleCount)", "error": "\(error)"],
                ts: now.timeIntervalSince1970
            ))
        }
    }

    // MARK: - REM-THETA cycle

    /// Daily bounded consolidation sweep (NEURONKIT_SPEC § 12.6 THETA row).
    ///
    /// Window: the last 24 h of `recall_trace`, bounded by the recalled set²
    /// (never estate shape). The cycle:
    ///
    /// 1. Reads `recentRecallTraces(since: now-24h, now: now)` — the same
    ///    seam ALPHA uses for its reward window, but with the THETA window.
    /// 2. Collects the set of drawer IDs that appear as `used` targets in the
    ///    window (the "recalled set"). Items that are not used carry no
    ///    co-recall signal; pairs are formed only from used drawers.
    /// 3. Builds reward by target from ALL traces in the window (used → 1.0,
    ///    unused → 0.0) — the same `RewardSource` logic as ALPHA, but over
    ///    the full 24 h instead of the 300 s ALPHA window.
    /// 4. Enumerates all distinct co-recall pairs within the used-drawer set
    ///    and bumps `coRecallCounts` once per pair — the "attempts" bump that
    ///    THETA contributes across the day's events (cross-event accumulation).
    /// 5. Calls `DreamingDecision.decide` with the 24 h reward map + the
    ///    bumped co-recall counts — the same decide math as ALPHA (§ 12.5
    ///    unchanged). EWC++ decay is applied by `decide` via `consolidated`.
    /// 6. Emits proposals + updates `consolidated` (propose + adjust, per
    ///    the § 12.6 THETA "Tunnel writes" column).
    /// 7. Records one diary entry and persists daemon state.
    ///
    /// Determinism: `now` is injected by the caller (never `Date()` here).
    /// Bounded by recalled-set²: the largest possible THETA observation set
    /// is |used_drawers|² / 2 — NEVER |all_drawers|² (no estate scan).
    ///
    /// - Returns: the cycle report, or nil if there were no used traces in the
    ///   24 h window (nothing to consolidate — consistent with ALPHA's behaviour
    ///   on an empty queue).
    @discardableResult
    public func runThetaCycle(now: Date) async throws -> DreamingCycleReport? {
        lastCoRecalledAt = DreamingPairLastSeen.stampingUnseen(lastCoRecalledAt, consolidated: consolidated, coRecallCounts: coRecallCounts, at: now)
        let windowSecs = Self.thetaCadenceSecs
        let since = now.addingTimeInterval(-windowSecs)

        // Step 1: read the 24 h recall_trace window.
        let traces = try await reader.recentRecallTraces(since: since, now: now)

        // Step 2: build reward by target (used → 1.0, unused → 0.0).
        var rewardByTarget: [RowID: Float] = [:]
        for trace in traces {
            // Keep the strongest signal per target across the full window.
            // `RecallTraceRewardSource` maps used → 1.0, unused → 0.0; replicate
            // inline to avoid constructing a source instance mid-cycle.
            let r: Float = trace.used ? 1.0 : 0.0
            rewardByTarget[trace.target] = max(rewardByTarget[trace.target] ?? 0, r)
        }

        // Collect the used-drawer set: only drawers with a `used` trace in the
        // window are eligible for co-recall pairing. An unused drawer carries
        // no co-recall signal; it may appear in reward_by_target (with 0.0) but
        // it is excluded from pair generation so the observation set stays
        // bounded by the recalled set, not the window set.
        let usedDrawers = traces.filter { $0.used }.map(\.target)
        // Deduplicate while preserving canonical (sorted) order so the observation
        // list is deterministic across two calls on the same `now`.
        // Cap at THETA_USED_DRAWER_CAP to bound pair-enumeration cost: an
        // uncapped N-drawer set produces N×(N-1)/2 pairs. At the cap of 200
        // the worst case is 19 900 pairs — comparable to a busy ALPHA cycle
        // and well within memory budget. Drawers beyond the cap are sorted
        // away deterministically (sorted → first 200 lexicographically).
        let usedSetFull = Array(Set(usedDrawers)).sorted()
        let usedSet = Array(usedSetFull.prefix(Self.thetaUsedDrawerCap))

        // Nothing to consolidate if no drawers were used in the window.
        guard usedSet.count >= 2 else {
            // Advance last-run timestamp even on a no-op so the next cadence
            // gate measures from this run (avoids a burst of empty theta cycles
            // on a low-recall estate).
            lastThetaRunAt = now
            try await stateWriter.save(currentDaemonState())
            // Daily basis retrain fires on every THETA gate invocation, including
            // the no-data early-return path. A stale basis degrades dense recall
            // regardless of whether THETA had anything to consolidate today.
            await fireTheta(retrainHook: thetaRetrainHook, now: now)
            // Second persist: capture the updated lastReindexVocab baseline that
            // fireTheta may have advanced above. The first save (before fireTheta)
            // locks in lastThetaRunAt; this save locks in the retrain baseline so
            // a restart loads the post-retrain value rather than the stale
            // pre-retrain one — which on an estate where only THETA has ever
            // retrained is still the -1 sentinel, and the sentinel makes
            // fireTheta retrain unconditionally on every restart.
            // fireTheta catches all errors internally, so this point is always
            // reachable. When fireTheta left the state unchanged, the state
            // writer skips this save as equal to the first.
            try await stateWriter.save(currentDaemonState())
            return nil
        }

        // Step 3 & 4: enumerate all distinct co-recall pairs over the used set,
        // bump coRecallCounts once per pair. THETA bumps represent the day's
        // cross-event co-recall accumulation (the window is one logical "event").
        var distinctPairs: [(a: String, b: String)] = []
        var seenPairKeys: Set<String> = []
        for i in 0 ..< usedSet.count {
            for j in (i + 1) ..< usedSet.count {
                let a = usedSet[i]
                let b = usedSet[j]
                bumpCoRecall(a, b, at: now)
                let key = DreamingDecision.candidateKey(a, b)
                if seenPairKeys.insert(key).inserted {
                    distinctPairs.append((a: a, b: b))
                }
            }
        }

        // Build the Observation list for decide(). `attempts` is read AFTER
        // bumping so the count reflects the cumulative co-recall history
        // including the bump THETA just applied.
        let observations: [DreamingDecision.Observation] = distinctPairs.map { pair in
            DreamingDecision.Observation(
                endpointA: pair.a,
                endpointB: pair.b,
                attempts: coRecallCount(pair.a, pair.b),
                evidenceTargets: [pair.a, pair.b]
            )
        }

        // Step 5 (prep): THETA suppresses active dreamed and active declared
        // pairs (declared rows from `existingTunnels()` that are not tombstoned,
        // not dreamed, not retired, in the `.active` lifecycle and have both
        // drawer endpoints). Retired, non-active and tombstoned tunnels
        // do not suppress, so the association can re-form when evidence
        // warrants it.
        let activeDeclaredKeys = try await reader.existingTunnels()
            .filter { $0.tombstonedAt == nil && !$0.isDreamed && !$0.isRetired && $0.lifecycle == .active }
            .compactMap(Self.tunnelKey)
        let tunnelKeys = Set(try await reader.dreamedActiveTunnels().compactMap(Self.tunnelKey))
            .union(activeDeclaredKeys)
        // A proposed pair that now has an active tunnel leaves proposedKeys;
        // `decide` still suppresses it through `tunnelKeys`, and once that
        // tunnel is gone the pair can be proposed again.
        proposedKeys = ThetaProposedKeysSettlement.remainingKeys(
            proposed: proposedKeys, activeTunnelKeys: tunnelKeys)

        // Step 5: delegate decide to the portable core (§ 12.5 math unchanged).
        // EWC++ decay is applied by `decide` via the `consolidated` map —
        // the same `max(raw, consolidated[key] · ewcRetention)` blend as ALPHA.
        let outcome = DreamingDecision.decide(
            observations: observations,
            rewardByTarget: rewardByTarget,
            existingTunnelKeys: tunnelKeys,
            alreadyProposedKeys: proposedKeys,
            consolidated: consolidated,
            minConfidence: policy.minConfidence,
            minAttempts: policy.minAttempts,
            minSuccessRate: policy.minSuccessRate
        )

        // Step 6: fold consolidation + emit proposals ("propose + adjust").
        consolidated = outcome.updatedConsolidated
        let scores = outcome.scores
        let suppressedDuplicates = outcome.suppressedDuplicates
        let belowThreshold = outcome.belowThreshold

        var emitted: [ProposeFrame] = []
        for candidate in outcome.emitted {
            let frame = ProposeFrame(
                target: candidate.endpointA,
                kind: .miningPattern,
                justification:
                    "theta: cross-event consolidation \(candidate.endpointA)↔\(candidate.endpointB) "
                    + "(attempts \(candidate.attempts), confidence \(candidate.confidence))"
            )
            try await sink.propose(frame, now: now)
            proposedKeys.insert(candidate.key)
            emitted.append(frame)
        }

        // Step 7: write one diary entry for this THETA cycle.
        // Invariant: diary entries must stay COUNTS-ONLY — no drawer content
        // or drawer IDs may appear in `entry`. The `diary` table has no
        // sensitivity column, which is why entries carry counts only. The format-contract test
        // SensitivityInheritanceDiaryTests MIRRORS this format string —
        // when editing the entry text, update the mirror in the same commit.
        cycleCount += 1
        let entry = DiaryEntry(
            agentName: Self.agentName,
            entry: "theta cycle \(cycleCount): window 24h, "
                + "used-set \(usedSet.count), pairs \(observations.count), "
                + "proposed \(emitted.count), suppressed \(suppressedDuplicates), "
                + "below-threshold \(belowThreshold)",
            topic: "dreaming-theta",
            wing: Self.diaryWing,
            room: "diary",
            filedAt: now,
            embeddingModelID: ""
        )
        try await sink.recordCycleDiary(entry, now: now)

        // Advance the THETA last-run timestamp and persist daemon state.
        lastThetaRunAt = now
        try await stateWriter.save(currentDaemonState())

        // Daily basis retrain: fire after the diary write and timestamp advance
        // so a retrain failure cannot interfere with the consolidation result
        // or the cycle's persistence step. Failure is reported as a metric, not thrown.
        await fireTheta(retrainHook: thetaRetrainHook, now: now)
        // Second persist: capture the updated lastReindexVocab baseline that
        // fireTheta may have advanced above. The first save (before fireTheta)
        // locks in lastThetaRunAt and the consolidation result; this save locks
        // in the retrain baseline so a restart loads the post-retrain value
        // rather than the stale pre-retrain one — which on an estate where only
        // THETA has ever retrained is still the -1 sentinel, and the sentinel
        // makes fireTheta retrain unconditionally on every restart.
        // fireTheta catches all errors internally, so this point is always
        // reachable. When fireTheta left the state unchanged, the state writer
        // skips this save as equal to the first.
        try await stateWriter.save(currentDaemonState())

        return DreamingCycleReport(
            tickedAt: now,
            candidatesConsidered: observations.count,
            proposalsEmitted: emitted,
            dreamedTunnelPairs: [],
            suppressedDuplicates: suppressedDuplicates,
            belowThreshold: belowThreshold,
            candidateScores: scores,
            rewardByTarget: rewardByTarget,
            diaryEntry: entry
        )
    }

    // MARK: - REM-BETA cycle

    /// Confidence floor — a `consolidated` entry strictly below this value
    /// is pruned by REM-BETA. An entry below `betaPruneFloor` has decayed to
    /// a value where even repeated `ewcRetention` applications can never
    /// drive it above any reasonable `minConfidence` gate (default 0.7).
    /// At 0.01 × 0.9 (one more THETA decay) = 0.009 — orders of magnitude
    /// below every supported gate value. Any entry at this level is
    /// effectively zero for decision purposes and wastes space in the
    /// consolidated map forever without fresh evidence.
    ///
    /// Chosen as an absolute constant (not policy-derived) so BETA's GC
    /// boundary is stable across policy changes — if `minConfidence` is
    /// raised from 0.7 to 0.9, the pruned set should widen at that point
    /// via THETA decay, not retroactively by BETA reading a new policy value.
    public static let betaPruneFloor: Float = 0.01

    /// REM-BETA (weekly prune/GC) — recall-driven dreaming
    ///
    /// Memory-only GC that keeps the in-memory dreaming stores bounded by
    /// recall activity. Mutates only `consolidated`, `coRecallCounts` and
    /// `lastCoRecalledAt`, then persists the shrunken state through the state
    /// writer, which skips the save when nothing changed. Makes no tunnel
    /// writes and does not touch recall_trace, the dreaming queue, or any
    /// estate row: the "Tunnel writes: none" column of the § 12.6 BETA row.
    ///
    /// ## Prune rules, in order
    ///
    /// 1. **Stamp:** a pair in `consolidated` or `coRecallCounts` with no
    ///    last co-recall time gets `now`, so a pair restored from older state
    ///    is never dropped by the BETA that first sees it.
    /// 2. **Age (S-623):** drop a pair from all three maps when it was last
    ///    co-recalled strictly more than `policy.betaPruneWindowSeconds`
    ///    before `now`, unless it is confident: `consolidated` at least
    ///    `policy.minConfidence` and `coRecallCounts` at least
    ///    `policy.minAttempts`. Without this rule a pair co-recalled once and
    ///    never emitted would stay in both maps forever.
    /// 3. **Floor:** drop `consolidated` keys below `betaPruneFloor` (0.01).
    ///    `0.01 × ewcRetention (0.9) = 0.009` cannot influence any future
    ///    `decide()` outcome without fresh raw evidence, and fresh evidence
    ///    re-inserts the pair at full raw strength.
    /// 4. **Orphan:** drop `coRecallCounts` keys no longer in `consolidated`.
    ///    A count with no live confidence would apply the `minAttempts` gate
    ///    from recall activity the EWC confidence store no longer supports.
    /// 5. **Times:** drop `lastCoRecalledAt` keys in neither map.
    ///
    /// Determinism: `now` is injected by the caller; no `Date()` inside.
    @discardableResult
    public func runBetaCycle(now: Date) async throws -> DreamingCycleReport? {
        lastCoRecalledAt = DreamingPairLastSeen.stampingUnseen(lastCoRecalledAt, consolidated: consolidated, coRecallCounts: coRecallCounts, at: now)
        let aged = DreamingPairLastSeen.keysToPrune(
            consolidated: consolidated,
            coRecallCounts: coRecallCounts,
            lastSeen: lastCoRecalledAt,
            now: now,
            window: policy.betaPruneWindowSeconds,
            minConfidence: policy.minConfidence,
            minAttempts: policy.minAttempts
        )
        consolidated = consolidated.filter { !aged.contains($0.key) && !($0.value < Self.betaPruneFloor) }
        coRecallCounts = coRecallCounts.filter { consolidated[$0.key] != nil }
        lastCoRecalledAt = lastCoRecalledAt.filter { consolidated[$0.key] != nil || coRecallCounts[$0.key] != nil }

        // Persisting here (not just advancing the timestamp) is what makes
        // the GC durable: the shrunken maps survive a daemon restart via the
        // manifest-backed daemon state path.
        lastBetaRunAt = now
        try await stateWriter.save(currentDaemonState())

        // BETA returns nil: it produces no proposals and writes no diary
        // entry (the § 12.6 "Tunnel writes: none" column). The pruning emits
        // no telemetry; wired HNSW duties below report compaction and
        // reclamation success or failure through Intellectus.

        // BETA duties on the maintenance seam. Duty 1: compact tombstones
        // accumulated in the float-index graph since the last BETA or THETA
        // cycle. Items updated or deleted between runs
        // leave tombstone slots that waste memory and slightly degrade graph
        // quality (dead edges still occupy neighbour lists). Failure is non-fatal.
        if let m = hnswMaintenance {
            do {
                try await m.compactFloatIndexTombstones(now: now)
                Intellectus.report(.metric(
                    name: "neuronkit.dream.hnsw_compact",
                    value: 1.0,
                    tags: ["status": "ok", "cycle": "\(cycleCount)"],
                    ts: now.timeIntervalSince1970
                ))
            } catch {
                Intellectus.report(.metric(
                    name: "neuronkit.dream.hnsw_compact_error",
                    value: 1.0,
                    tags: ["cycle": "\(cycleCount)", "error": "\(error)"],
                    ts: now.timeIntervalSince1970
                ))
            }

            // BETA HNSW duty 2: reclaim superseded-generation vector rows left
            // 'pending-reclaim' after a shadow swap publish. Deletes vectors +
            // hnsw_graph rows whose generation is neither the serving generation
            // nor an active shadow build, then clears 'pending-reclaim' registry
            // state. Idempotent and resumable — re-running after a kill finishes
            // without error and changes no query result. Failure is non-fatal;
            // reclamation will be retried on the next BETA cycle.
            do {
                try await m.reclaimSupersededGenerations(now: now)
                Intellectus.report(.metric(
                    name: "neuronkit.dream.hnsw_reclaim",
                    value: 1.0,
                    tags: ["status": "ok", "cycle": "\(cycleCount)"],
                    ts: now.timeIntervalSince1970
                ))
            } catch {
                Intellectus.report(.metric(
                    name: "neuronkit.dream.hnsw_reclaim_error",
                    value: 1.0,
                    tags: ["cycle": "\(cycleCount)", "error": "\(error)"],
                    ts: now.timeIntervalSince1970
                ))
            }
        }

        return nil
    }

    // MARK: - REM-OMEGA cycle

    /// REM-OMEGA (biweekly retire) — recall-driven dreaming
    ///
    /// Retires dreamed tunnels that have not been reinforced by co-recall
    /// within the 14-day OMEGA window. The retire predicate is:
    ///
    ///   `isDreamed AND NOT reinforced`
    ///
    /// where "reinforced" means BOTH tunnel endpoints (`sourceDrawerId`,
    /// `targetDrawerId`) appear in at least one recall-trace row in the
    /// `[now − omegaCadenceSecs, now]` window.  Tunnels with a `used` or
    /// `unused` trace for each endpoint satisfy reinforcement; a tunnel
    /// with neither endpoint touched is unreinforced and is retired.
    ///
    /// §12.8 guard: declared tunnels (`isDreamed == false`) are NEVER
    /// retired.  `dreamedActiveTunnels()` on the reader seam enforces this
    /// at the source — it returns only tunnels where `isDreamed == true` —
    /// so the body never even sees declared tunnels.
    ///
    /// Retirement is reversible. REM-ALPHA routes candidates passing the §12.5
    /// gate to the GeniusLocusKit dream sink through `writeDreamedTunnels`.
    /// For a retired dreamed pair, the sink revives the tunnel under the same id,
    /// clearing retired bit 13 through LocusKit's `unretireTunnelAudited`,
    /// with no new row and no `associate` step. A declared tunnel is never
    /// touched. The retired tunnel remains in `allTunnels()` for full audit history.
    ///
    /// After retirement, the recall-trace table is pruned of rows older than
    /// `windowStart` (= `now − omegaCadenceSecs`), preserving rows still
    /// within the OMEGA reinforcement window for the next run.
    ///
    /// Determinism: `now` is injected by the caller; no `Date()` inside.
    ///
    /// - Parameter now: The deterministic clock value for this cycle.
    /// - Returns: A `DreamingCycleReport` summarising the retire run, or
    ///   `nil` if there are no dreamed active tunnels to evaluate.
    @discardableResult
    public func runOmegaCycle(now: Date) async throws -> DreamingCycleReport? {
        // ── Step 1: fetch dreamed active tunnels (§12.8 guard baked in) ──────
        // `dreamedActiveTunnels()` returns only tunnels where
        // `isDreamed == true` AND `isRetired == false`.  Declared tunnels
        // (isDreamed == false) are excluded at the source.
        let candidates = try await reader.dreamedActiveTunnels()

        // No dreamed-active tunnels → advance cadence and exit.
        // This is the common case on LocusOnly or newly-seeded estates.
        guard !candidates.isEmpty else {
            lastOmegaRunAt = now
            try await stateWriter.save(currentDaemonState())
            return nil
        }

        // ── Step 2: build the reinforcement set from the OMEGA window ─────────
        // Fetch every recall-trace row whose `recalledAt` falls in
        // `[now − omegaCadenceSecs, now]`.  Both `used` and `unused` traces
        // count for reinforcement: an endpoint that appeared in any recall
        // during the window — whether the user opened it or not — shows the
        // context is still active.  Reinforcement does not require a reward;
        // it requires presence.
        let windowStart = Date(timeIntervalSince1970: now.timeIntervalSince1970 - Self.omegaCadenceSecs)
        let traces = try await reader.recentRecallTraces(since: windowStart, now: now)

        // Collapse traces to a flat set of drawer IDs.  A drawer ID that
        // appears in ANY trace (used or unused) during the window is
        // "reinforced" for OMEGA purposes.
        let reinforcedDrawers: Set<String> = Set(traces.map { $0.target })

        // ── Step 3: classify and retire ───────────────────────────────────────
        // For each candidate tunnel, test whether BOTH endpoints are
        // reinforced.  If either endpoint is absent from the window, the
        // tunnel is unreinforced and is retired.
        var retiredCount = 0
        for tunnel in candidates {
            // Tunnel endpoints are Optional (room-level tunnels have no drawer IDs).
            // OMEGA only operates on drawer-pair tunnels; room-level dreamed tunnels
            // (both or either endpoint nil) are skipped — `dreamedActiveTunnels()` in
            // production returns only drawer-pair tunnels, but the guard is defensive.
            guard let sourceId = tunnel.sourceDrawerId,
                  let targetId = tunnel.targetDrawerId else {
                continue
            }
            let sourceReinforced = reinforcedDrawers.contains(sourceId)
            let targetReinforced = reinforcedDrawers.contains(targetId)
            guard sourceReinforced && targetReinforced else {
                // Retire: flip bit 13.  `retireTunnel` delegates through the
                // DreamingProposalSink seam → GLK → Estate → DrawerStore (B-1
                // compliant).  The "dreaming-daemon" changedBy tag lets audit
                // logs distinguish OMEGA retirements from manual ones.
                try await sink.retireTunnel(
                    id: tunnel.id,
                    changedBy: Self.agentName,
                    now: now
                )
                retiredCount += 1
                continue
            }
        }

        // ── Step 4: prune recall-trace table ─────────────────────────────────
        // Remove rows older than `windowStart` to keep the recall_trace
        // table bounded.  The cutoff mirrors ALPHA's prune-after-sweep
        // pattern (pass `windowStart` as cutoff so rows in the OMEGA window
        // are preserved for the next run's reinforcement check).
        _ = try await sink.pruneRecallTraces(olderThan: windowStart)

        // ── Step 5: write diary entry ─────────────────────────────────────────
        // Invariant: diary entries must stay COUNTS-ONLY — no drawer content
        // or drawer IDs may appear in `entry`. The `diary` table has no
        // sensitivity column, which is why entries carry counts only. The format-contract test
        // SensitivityInheritanceDiaryTests MIRRORS this format string —
        // when editing the entry text, update the mirror in the same commit.
        cycleCount += 1
        let entry = DiaryEntry(
            agentName: Self.agentName,
            entry: "omega cycle \(cycleCount): window 14d, "
                + "dreamed-active \(candidates.count), reinforced \(candidates.count - retiredCount), "
                + "retired \(retiredCount), recall-traces \(traces.count)",
            topic: "dreaming-omega",
            wing: Self.diaryWing,
            room: "diary",
            filedAt: now,
            embeddingModelID: ""
        )
        try await sink.recordCycleDiary(entry, now: now)

        // ── Step 6: advance last-run timestamp and persist ────────────────────
        lastOmegaRunAt = now
        try await stateWriter.save(currentDaemonState())

        // ── Step 7: build report ──────────────────────────────────────────────
        // OMEGA has no candidates-considered / proposals-emitted / scores in
        // the ALPHA/THETA sense.  Map the retire counts onto the report fields:
        //   candidatesConsidered = dreamed-active tunnels evaluated
        //   proposalsEmitted     = [] (OMEGA emits no proposals; see §12.6)
        //   suppressedDuplicates = reinforced tunnels (kept, not retired)
        //   belowThreshold       = 0 (no threshold gate in OMEGA)
        //   candidateScores      = [:] (no scoring in OMEGA)
        //   rewardByTarget       = [:] (OMEGA does not use the reward model)
        return DreamingCycleReport(
            tickedAt: now,
            candidatesConsidered: candidates.count,
            proposalsEmitted: [],
            dreamedTunnelPairs: [],
            suppressedDuplicates: candidates.count - retiredCount,
            belowThreshold: 0,
            candidateScores: [:],
            rewardByTarget: [:],
            diaryEntry: entry
        )
    }

    // MARK: - Unified dispatch

    /// Run one entry from the REM dispatch table. `sessionID` brackets ALPHA;
    /// THETA, BETA and OMEGA do not use the id.
    ///
    /// A single-entry dispatcher over the REM table. The resident governor's
    /// `tick()` and the dream_runner's one-shot loop each drive the cycles
    /// through their own gated paths, so this method has no production caller
    /// today; it is exercised by `DreamingThetaTests` and `DreamingBetaTests`.
    /// The Rust twin is `DreamingDaemon::run_cycle_for_kind`
    /// (`rust/src/dreaming_cycle/dreaming_daemon_impl.rs`). Returns the cycle report if the cycle
    /// ran (it may return nil for ALPHA — `pump`'s own gate did not fire — or
    /// THETA — no used traces in window). THETA, BETA and OMEGA are not
    /// due-checked here: callers gate those via `thetaDue`, `betaDue` or
    /// `omegaDue`. ALPHA goes through `pump`, which applies its own gates
    /// (inactive in `.event` mode, and `tickIntervalMs` since the last timer
    /// fire); `timerDue` mirrors them for callers that want to skip the call.
    @discardableResult
    public func runCycleForKind(_ kind: RemCycleKind, now: Date, sessionID: String) async throws -> DreamingCycleReport? {
        switch kind {
        case .alpha:
            // ALPHA: run the timer pump. `pump` applies its own trigger-mode and
            // tickIntervalMs gates, returns nil when they do not fire, and
            // otherwise updates lastTickAt and runs the cycle.
            return try await pump(now: now, sessionID: sessionID)
        case .theta:
            return try await runThetaCycle(now: now)
        case .beta:
            return try await runBetaCycle(now: now)
        case .omega:
            return try await runOmegaCycle(now: now)
        }
    }

    // MARK: - Exposed for testing (last-run timestamps)

    /// The last-run timestamp for the given periodic cycle, or nil.
    /// Exposed for the persistence round-trip tests: last-run advances,
    /// persisted, restores correctly.
    public func lastRunAt(for kind: RemCycleKind) -> Date? {
        switch kind {
        case .alpha: return lastTickAt
        case .theta: return lastThetaRunAt
        case .beta: return lastBetaRunAt
        case .omega: return lastOmegaRunAt
        }
    }
}
