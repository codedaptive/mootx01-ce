// MaintenanceDaemon.swift
// Over 150 lines: the actor's methods read and write its private stored state, so they stay in the actor's file (S-551 item 4).
//
// The maintenance daemon (NEURONKIT_SPEC § 5 B-4a). An always-on autonomic
// process that scans substrate state for health violations and PROPOSES
// remediation, never remediating directly. It sits alongside the
// dreaming daemon (NEURONKIT_SPEC § 12) as a second background `actor` and is built on
// the exact same seam architecture: injected reader / sink / policy-store
// seams, actor-isolated mutable state, an injectable clock (`now` passed
// in, never read from the system clock), and idempotent proposal emission
// across cycles.
//
// ── What one cycle does (§ 4 I-3, § 5 B-4a) ──────────────────────────
//   0. Audit-chain monitor: re-verify the unified audit log on its own
//      cadence via the live `AuditChainVerifier`; on a break, propose an
//      audit-integrity remediation.
//   1. Forbidden-combination scan (invariant I-3): every live Cluster-A
//      drawer in the estate that is secret AND public is proposed as a
//      discipline violation.
//   2. Decay-candidate scan.
//   3. Tombstone/expunge-candidate scan.
//   4. byReference-validity scan.
//   5. Write exactly one cycle diary entry.
//
// ── Why this daemon talks to seams, not to GLK verbs ─────────────────
// B-1: NeuronKit never executes SQL and never calls LocusKit / SynapseKit
// / CorpusKit directly. Even with `propose` live (Brain layer),
// no estate verb reads drawers, reads a `UnifiedAuditLog`,
// or writes a `DiaryEntry`. So the daemon depends on the NeuronKit-owned
// seams in `MaintenanceSeams.swift`. It references
// substrate VALUE types and calls the pure `AuditChainVerifier.verify`,
// but calls no substrate method, so B-1 holds structurally. NeuronKit
// owns the scheduling and the proposal; GeniusLocusKit owns the chain
// verification math (the daemon does NOT reimplement it).
//
// ── Determinism ───────────────────────────────────────────────────────
// Every computation is deterministic: the daemon never reads the system
// clock. The caller passes `now` into every cycle and pump. Conformance tests
// drive an injected clock by advancing `now`; there are no wall-clock
// sleeps anywhere.

import Foundation
import EideticLib
import GeniusLocusKit
import IntellectusLib
import SubstrateTypes

/// The maintenance daemon — a background actor so it never blocks the
/// caller (§ 3 autonomic contract). Idempotent across cycles (B-4):
/// re-running over unchanged state emits no duplicate proposals. Emits
/// proposals only; it has no remediation path (the sink exposes none),
/// which is the structural enforcement of the never-remediate invariant.
public actor MaintenanceDaemon {

    // MARK: - Injected seams

    private let reader: MaintenanceSubstrateReader
    private let sink: MaintenanceProposalSink
    private let policyStore: MaintenancePolicyStore
    private let anchorLookup: @Sendable (String) -> Anchor
    /// Optional hook for the daily timing-derivation performance-health duty.
    /// When non-nil, the daemon calls `PerformanceHealthDuty.runHealthDuty(watermarkMs:now:)`
    /// once per 24 h so INGEST/CYCLE latency trends are captured in the stats store.
    /// Nil safely disables the duty (test daemons, LocusOnly estates without timing markers).
    /// Failures are caught and reported as the `neuronkit.perf_health.duty_error`
    /// metric; they do not abort the maintenance cycle.
    private let performanceHealthDuty: (any PerformanceHealthDuty)?

    // MARK: - Mutable state (actor-isolated)

    /// Current health-scan parameters. Mutated by
    /// `registerMaintenancePolicy`, persisted through `policyStore`.
    private var policy: MaintenancePolicy

    /// Last cycle time, for the tick-cadence decision in `pump`.
    private var lastTickAt: Date?

    /// Last time the audit chain was verified, for the independent
    /// audit-check cadence. `nil` until the first verification.
    private var lastAuditCheckAt: Date?

    /// Candidate keys already proposed in a prior cycle. The idempotency
    /// memory (B-4): a key here is never proposed again.
    private var proposedKeys: Set<String> = []

    /// Number of cycles run. Recorded in the cycle diary entry.
    private var cycleCount: Int = 0

    /// When the daily timing-derivation health duty last ran. Nil = never run.
    /// Gating field for the 24 h cadence in `runCycle`. Persisted in
    /// `MaintenanceDaemonState.lastPerformanceHealthAt` via the manifest-backed
    /// state path so the cadence survives daemon restarts.
    private var lastPerformanceHealthAt: Date? = nil

    /// HLC physical-time watermark (epoch ms) for the audit-log page cursor.
    /// 0 = start from the beginning (first run or reset). Advances to the last
    /// event's physical time after each successful health duty run. Persisted in
    /// `MaintenanceDaemonState.performanceHealthWatermarkMs`.
    private var performanceHealthWatermarkMs: Int64 = 0

    // MARK: - Constants

    /// 24 h cadence for the daily timing-derivation health duty, matching the
    /// DreamingDaemon's THETA cadence constant (`thetaCadenceSecs = 86400`).
    private static let healthDutyCadenceSecs: Double = 86_400

    // MARK: - Init

    /// Construct a daemon over the injected seams.
    ///
    /// - Parameters:
    ///   - reader: substrate read seam (the five scans + audit log).
    ///   - sink: proposal + diary write seam (the only write path).
    ///   - policyStore: manifest-resident policy persistence seam.
    ///   - policy: initial in-memory policy. Defaults to the spec
    ///     defaults; `loadPersistedPolicy()` overrides it from the store.
    ///   - performanceHealthDuty: optional hook for the daily timing-derivation
    ///     health duty. When non-nil, fires once per 24 h to derive INGEST/CYCLE
    ///     samples and write them to the stats store. Pass
    ///     `EstatePerformanceHealthDuty(handle:kit:)` in production;
    ///     nil (default) disables the duty.
    public init(
        reader: MaintenanceSubstrateReader,
        sink: MaintenanceProposalSink,
        policyStore: MaintenancePolicyStore,
        policy: MaintenancePolicy = .default,
        performanceHealthDuty: (any PerformanceHealthDuty)? = nil
    ) {
        self.init(
            reader: reader,
            sink: sink,
            policyStore: policyStore,
            policy: policy,
            performanceHealthDuty: performanceHealthDuty,
            anchorLookup: { EideticLib.lookup($0) }
        )
    }

    /// Constructs a daemon with an injected anchor lookup so retry decisions
    /// can be exercised independently of the FDC artifacts.
    init(
        reader: MaintenanceSubstrateReader,
        sink: MaintenanceProposalSink,
        policyStore: MaintenancePolicyStore,
        policy: MaintenancePolicy = .default,
        performanceHealthDuty: (any PerformanceHealthDuty)? = nil,
        anchorLookup: @escaping @Sendable (String) -> Anchor
    ) {
        self.reader = reader
        self.sink = sink
        self.policyStore = policyStore
        self.policy = policy
        self.performanceHealthDuty = performanceHealthDuty
        self.anchorLookup = anchorLookup
    }

    // MARK: - Policy registration

    /// Register the maintenance health-scan parameters and persist them
    /// to the manifest seam. Defaults match `MaintenancePolicy`'s.
    public func registerMaintenancePolicy(
        tickIntervalMs: Int = 300_000,
        auditCheckIntervalMs: Int = 300_000,
        decayWindowSeconds: Double = 2_592_000,
        tombstoneGraceSeconds: Double = 604_800,
        byReferenceDriftThreshold: Float = 0.25
    ) async throws {
        let next = MaintenancePolicy(
            tickIntervalMs: tickIntervalMs,
            auditCheckIntervalMs: auditCheckIntervalMs,
            decayWindowSeconds: decayWindowSeconds,
            tombstoneGraceSeconds: tombstoneGraceSeconds,
            byReferenceDriftThreshold: byReferenceDriftThreshold
        )
        policy = next
        try await policyStore.savePolicy(next)
    }

    /// Load the persisted policy from the manifest seam, if any,
    /// replacing the in-memory policy. Call once after construction to
    /// pick up a policy a prior run registered.
    public func loadPersistedPolicy() async throws {
        if let stored = try await policyStore.loadPolicy() {
            policy = stored
        }
        // Manifest-backed daemon state: restore the daemon's idempotency/cycle
        // memory so a restart does not repeat suppressed proposals, reset its
        // counters, or re-measure audit events the health duty already consumed
        // (the watermark survives restarts so each event is measured exactly once).
        // Absent state leaves the in-memory defaults in place.
        if let state = try await policyStore.loadDaemonState() {
            lastTickAt = state.lastTickAt
            lastAuditCheckAt = state.lastAuditCheckAt
            proposedKeys = Set(state.proposedKeys)
            cycleCount = state.cycleCount
            lastPerformanceHealthAt = state.lastPerformanceHealthAt
            performanceHealthWatermarkMs = state.performanceHealthWatermarkMs
        }
    }

    /// Snapshot the current daemon cycle state for persistence. `proposedKeys`
    /// is emitted sorted so the serialized manifest value is byte-stable.
    private func currentDaemonState() -> MaintenanceDaemonState {
        MaintenanceDaemonState(
            lastTickAt: lastTickAt,
            lastAuditCheckAt: lastAuditCheckAt,
            proposedKeys: proposedKeys.sorted(),
            cycleCount: cycleCount,
            lastPerformanceHealthAt: lastPerformanceHealthAt,
            performanceHealthWatermarkMs: performanceHealthWatermarkMs
        )
    }

    /// The current policy. Exposed for the manifest round-trip test.
    public func currentPolicy() -> MaintenancePolicy { policy }

    // MARK: - Tick driving

    /// Run one cycle iff the configured tick interval has elapsed since
    /// the last cycle (the autonomic timer path, § 5 B-4a). Returns the
    /// cycle report when it fires, or `nil` when the interval has not yet
    /// elapsed. The caller advances `now` from its own clock; the daemon
    /// performs no sleeping. The first pump (no prior tick) always fires.
    /// Cheap predicate: would `pump(now:)` fire at `now`? Lets the resident
    /// governor SKIP building the EstateMaintenanceReader snapshot on ticks where
    /// the interval has not elapsed (maintenance fires every 5 min by default but
    /// the governor ticks sub-second). Mirrors the gate inside `pump`; does NOT
    /// mutate state.
    public func due(now: Date) -> Bool {
        guard let last = lastTickAt else { return true }
        return now.timeIntervalSince(last) * 1000.0 >= Double(policy.tickIntervalMs)
    }

    public func pump(now: Date) async throws -> MaintenanceCycleReport? {
        if let last = lastTickAt {
            let elapsedMs = now.timeIntervalSince(last) * 1000.0
            guard elapsedMs >= Double(policy.tickIntervalMs) else { return nil }
        }
        return try await runCycle(now: now, categories: .all)
    }

    /// Run one maintenance cycle on demand, regardless of the timer
    /// (§ 5 B-4a `triggerMaintenanceCycle`). `now` is explicit for
    /// determinism. The spec's no-argument signature cannot satisfy the rule
    /// against reading the system clock inside an engine.
    @discardableResult
    public func triggerMaintenanceCycle(now: Date) async throws -> MaintenanceCycleReport {
        try await triggerMaintenanceCycle(now: now, categories: .all)
    }

    /// Run one maintenance cycle on demand over the selected scan
    /// categories only. The standing signals call this with one category
    /// each (`maintenance-daemon` → `.tombstone`, `decay-sweep` → `.decay`,
    /// `by-reference-validity` → `.byReference`) so every category runs on
    /// its own signal cadence. An unselected category contributes no
    /// candidates, and the tombstone and byReference seams are read only
    /// when selected; the audit-chain monitor, the forbidden-combination
    /// scan (invariant I-3), the QID-pending retry, the diary entry and the
    /// two active-drawer reads run on every call.
    @discardableResult
    public func triggerMaintenanceCycle(
        now: Date, categories: MaintenanceCategories
    ) async throws -> MaintenanceCycleReport {
        try await runCycle(now: now, categories: categories)
    }

    // MARK: - The cycle (§ 4 I-3, § 5 B-4a)

    private func runCycle(
        now: Date, categories: MaintenanceCategories
    ) async throws -> MaintenanceCycleReport {
        // ── Step 0: audit-chain integrity monitor (§ 9 C-4) ────────────
        // Verify on the audit-check cadence, tracked independently of the
        // scan tick so a slow full-chain verification need not run every
        // tick. First run always checks (lastAuditCheckAt == nil). The
        // verification math is GLK-owned (`AuditChainVerifier.verify`); the
        // daemon owns the scheduling and turns the verdict into the pure
        // core's `AuditVerdict` input.
        var auditChecked = false
        var auditReport: AuditChainReport? = nil
        var auditVerdict: MaintenanceDecision.AuditVerdict? = nil
        let auditDue: Bool = {
            guard let last = lastAuditCheckAt else { return true }
            let elapsedMs = now.timeIntervalSince(last) * 1000.0
            return elapsedMs >= Double(policy.auditCheckIntervalMs)
        }()
        if auditDue {
            let log = try await reader.currentAuditLog()
            let report = AuditChainVerifier.verify(log)
            auditChecked = true
            auditReport = report
            lastAuditCheckAt = now
            // First broken entry's epoch-milliseconds, when supplied, is
            // the stable break identity so re-detecting the SAME break
            // re-derives the SAME key and is idempotently suppressed.
            let brokenMillis = report.firstBrokenAt.map {
                EpochMillis.from($0)
            }
            auditVerdict = MaintenanceDecision.AuditVerdict(
                valid: report.valid, firstBrokenAtMillis: brokenMillis,
                rejectedEntryCount: log.rejectedEntryCount)
        }

        // Two active-corpus reads (all of Cluster A, accepted included) run on
        // every call: the I-3 scan reads the whole estate (B-4a); the bounded
        // `active` read feeds the decay scan and the Step 5.9 check.
        let forbiddenDrawerIDs = try await reader.allActiveDrawers()
            .filter(Self.isForbiddenCombination).map(\.id)
        let active = try await reader.activeDrawers()
        // An unselected category hands the core an empty input so it neither
        // scans nor emits; the tombstone and byReference seams are read only
        // when selected (each maintenance-family standing signal selects one).
        let agedActive: [MaintenanceDecision.AgedRow]
        if categories.contains(.decay) {
            agedActive = active.filter { $0.state != .accepted }.map {
                MaintenanceDecision.AgedRow(id: $0.id, ageSeconds: Self.ageSeconds(now: now, since: $0.filedAt))
            }
        } else {
            agedActive = []
        }
        let agedTombstoned: [MaintenanceDecision.AgedRow]
        if categories.contains(.tombstone) {
            let tombstoned = try await reader.tombstonedDrawers()
            agedTombstoned = tombstoned.compactMap { drawer -> MaintenanceDecision.AgedRow? in
                guard let tombstonedAt = drawer.tombstonedAt else { return nil }
                return MaintenanceDecision.AgedRow(
                    id: drawer.id, ageSeconds: Self.ageSeconds(now: now, since: tombstonedAt))
            }
        } else {
            agedTombstoned = []
        }
        let referenceDrift: [MaintenanceDecision.DriftRow]
        if categories.contains(.byReference) {
            let references = try await reader.learnedReferences()
            referenceDrift = references.map {
                MaintenanceDecision.DriftRow(key: $0.referenceRowID, driftFraction: $0.sourceDriftFraction)
            }
        } else {
            referenceDrift = []
        }

        // ── Delegate every DECISION to the pure core (steps 0–4) ───────
        // Conformance-gated. See MaintenanceDecision.swift.
        let outcome = MaintenanceDecision.decide(
            audit: auditVerdict,
            forbiddenDrawerIDs: forbiddenDrawerIDs,
            agedActive: agedActive,
            decayWindowSeconds: policy.decayWindowSeconds,
            agedTombstoned: agedTombstoned,
            tombstoneGraceSeconds: policy.tombstoneGraceSeconds,
            referenceDrift: referenceDrift,
            byReferenceDriftThreshold: policy.byReferenceDriftThreshold,
            alreadyProposedKeys: proposedKeys
        )
        // B-4 idempotency: a key enters the "already proposed" memory only after
        // its proposal is durably written (see the propose loop below).

        // Enact the decisions: build one ProposeFrame per emitted decision
        // (in the core's scan order), choosing the ProposalKind and
        // justification from the category. The audit entry-count comes from
        // the in-scope `auditReport`; the drift fractions come from each
        // decision's `detailValue`. A throw here aborts the cycle: keys whose
        // propose has not yet run stay uncommitted and are retried next cycle.
        var emitted: [ProposeFrame] = []
        for decision in outcome.emitted {
            let frame = frame(for: decision, auditReport: auditReport)
            try await sink.propose(frame, now: now)
            proposedKeys.insert(decision.key)
            emitted.append(frame)
        }
        let suppressed = outcome.suppressedDuplicates
        let decayCandidates = outcome.decayCandidates
        let tombstoneCandidates = outcome.tombstoneCandidates
        let byReferenceDrifts = outcome.byReferenceDrifts

        // ── Step 4.5: QID-pending enrichment retry + completion (
        // Q-ID-completion terminal workflow) ─────────────────────────
        // Pick up drawers with enrichment-status `qid_pending` (provenance
        // bits 36-41 == 1, cookbook §2.5) and re-run lattice-anchor inference
        // (`NeuronKit.inferLatticeAnchor`) on each. Two terminal outcomes —
        // no drawer is left in passive `qid_pending` after a cycle:
        //
        //   • RESOLVED: the resolver returned a Q-ID on this retry (a newer
        //     canon/table is now in effect). Flip enrichment-status bits to
        //     `qid_completed` (== 2) via `updateEnrichmentStatus`.
        //
        //   • UNRESOLVED: re-inference returned no Q-ID. With the public init's
        //     lookup against pinned FDC artifacts, the same input re-inferred
        //     next cycle yields the same nil — so
        //     leaving the row at `qid_pending` would be DURABLE pending state,
        //     which the beta gate forbids. Instead the daemon files a real
        //     enrichment PROPOSAL (kind `.enrichment`, carrying the drawer
        //     target + the resolved MDCC code) via `sink.propose` — the
        //     established workflow for obtaining human/agent input — and flips
        //     the status to `qid_proposed` (== 4). `qid_proposed` is NOT
        //     re-picked by `qidPendingDrawers` (that scan filters
        //     `== qidPending`), so the row leaves the retry backlog and sits
        //     in-workflow until proposal acceptance completes it
        //     (`GeniusLocusKit.resolveEnrichmentProposal`).
        //
        // Both writes route through the B-1-legal sink (GLK→Estate). The batch
        // is bounded at `QID_RETRY_SCAN_CAP` rows (64) so large estates do not
        // stall the tick; successive cycles drain the backlog in order.
        //
        // B-10a: the `qidPendingDrawers` read is internal — no trace_limit,
        // no recall-trace rows written.
        //
        // Determinism: `now` is supplied by the caller. The public initializer
        // uses EideticLib's clock-independent lookup against pinned FDC artifacts;
        // an injected lookup controls inference for the internal initializer.
        let qidPendingDrawers = try await reader.qidPendingDrawers(limit: QID_RETRY_SCAN_CAP)
        let qidRetried = qidPendingDrawers.count
        var qidResolved = 0
        var qidProposed = 0
        var qidStillPending = 0
        let cycleTs = now.timeIntervalSince1970

        // Emit `qid_retry` counter once per cycle, before processing, so
        // the caller can observe how many drawers the daemon is working on.
        Intellectus.report(.metric(
            name: "neuronkit.enrichment.qid_retry",
            value: Double(qidRetried),
            tags: ["cycle": "\(cycleCount + 1)"],
            ts: cycleTs
        ))

        // The 6-bit enrichment-status mask at shift 36 (cookbook §2.5).
        let statusMask: Int64 = 0x3F << 36
        for drawer in qidPendingDrawers {
            let inference = NeuronKit.inferLatticeAnchor(drawer.content, anchorLookup: anchorLookup)
            if inference.wikidataQID != nil {
                // RESOLVED: Q-ID resolved on this retry — flip enrichment-status
                // to qid_completed (value 2). Preserve all other provenance bits
                // by masking out bits 36-41 and OR-ing in 2.
                let newProvenance = (drawer.provenance & ~statusMask)
                    | (Int64(EnrichmentStatus.qidCompleted.rawValue) << 36)
                do {
                    try await sink.updateEnrichmentStatus(
                        rowID: drawer.id,
                        newProvenance: newProvenance,
                        now: now
                    )
                    qidResolved += 1
                } catch {
                    // Real runtime write failure (not a missing-data condition):
                    // the row legitimately stays qid_pending and is retried next
                    // cycle. This is the only path that ends at pending, and only
                    // because the substrate write itself failed — permitted by
                    // doctrine (failure states are for real runtime failures).
                    qidStillPending += 1
                }
            } else {
                // UNRESOLVED: deterministic re-inference produced no Q-ID, so
                // retrying again is futile. File a real enrichment proposal (the
                // established human/agent-input workflow) and move the drawer to
                // the terminal in-workflow state qid_proposed (value 4). The
                // proposal carries the resolved MDCC code as candidate context;
                // `inference.code` is empty only when the concept is wholly
                // unresolved (Mode C), in which case the justification records
                // "unresolved" so reviewers know no code was found either.
                let codeContext = inference.code.isEmpty ? "unresolved" : inference.code
                let proposalFrame = ProposeFrame(
                    target: drawer.id,
                    kind: .enrichment,
                    justification:
                        "maintenance: Q-ID unresolved by deterministic inference "
                        + "for drawer \(drawer.id) (mdcc: \(codeContext)); "
                        + "enrichment proposal filed for human/agent Q-ID assignment"
                )
                let newProvenance = (drawer.provenance & ~statusMask)
                    | (Int64(EnrichmentStatus.qidProposed.rawValue) << 36)
                do {
                    try await sink.propose(proposalFrame, now: now)
                    try await sink.updateEnrichmentStatus(
                        rowID: drawer.id,
                        newProvenance: newProvenance,
                        now: now
                    )
                    qidProposed += 1
                } catch {
                    // Real runtime failure writing the proposal or the status
                    // flip: the row legitimately stays qid_pending and is retried
                    // next cycle. Doctrine-permitted failure state: this is a write
                    // failure, not an unimplemented pending state.
                    qidStillPending += 1
                }
            }
        }

        // Emit per-cycle QID outcome counters through the Intellectus facade.
        // The off-path cost is a single atomic load + branch per call when
        // monitoring is disabled — no allocation, no lock.
        Intellectus.report(.metric(
            name: "neuronkit.enrichment.qid_resolved",
            value: Double(qidResolved),
            tags: ["cycle": "\(cycleCount + 1)"],
            ts: cycleTs
        ))
        // qid_proposed: drawers moved to the terminal in-workflow state this
        // cycle (enrichment proposal filed). These leave the retry backlog.
        Intellectus.report(.metric(
            name: "neuronkit.enrichment.qid_proposed",
            value: Double(qidProposed),
            tags: ["cycle": "\(cycleCount + 1)"],
            ts: cycleTs
        ))
        // qid_still_pending counts ONLY drawers whose substrate write
        // failed this cycle (a real runtime failure) — never a deterministic
        // re-inference miss, which now terminates as qid_proposed.
        Intellectus.report(.metric(
            name: "neuronkit.enrichment.qid_still_pending",
            value: Double(qidStillPending),
            tags: ["cycle": "\(cycleCount + 1)"],
            ts: cycleTs
        ))

        // ── Step 5.9: node-tree invariant verification ────────────────
        // Checks one node-tree containment invariant, I-NT-3 (partial), over
        // the active drawer corpus, from drawer-level data only. I-NT-1 through
        // I-NT-6 in full need node-table access, which the GLK public surface
        // does not expose, so they are not checked in this step.
        //
        //   I-NT-3 (partial): every drawer must have a non-empty parentNodeId.
        var nodeInvariantViolations = 0
        // Step 5.9 uses the cycle's bounded `active` read (above the core call).
        for drawer in active {
            if drawer.parentNodeId.isEmpty {
                nodeInvariantViolations += 1
                Intellectus.report(.metric(
                    name: "neuronkit.node_invariant.empty_parent",
                    value: 1.0,
                    tags: ["drawer_id": drawer.id],
                    ts: cycleTs
                ))
            }
        }
        Intellectus.report(.metric(
            name: "neuronkit.node_invariant.violations",
            value: Double(nodeInvariantViolations),
            tags: ["cycle": "\(cycleCount + 1)"],
            ts: cycleTs
        ))

        // ── Step 5: write exactly one diary entry recording the cycle ──
        cycleCount += 1
        let entry = DiaryEntry(
            agentName: Self.agentName,
            entry: "maintenance cycle \(cycleCount): "
                + "audit-checked \(auditChecked), "
                + "decay \(decayCandidates), tombstone \(tombstoneCandidates), "
                + "byReference-drift \(byReferenceDrifts), "
                + "proposed \(emitted.count), suppressed \(suppressed), "
                + "qid-retried \(qidRetried), qid-resolved \(qidResolved), "
                + "qid-proposed \(qidProposed), qid-pending \(qidStillPending), "
                + "node-invariant-violations \(nodeInvariantViolations)",
            topic: "maintenance-cycle",
            wing: Self.diaryWing,
            room: "diary",
            filedAt: now,
            embeddingModelID: ""
        )
        try await sink.recordCycleDiary(entry, now: now)

        lastTickAt = now

        // ── Step 6.5: daily timing-derivation health duty ───────────
        // Fires once per 24 h on the same cadence family as the DreamingDaemon's
        // THETA gate (`healthDutyCadenceSecs = 86_400`). The duty pages audit
        // events from the persisted watermark, derives INGEST and CYCLE timing
        // samples via `NeuronKit.deriveTimings`, and emits them via Intellectus
        // into the existing PersistenceStatsSink write path. Best-effort: a
        // failure is reported as a metric and swallowed — the proposal + diary functions have
        // already succeeded by this point.
        //
        // The gate follows the THETA pattern: `now >= lastPerformanceHealthAt + 24h`,
        // OR never run (nil). Nil hook safely disables the duty in test daemons.
        if let duty = performanceHealthDuty {
            let healthDue: Bool = {
                guard let last = lastPerformanceHealthAt else { return true }
                return now.timeIntervalSince(last) >= Self.healthDutyCadenceSecs
            }()
            if healthDue {
                do {
                    let newWatermark = try await duty.runHealthDuty(
                        watermarkMs: performanceHealthWatermarkMs,
                        now: now
                    )
                    performanceHealthWatermarkMs = newWatermark
                    lastPerformanceHealthAt = now
                } catch {
                    // Best-effort: a derivation failure never breaks the daemon cycle.
                    // The watermark and last-run timestamp are NOT advanced on failure
                    // so the next due cycle retries the same window.
                    // Report a metric so the operator sees store/GLK failures.
                    Intellectus.report(.metric(
                        name: "neuronkit.perf_health.duty_error",
                        value: 1.0,
                        tags: ["cycle": "\(cycleCount)"],
                        ts: cycleTs
                    ))
                }
            }
        }

        // Manifest-backed daemon state: persist after every cycle so a restart
        // resumes from here. All cycle mutations — cycleCount, proposedKeys,
        // lastAuditCheckAt, lastTickAt, lastPerformanceHealthAt, and
        // performanceHealthWatermarkMs — are complete by this point.
        // Default store impl is a no-op, so in-memory/test daemons are unaffected.
        try await policyStore.saveDaemonState(currentDaemonState())
        return MaintenanceCycleReport(
            tickedAt: now,
            auditChecked: auditChecked,
            auditReport: auditReport,
            proposalsEmitted: emitted,
            decayCandidates: decayCandidates,
            tombstoneCandidates: tombstoneCandidates,
            byReferenceDrifts: byReferenceDrifts,
            suppressedDuplicates: suppressed,
            diaryEntry: entry,
            qidRetried: qidRetried,
            qidResolved: qidResolved,
            qidProposed: qidProposed,
            qidStillPending: qidStillPending,
            nodeInvariantViolations: nodeInvariantViolations
        )
    }

    // MARK: - Proposal frame construction

    /// Build the `ProposeFrame` for one core decision, choosing the
    /// `ProposalKind` and the human-facing justification from the decision's
    /// category. The justification text is not part of the conformance contract;
    /// its variable parts come from the decision's `target` /
    /// `detailValue` and, for the audit category, the in-scope
    /// `auditReport`.
    private func frame(
        for decision: MaintenanceDecision.Decision,
        auditReport: AuditChainReport?
    ) -> ProposeFrame {
        switch decision.category {
        case .auditIntegrity:
            // The tag is the suffix of the audit key after the "|". Two key
            // prefixes share this category: "audit_integrity|<brokenTag>"
            // (a broken chain walk) and "audit_integrity_rejected|<count>"
            // (entries dropped at ingress
            // before the walk ever saw them) — distinguish on the prefix so
            // each gets a justification that names its own failure mode.
            let tag = decision.key.split(separator: "|", maxSplits: 1).last.map(String.init) ?? "unknown"
            if decision.key.hasPrefix("audit_integrity_rejected|") {
                return ProposeFrame(
                    target: decision.target,
                    // No typed ProposalKind case exists for audit integrity;
                    // use the documented `.other` escape hatch rather than
                    // adding a case to GLK's ProposalKind.
                    kind: .other("audit_integrity"),
                    justification:
                        "maintenance: audit-log ingress rejected \(tag) "
                        + "content-hash-mismatched (tampered or corrupted) "
                        + "entr\(tag == "1" ? "y" : "ies") — chain walk itself "
                        + "verifies clean because ingress already dropped them")
            }
            return ProposeFrame(
                target: decision.target,
                // No typed ProposalKind case exists for audit integrity;
                // use the documented `.other` escape hatch rather than
                // adding a case to GLK's ProposalKind.
                kind: .other("audit_integrity"),
                justification:
                    "maintenance: audit chain integrity violation; "
                    + "first broken entry at \(tag) "
                    + "(entries \(auditReport?.entryCount ?? 0))")
        case .disciplineViolation:
            return ProposeFrame(
                target: decision.target,
                kind: .disciplineViolation,
                justification:
                    "maintenance: forbidden combination (secret AND public) on drawer \(decision.target)")
        case .decay:
            return ProposeFrame(
                target: decision.target,
                kind: .mutateCandidate,
                justification:
                    "maintenance: decay candidate; drawer \(decision.target) older than decay window")
        case .tombstone:
            return ProposeFrame(
                target: decision.target,
                kind: .mutateCandidate,
                justification:
                    "maintenance: expunge candidate; drawer \(decision.target) tombstoned past grace window")
        case .byReferenceDrift:
            return ProposeFrame(
                target: decision.target,
                kind: .byReferenceDrift,
                justification:
                    "maintenance: byReference source drift \(decision.detailValue ?? 0) "
                    + "on reference \(decision.target)")
        }
    }
}
