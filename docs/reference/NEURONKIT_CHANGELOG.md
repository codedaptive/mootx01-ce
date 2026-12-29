# NEURONKIT changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries from the kit changelog


## 2026-10-25: test-name-parity-2 (K-149, K-152, R-14): Twin tests under the other port's names, each shown to fail on a broken call.

## 2026-10-29: neuron-hybrid-tuning-error (K-18): NeuronKit's hybrid recall now reports a failed read of the estate's recall tuning or chest-diversity setting instead of quietly using defaults, in both ports (NEURONKIT SPEC and INTERFACE 3.1.6).

## 2026-10-28: neuron-topology-key-case-k594 (K-594, K-327): The stale signals-job reclaim by the governor's periodic sweep is now tested in both ports with matching assertions; no product behaviour changes. NeuronKit SPEC and INTERFACE 3.1.3.

## 2026-10-25: neuron-dreamed-tunnel-docs (R-284): The NeuronKit contract now records the ruled dreamed-tunnel behaviour, where dreaming writes one dreamed co-recall tunnel for a passing pair and revives a retired one under the same id through GeniusLocusKit, marked as intended and not yet implemented; code comments that said a user step revives a tunnel are corrected. NeuronKit SPEC and INTERFACE 3.1.0.

## 2026-10-25: comment-fixes-NeuronKit: NeuronKit's code comments on its recall algorithms, fingerprint blocks and default embedding set were corrected to match what the code does. Comments only.

## 2026-10-25: neuron-contract-major-k648 (K-648): the NeuronKit contract is renumbered to 3.0.0 because callers must now pass render limits when they distil a cluster, a breaking change previously labelled a minor release; nothing else changes. NEURONKIT_SPEC and NEURONKIT_INTERFACE 3.0.0.

## 2026-10-25: cdl-limits-NeuronKit: NeuronKit applies caller render limits in both lenses, with paired conformance and uppercase topology keys; SPEC/INTERFACE 2.6.0.

## 2026-10-24: neuron-think-emit-parity-2 (K-566, S-57): The Rust port now names the estate in its dreaming, graph-centrality, topology and hybrid-recall telemetry the way Swift does, as an uppercase hyphenated id, so both ports' events and metrics carry the same estate text. NEURONKIT SPEC and INTERFACE 2.4.1.

## 2026-10-24: neuron-think-emit-parity (K-524, S-42): NeuronKit Rust sink emits Think with the stored proposal id for pump, pump_on_event and THETA; governor-loop emission removed; twin tests; pair 2.4.0.

## 2026-10-24: neuron-spec-anchors-2: NeuronKit code comments and its specification now cite sections and rules that exist, in place of retired section numbers, and the interface describes scenario profiles as the code builds them. Comments and documents only. NeuronKit SPEC and INTERFACE 2.3.3.

## 2026-10-24: test-migration-NeuronKit: NeuronKit's 39 Rust test programs now run as one program, and a shared lock always resets the monitoring singleton to its default state, even when a test fails. The Rust suite went from minutes to about five seconds, its slowest test from 140 s to under one, with every test name kept. Tests only; no behaviour changed.

## 2026-10-24: neuron-signals-lane (R-271, K-326, K-327, K-594): the Rust autonomic governor now gets its standing-signals queue from GeniusLocusKit instead of opening it through QueueKit and PersistenceKit, so NeuronKit no longer depends on those kits outside its tests. If the queue cannot be opened, the governor keeps the registered signals waiting and tries again on each tick rather than switching to a temporary queue, and its cleanup sweep now returns stale signal jobs to the queue. NEURONKIT SPEC and INTERFACE 2.5.1.

## 2026-10-23: neuron-branch-forwards-now-test (K-425, K-426, K-449): tests now prove that each Rust branch forward passes the caller's `now` through unchanged, in milliseconds; Swift gains twins of the refusal tests; the remaining port divergences carry BUG K-425 and BUG K-426 labels (NEURONKIT_SPEC and NEURONKIT_INTERFACE 2.3.1, units corrected in 2.3.2).

## 2026-10-23: migration-now-seconds-2 (K-433, K-449, R-265): the Rust live migration passes the caller's epoch-millisecond now unchanged to branch derivation, capture, promote and discard, so promoted rows carry the call's instant; GeniusLocusKit and NeuronKit docs and fixtures say milliseconds, and an AriaMcpKit gate through moot_migration_run and moot_migration_confirm pins the stored stamps (COGNITIONKIT_SPEC and COGNITIONKIT_INTERFACE 4.0.7, NEURONKIT_SPEC and NEURONKIT_INTERFACE 2.3.2).

## 2026-10-23: neuron-branch-forwards (K-286, K-434, K-449, R-265): NeuronKit's Rust port gains `derive_branch`, `promote_branch` and `merge_drawers`, forwarding to GeniusLocusKit's branch verbs as the Swift port already did; `now` is epoch milliseconds, the unit of LocusKit `Drawer.filed_at` (NEURONKIT_SPEC and NEURONKIT_INTERFACE 2.3.2).

## 2026-10-22: governor-duty-parity (K-289, K-290): Both NeuronKit governors carry the graph-analytics duty and the HNSW reclaim report; SPEC/INTERFACE 2.2.1.

## 2026-10-23: dreaming-sink-millis (K-277, R-221, R-226): the AriaMcpKit Rust dream runner converts its cycle instant to epoch milliseconds once and hands that to its ALPHA, THETA and OMEGA dreaming sinks, so `mootx01 dream` files diary and proposal rows at the cycle's time instead of January 1970; a read-back test pins it. Code and tests only, no SPEC or INTERFACE change (the NeuronKit half, NEURONKIT_SPEC and NEURONKIT_INTERFACE 2.1.0, landed earlier with a lane line).

## 2026-10-23 (neuron-branch-forwards) Rust branch operations forward to GeniusLocusKit (K-286)

- Rust gains `neuron_kit::branch_ops`: `derive_branch`, `promote_branch` and
  `merge_drawers`, one-call forwards to GeniusLocusKit's
  `glk_derive_branch`, `glk_promote_branch` and `glk_merge_drawers`. Free
  functions take `&mut EstateCoordinator`; `BranchError` passes through
  unchanged. `now` is epoch seconds (`i64`), not milliseconds.
- Tests: `rust/tests/branch_ops_tests.rs` holds the three Rust twins of the
  Swift branch benchmark tests (`BranchBenchmarkTests.swift`) and four
  Rust-only refusal tests (terminal and untracked branches, for `promote_branch`
  and `merge_drawers`). Rust total 630 to 637; Swift 650, unchanged.
- The branch-ops port asymmetry is closed (K-286). SPEC and INTERFACE 2.3.0
  record it. MINOR: additive, no existing signature changed.

## 2026-10-22 (governor-duty-parity) Both governors carry graph analytics and the HNSW reclaim report

- Both governors run the graph-analytics duty and report it. Swift and Rust
  `GovernorReport` both carry `graphAnalyticsFired` / `graph_analytics_fired`
  and `hnswReclaimFired` / `hnsw_reclaim_fired` (K-289, K-290). The cadence
  defaults to 600 000 ms and fires on the first tick.
- Rust gains the host-injected graph-analytics handler
  (`set_graph_analytics_handler`, alias `GraphAnalyticsHandler`) and the
  cadence setter `set_graph_analytics_cadence_ms`. The handler runs
  synchronously on the governor thread with no coordinator lock held; Swift
  runs it as a tracked duty Task.
- SPEC and INTERFACE 2.2.0 record the duties. MINOR: additive, no existing
  signature changed. 2.2.1 re-points the governor source anchors the change
  moved.

## 2026-10-22 (dreaming-sink-millis) Rust estate sinks hold now in epoch milliseconds

- The Rust `EstateDreamingSink` and `EstateMaintenanceSink` hold `now` in
  epoch milliseconds (R-221, K-277). The governor converts its tick instant
  once with `epoch_millis_from_secs` and passes that to each sink construction.
  `retire_tunnel` keeps seconds. Maintenance proposal ids carry the
  millisecond instant; nothing parses them.
- Rust `EstateMaintenanceSink::update_enrichment_status` converts its own
  seconds parameter instead of ignoring it, matching Swift.
- Twin tests read the stored times back and compare the exact value: the
  diary entry in both ports, the proposal `filed_at` in Rust. The Rust
  enrichment audit-stamp test opens its store at an earlier fixed instant.
- Rows written before this change are not repaired; no migration is included.
- SPEC and INTERFACE 2.1.0. Divergence ids applied: BUG K-97 (B-1), K-155
  (ScoredLane asymmetry), K-284 (GLK proposal-row clock, SPEC only), K-285,
  K-286, K-287, K-289 and K-290 (previously untracked notes); the Rust THETA
  retrain row is Confirmed (R-228). The readback tests compare at millisecond
  precision (R-226).

## 2026-10-20 (test-name-parity-2) Swift test named for its Rust twin

- K-152: the Swift `hybridRecallStampsCallerNow` test is renamed
  `hybridRecallStampsRecallSamplesInEpochSeconds`, the camelCase of Rust
  `hybrid_recall_stamps_recall_samples_in_epoch_seconds` (R-14). Same vector;
  no source or contract change.

## 2026-10-20 (neuron-doc-drift) Documentation and logging default aligned

- `NeuronKitLogging.subsystem` defaults to `com.mootx01.kit`.
- README, Package.swift and Cargo.toml descriptions and stale source comments
  corrected; missing kit history added from commit subjects and the SPEC changelog.
- SPEC's three divergence notes cite open defect K-97; SPEC/INTERFACE are
  2.0.5. AGENTS v0.10 closes drift items 10, 11, 12, 14, 15 and 16 and records
  the remaining subsection-citation drift as item 17.

## 2026-10-20 (neuron-rust-parity-2) THETA drift read failure retrains without a baseline

- K-96: the Rust governor's THETA drift gate retrains without moving the
  baseline when the vocabulary anchor does not fit `i64`, as Swift does when
  `vocabAnchor` throws. SPEC/INTERFACE are 2.0.4; AGENTS is v0.9.

## 2026-10-20 (neuron-interface-doc) Interface member-name drift closed

- INTERFACE 2.0.3 corrects lens-result and SolverBandit fields, names the
  lattice helper with its actual visibility, documents the four-member
  dreaming reader and `DreamingDecision.Observation`, and removes the absent
  maintenance-policy field. Decision-type source anchors are corrected.
  AGENTS v0.8 closes doc-drift item 7; SPEC remains 2.0.2. Docs only; no code
  signature or behaviour changed, and other divergence notes remain open.

## 2026-10-20 (neuron-rust-parity-2) THETA drift gate narrowing and test names

- The Rust governor THETA drift gate narrows the vocabulary anchor with
  `i64::try_from`. Four Rust error-metric tests take the snake_case of their
  Swift names (R-14). SPEC/INTERFACE are 2.0.2; AGENTS is v0.7.

## 2026-10-20 (neuron-unused-imports) Two unused LocusKit imports removed

- Swift `BranchOps.swift` and `EstateManifestPolicyStore.swift` import only
  GeniusLocusKit. SPEC/INTERFACE are 2.0.1; AGENTS is v0.6. No behaviour change.

## 2026-10-20 (neuron-rust-parity-2) Error parity and GLK health-duty reads

- Rust growth and THETA retrain seams return Results, matching Swift throws.
  Errors emit auto_reindex_error, scoped_basis_error or theta_retrain_error
  once; degraded modes retain their distinct metrics and retry semantics.
- The Rust performance-health duty takes a GLK coordinator and handle. Scoped
  maintenance reports due work; its governor closure drops coordinator and
  maintenance guards before reading audit events through GLK. Values, cadence,
  watermark, retries and originating-cycle error tags are unchanged.
- SPEC/INTERFACE are 2.0.0 (MAJOR); AGENTS is v0.5. Session ids are opaque,
  equality-only, lowercase hyphenated 8-4-4-4-12. Rust test
  `default_source_stamps_lowercase_hyphenated_uuid` pairs with Swift
  `defaultSourceStampsLowercaseHyphenatedUUID`. K-77 remains open.

## 2026-10-20 (neuron-spec-seams) Bounded housekeeping and value-type access

- SPEC I-1 and B-2 enumerate recall-trace pruning, dreamed-tunnel retirement,
  cycle audit markers and enrichment-status updates: `qidCompleted` on a
  resolved retry, `qidProposed` after an unresolved retry's enrichment proposal.
  Dreaming never creates a Tunnel; maintenance never applies a remediation.
- SPEC I-2 allows read-only LocusKit value types including `Drawer`, `DiaryEntry`,
  `Tunnel` and `KGFact`. The eleven Swift imports reach no verb, SQL or storage
  handle; the unused imports in `BranchOps` and `EstateManifestPolicyStore`
  remain untouched. Rust's direct `DrawerStore` access remains an open BUG.
- Sink doc comments in both ports agree with the bounded housekeeping contract;
  executable code and public signatures are unchanged. SPEC and INTERFACE are
  1.41.0. AGENTS doc-drift items 2 and 3 are closed; item 1 remains open.
- Gauntlet combine: the INTERFACE `pruneRecallTraces` comment names its call
  sites (after the reward sweep; OMEGA step 4) and the `updateEnrichmentStatus`
  comment names `qidCompleted` and `qidProposed`; the `DreamingProposalSink`
  production-adapter paragraph in `DreamingDaemon.swift` also covers the two
  cycle markers (`appendDreamCycleMarker`); the Rust `MaintenanceProposalSink`
  comment says the production adapter writes through `DrawerStore` (an open
  B-1 divergence); the SPEC I-2 Rust divergence note also lists
  `estate_performance_health_duty.rs` (closed by neuron-rust-parity-2).

## 2026-10-20 (telemetry-seconds-parity) Rust recall telemetry uses epoch seconds

- Rust `hybrid_recall` keeps its epoch-millisecond `now` for the recall verb
  and converts to epoch seconds only when stamping its three recall metrics,
  preserving fractional seconds and matching Swift `timeIntervalSince1970`.
- The Rust regression pins all three stamps at `1_000_000.0` seconds for
  `1_000_000_000` milliseconds; the existing Swift caller-time test pins the
  same instant. Swift code and outside readers are unchanged.
- SPEC and INTERFACE are 1.40.1 (PATCH): a stamp-value correction to the
  documented epoch-seconds contract, with no signature change.

## 2026-10-20 (neuron-reduction-room) Swift ReductionCandidate.room is the room display name

- `NeuronKit.ReductionCandidate.from(hit:coarseRank:)` is replaced by
  `from(hit:coarseRank:nodeNames:)`. `room` is the display name looked up by the
  drawer's `parentNodeId` in `nodeNames` (node id to wing and room names, the map
  `GeniusLocusKit.resolveNodeNames` returns); a missing id and an unhydrated hit
  give `""`. Rust `from_hit` already did this, so the ports now agree. This
  closes the `ReductionCandidate.room` item left open by neuron-rust-parity.
- Breaking for CognitionKit Swift: `PreciseRecall`, `ConnectedRecall` and
  `TemporalRecall` call the old signature and move in the CognitionKit lane.
- SPEC and INTERFACE are 1.40.0.

## 2026-10-19 (neuron-rust-parity) Rust catches up to Swift on duty, telemetry and caps

- Rust gains `EstatePerformanceHealthDuty` (`estate_performance_health_duty.rs`),
  the production `PerformanceHealthDuty`. The governor wires it with
  `with_duty`, so the duty now runs in Rust. It reads the audit log through
  `DrawerStore` and emits the `perf_health.*` metrics Swift emits.
- Rust gains `run_cycle_for_kind` on the dreaming cycle (the twin of Swift
  `runCycleForKind`) and emits the `dream.*` telemetry Swift emits for
  auto-reindex, scoped-basis, theta-retrain and HNSW outcomes. The three
  `*_error` metrics have no Rust producer: the Rust seams return `bool`.
- Maintenance `duty_error` is reported through Intellectus in Rust.
- Rust `KG_FACT_GROUP_CAP = 50` bounds the graph-centrality KGFact group, as
  Swift `kgFactGroupCap` does.
- Behaviour change: the Rust maintenance reader stamped ages in epoch
  milliseconds against an epoch-seconds `now`, so decay saw wrong ages. It now
  computes ages with `age_seconds_since`. Rust decay results change on real
  estates.
- Behaviour change: the Rust default dreaming session id is the hyphenated
  UUID, matching Swift. Ids already written to audit markers are not migrated.
- SPEC and INTERFACE are 1.39.0. `ReductionCandidate.room` (CognitionKit) is
  left open.

## 2026-10-19 (caller-supplied dreaming session id and telemetry now)

- Dreaming cycles require a caller-owned `sessionID` / `session_id` in both
  ports and pass it verbatim to start/end audit markers. Swift kind dispatch
  uses it for ALPHA only; Rust probe dispatch forwards it to the cycle.
- The governor injects `sessionIDSource` (Swift) / `with_session_id_source`
  (Rust) beside its clock, with sanctioned outermost real-identity defaults
  and one id-source call per dreaming entry-point invocation.
- BT and learned-preference telemetry require caller time; Rust preference
  score production and governor preference duties forward it. Swift hybrid
  recall takes `now` for metric timestamps; the latency stopwatch stays.
- Internal callers and tests use explicit ids/times; caller-id/time vectors
  cover both ports. SPEC and INTERFACE are 1.38.0 with updated signatures.

## 2026-10-19 (caller-supplied clocks and identities)

- `NodeMotionLens.run` and `anomaly` require `now`; malformed UUID row IDs
  throw `MOOTx01Error.invalidRowID(rowID:)` before an estate read. Valid IDs
  preserve their parsed identity; rejection tests assert the typed error.
- `ScenarioProfile.init` requires caller-supplied `profileID`.
- Swift `DreamingProposalSink.propose(_:now:)` carries ALPHA/THETA cycle time
  through every conformer to `EstateDreamingSink`'s `.think` event timestamp.
  The upstream GLK verb still owns its proposal-row timestamp.
- Rust `AutonomicGovernor::with_clock` injects a shared time source into the
  run loop and maintenance-category closures without constructor changes.
- Retained latency, sleep-deadline and outermost-default clock reads carry
  purpose comments. Deferred session IDs and metric timestamps remain documented.
- The contract updates describe the signatures, clock scope and remaining
  divergences; supplied clock/identity regression tests cover both ports.

## 2026-10-16 (governor stop, both ports) stop and join for the AutonomicGovernor

**Branch:** `worktree-agent-a81025c923f59020b`

A host can stop an estate's governor and confirm that no governor work
survives. The contract is in NEURONKIT_SPEC "Governor stop and join" (1.35.0).

### Rust surface (additive)

- `autonomic_governor::GovernorStop`: `Clone` and `Default`; `new`, `from_flag`,
  `stop`, `is_stopped`, `wait_timeout`. The inter-tick sleep waits on it.
- `autonomic_governor::GovernorThread`: `stop_signal`, `stop`, `is_finished`,
  `join` (idempotent, caches the first result), `stop_and_join`. Dropping the
  handle signals stop.
- `AutonomicGovernor::stop_signal`, `loop_tick_counter`, `spawn`,
  `spawn_with_before_tick`, and `with_stop_flag_tick_and_pool`.

### Swift surface (additive)

- `AutonomicGovernor.requestStop()` and `isStopRequested`, both `nonisolated`.
- `AutonomicGovernor.stop() async`: requests the stop, then awaits `run()` and
  every in-flight duty Task. Idempotent.
- `AutonomicGovernor.inFlightDutyCount`.
- Internal `GovernorStopRegistry`: holds the stop flag, the duty Tasks, and the
  inter-tick sleeper under one lock. After a stop request, `spawnDuty` refuses
  the body and no duty Task starts.

### Behaviour

- A stop never interrupts a tick. The loop exits between ticks.
- A stop wakes the inter-tick sleep at once, in both ports.
- No new duty starts after a stop request. Duties already running are awaited,
  never cancelled.

### Tests

- Swift: `Tests/NeuronKitTests/GovernorStopTests.swift`. Covers run-loop wake,
  no surviving duty, idempotent second stop, claim-finishes, stop-before-run,
  registry refusal, stop from inside a duty, and registry sleep wake.
- Rust: `rust/tests/governor_stop_tests.rs`. Covers the `GovernorStop` primitive,
  loop stop and join, idempotent stop, claim-finishes, stop-before-run, and
  drop-signals-stop. Each test takes its own pool paths.

## 2026-10-15 Comment trim

- Removed history and cross-port narration from Swift and Rust comments;
  executable code unchanged.

## 2026-10-14 Contract/code reconciliation

- Synced SPEC and INTERFACE to both ports at 1.34.0, retaining unmet guarantees
  with Known divergence notes (SPEC 1.34.0).

## 2026-10-13 QID retry isolation

- QID retry skips a corrupt row within the 512-drawer window, with tests in
  both ports.

## 2026-10-07 Quiet-row decay scope

- The decay scan excludes accepted drawers in both ports; decay remains a
  proposal, not an automatic mutation (SPEC 1.33.0).

## 2026-09-30 Recall recipe attribution

- The scored recall lane carries its composing recipe's door into the GLK
  request and trace (SPEC 1.32.0).

## 2026-09-28 Derived-signal and event-time integration

- Integrated wing-scoped derived signals and coordinated model-provider
  admission.
- Event time is row data rather than a recall weight.

## 2026-09-25 Retrain progress spans

- Rust THETA and growth-probe retrains bracket their lock-released work with
  rebuild spans under short locks.

## 2026-09-23 Resource admission contract

- Documented GLK worker/resource admission within scheduling (SPEC 1.31.0).

## 2026-09-19 Governor failure visibility

- Pump and cycle failures reach stderr as well as OSLog.

## 2026-09-18 Logging, platform floor and chest diversity

- Made the Swift logging subsystem host-settable.
- Raised the declared deployment floor to macOS 27 / iOS 27.
- Added the MMR chest-diversity term (SPEC 1.30.0).

## 2026-09-17 Incomplete retrains retain the baseline

- ALPHA/THETA advance the vocabulary baseline only after a completed retrain;
  degraded retrains leave it unchanged for retry (SPEC 1.29.0).

## 2026-09-16 Queued duties and dream-process lifecycle

- Row-debt duties and basis retrains run as QueueKit jobs.
- Documented the operator/script/drain-launched dream process, lease heartbeat
  and bounded row-debt batches (SPEC 1.28.0).

## 2026-09-15 Estate verbs and maintenance integration

- Routed estate access through handle-scoped GLK verbs.
- Connected the three maintenance checks to category-scoped standing signals
  and the maintenance preference (SPEC 1.26.0).
- Removed dense-lane build switches, enforced retraining admission budgets and
  isolated proposal telemetry by estate.

## 2026-09-13 Provenance-gated key insights

- Key-insight excerpts require provenance-admissible metadata; missing metadata
  contributes no excerpt (SPEC 1.24.0).

## 2026-09-07 Whole-record dense gating

- Made whole-record float-index duties and dense-fused reduction opt-in while
  retaining generation reclamation (SPEC 1.23.0).

## 2026-09-06 Distillation and synthesis separation

- Removed adornment input/augmentation from ContextSynthesizer and separated
  the mathematical distillation lens from inline hydration (SPEC 1.22.2).

## 2026-09-04 Preference window and SynapseKit rename

- Bounded Rust preference fitting to the latest 1,000 recall traces, matching
  Swift (SPEC v1.21.0).
- Renamed VectorKit references and dependencies to SynapseKit
  (SPEC 1.20.0).

## 2026-08-25 Key-insight excerpt augmentation

- Adornment text augmented rather than replaced the first-line excerpt, without
  a label (SPEC 1.19.0; augmentation removed in the 2026-09-06 entry above).

## 2026-08-23 Validator ownership

- Moved marker validators and their adapter to AdornmentLib; NeuronKit no longer
  exported the validator type (SPEC 1.18.0).

## 2026-08-20 Reduction geometry and recall tuning

- Replaced the lattice prefix approximation with the pinned QIDClosure-based
  distance signal and activated composite retrieval distance
  (SPEC 1.17.0).
- Integrated reward/selector recall-tuning wires and hard-failing seams.

## 2026-08-19 Query-date windows

- Added deterministic query-date parsing, sliding-window expansion and a
  date-seeking intent scanner in both ports
  (SPEC 1.14.0–1.16.0).
- Added `filed_at` to the Rust reduction conformance literal.

## 2026-08-15 Retrain persistence and shadow swaps

- Persisted the THETA baseline across restarts and released the global
  coordinator lock during daily reindex.
- Wired reindex-as-swap and superseded-generation reclamation in both ports.
- Relocated the production HNSW maintenance adapter to the app layer to restore
  the substrate boundary.

## 2026-08-14 Performance health and HNSW maintenance

- Added the daily performance-health duty seam, watermark and metrics
  (SPEC 1.13.0).
- Added HNSW maintenance seams and dreaming cadence wiring in both ports.
- Gated THETA retraining on vocabulary drift with cross-port regression vectors.

## 2026-08-13 THETA retraining and audit timing

- Added the THETA basis-retrain hook and governor wiring in both ports
  (SPEC 1.12.0).
- Added dream-cycle audit markers and timing derivation over audit events
  (SPEC 1.10.0–1.11.0).

## 2026-08-06 Evidence-scored hybrid recall and synthesis

- Added cue-term reranking and the evidence-bearing scored second lane, with
  lexical fallback when scoring evidence is absent
  (SPEC 1.8.0–1.9.1).
- Ranked synthesis by cue relevance and cached shingles for reranking.

## 2026-07-20 Dependency lock synchronization

- Synchronized the tracked NeuronKit Cargo.lock with the shared CE state.

## 2026-07-16 Diffusion and reduction contracts

- Documented node-motion folds/classification and deterministic reduction
  functions, with the GLK-bound motion entry points marked Swift-only
  (SPEC 1.7.0).

## 2026-07-09 Audit rejection observability

- Defined independent broken-chain and ingress-rejection alert conditions for
  the audit monitor, preserving unconditional rejection (SPEC 1.6.0).

## 2026-07-02 Node motion and bounded pool draining

- Deduplicated mutation moments by full HLC identity.
- Bounded near-realtime pool draining to avoid the over-cap deadlock and
  isolated governor tests from the real user pool.
- Migrated Rust instants to epoch milliseconds.

## 2026-06-29 Feature-extraction privacy and reasoning guards

- HMM feature extraction uses `recordNovel:false` to prevent drawer content
  leaking into the pool.
- Clamped negative preference counts and excluded stopwords before distinctive
  token uppercase checks.
- ALPHA reads active dreamed tunnels so retired tunnels are skipped.

## 2026-06-28 (SECFIX-PUNT-NEURON: Planned hardening) unbounded governor/topology computations

**Branch:** `secfix/punt-neuron`

Three planned security-hardening items implemented across Swift and Rust ports,
bounding previously uncapped computations in the AutonomicGovernor and topology
analysis path.

### Finding 1: Unbounded autonomous graph-centrality scan (DoS / memory)

**Surfaces:** `AutonomicGovernor.graphCentralityScan` (Swift),
`graph_centrality_duty` (Rust, `autonomic_governor.rs`).

**Cap:** `graphCentralityScanNodeCap = 10 000` (Swift) /
`GRAPH_CENTRALITY_SCAN_NODE_CAP: usize = 10_000` (Rust, `pub const`).

Each governor tick calls `graphCentralityScan`, which previously read ALL live
drawers and fed them into the adjacency builder. On an estate with tens of
thousands of drawers the edge-build is O(n²) in the worst case (dense KGFact
groups) and the keystones oracle runs on an unbounded node set.

Fix: filter to live (non-tombstoned) drawers, sort ascending by id (for
determinism, parity with the internal ordering `GraphCentralityAdjacency.build`
uses), and truncate to the first `graphCentralityScanNodeCap` (10 000) before
calling the adjacency builder. Drawers beyond the cap score 0.0 (spec C-16:
correct: identical to "no cache registered for that drawer"). A `logger.warning`
/ `eprintln!` fires once per over-limit scan. Parity: both ports apply the cap
before `build_centrality_graph` / `GraphCentralityAdjacency.build`, producing
the same capped subset from the same estate state.

### Finding 2: Unbounded automatic pool reduction (OOM / stall)

**Surfaces:** `AutonomicGovernor.tick()` pool-reduce block (Swift),
`AutonomicGovernor::tick()` pool-reduce block (Rust, `autonomic_governor.rs`).

**Cap:** `poolReduceFileCap = 500` (Swift private static let) /
`POOL_REDUCE_FILE_CAP: usize = 500` (Rust, `pub const`).

The pool reducer was called unconditionally whenever the cadence elapsed,
regardless of how many files had accumulated in the pool directory. Under high
capture load, hundreds or thousands of files could pile up, causing each reduce
tick to consume unbounded time and memory.

Fix: before advancing `lastPoolReduceFired` / `last_pool_reduce_secs` and
calling the reducer, count the files in the pool directory
(`FileManager.default.contentsOfDirectory` / `std::fs::read_dir(...).count()`).
If the count exceeds `poolReduceFileCap` (500), log a warning and **skip the
reduce without advancing the last-fired timestamp**: so the next tick retries
immediately (near-realtime back-pressure; no file is lost). Normal operation
(≤ 500 files) is unaffected. Parity: both ports apply the same threshold and
the same defer-without-advance logic.

### Finding 3: Unbounded KGFact graph clique (O(2^n) / DoS)

**Surfaces:**
- `NeuronKit.graphTopology` KGFact loop (Swift, `TopologyAnalysis.swift`):
  `kgFactCliqueCap = 50`
- `GraphCentralityAdjacency.build` KGFact loop (Swift, `GraphCentralityProducer.swift`):
  `kgFactGroupCap = 50` (same ceiling, separate constant for the centrality path)
- `graph_topology` KGFact loop (Rust, `topology_analysis.rs`):
  `KGFACT_CLIQUE_CAP: usize = 50` (already `pub const`)

A KGFact subject shared by `n` drawers generates `n*(n-1)/2` edges: O(n²)
per subject. A generic subject shared by hundreds of drawers (e.g., a
common topic or category) causes the adjacency builder to produce thousands of
edges per tick, with potentially exponential downstream impact on the community
detection algorithm.

Fix: after sorting/deduplicating each subject's drawer list, truncate to the
first `kgFactCliqueCap` / `KGFACT_CLIQUE_CAP` (50) drawers before the nested
pair loop. Drawers beyond the cap receive no bond for that subject but remain
in the node set and can still be bonded by tunnels or other subjects. The cap
limits each subject's contribution to at most 50×49/2 = 1 225 edges. A warning
is logged once per over-limit group.

**Determinism fix (Swift only):** the Swift topology path previously used
`Array(Set(drawerIDs))` whose iteration order is insertion-dependent. Changed
to `Array(Set(drawerIDs)).sorted()` (matching the Rust port's
`sort_unstable()` + `dedup()`) so both ports produce the same edge multiset
from the same facts. This also ensures the capped prefix is consistent across
ports.

### Tests added

**Swift** (`NeuronKitTests/GraphCentralityCapTests.swift`):
- `kgFactCliqueCap_is_50`: cap constant value assertion
- `kgFactGroupCap_is_50`: centrality-path constant parity assertion
- `build_caps_kgfact_group_at_50_drawers`: 51 drawers → ≤ 1 225 edges
- `build_does_not_cap_at_limit_boundary`: exactly 50 drawers → exactly 1 225 edges
- `build_excludes_tombstoned_drawers`: tombstoned drawers excluded from node set
- `poolReduce_defers_when_overloaded`: 501-file pool dir → poolReduceFired false
- `poolReduce_fires_normally_with_empty_dir`: empty pool dir → poolReduceFired true
- Constant doc anchor for `graphCentralityScanNodeCap` (private)

**Rust** (`tests/governor_hardening_tests.rs`):
- `kgfact_clique_cap_is_50`: constant value assertion (parity with Swift)
- `pool_reduce_file_cap_is_500`: constant value assertion (parity with Swift)
- `graph_topology_caps_kgfact_group_at_50_drawers`: 51 drawers → ≤ 1 225 kgFact edges
- `graph_topology_does_not_cap_at_limit_boundary`: exactly 50 → exactly 1 225
- `pool_reduce_defers_when_pool_dir_overloaded`: 501-file pool dir → pool_reduce_fired false
- `pool_reduce_fires_normally_with_empty_dir`: empty pool dir → pool_reduce_fired true

### Build / test verification

Swift: `swift build` exit 0, `swift test` exit 0, 501 tests (baseline 493 + 8 new), all passing.

Rust: `cargo build --offline` exit 0, `cargo test --offline` exit 0, all tests passing
(new hardening suite: 6 passing, no warnings from new tests).

## 2026-06-27 Comment and content-needs corrections

- Corrected the ContextSynthesizer bitmap comment and added `.dense` to
  `needsContent`.
- Narrowed the Rust bandit's force-test comment.

## 2026-06-26 Recall-driven dreaming v2

- Added persistent co-recall counts and drain-fed candidate generation instead
  of room-wide all-pairs scanning.
- Wired pending-count ALPHA, the shared REM dispatch table and THETA
  consolidation, BETA pruning/GC and OMEGA tunnel retirement in both ports.
- Reconciled the shipped REM-cycle contract and added stale in-flight job
  recovery (SPEC 1.5.0).

## 2026-06-25 Manifest-backed daemon state and Rust parity

- Persisted daemon policy/state and stable topology fingerprints
  (SPEC 1.2.0).
- Wired the Rust trigger-mode bandit and independent audit-check cadence
  (SPEC 1.3.0).
- Documented recall-driven dreaming v2 and its single per-estate queue stream
  (SPEC 1.4.0–1.4.1).

## 2026-06-24 Vocabulary-growth retraining and synthesis parity

- Added incremental provider counts to trigger vocabulary-growth retraining.
- Matched Rust auto-reindex retry policy and synthesis node-tree resolution
  to Swift.

## 2026-06-22 Rust GLK access and telemetry

- Routed Rust hybrid recall and EstateDreamingSink through GLK.
- Added maintenance-cycle telemetry and matched dreaming cycle-start tags
  to Swift.

## 2026-06-21 Native node identities

- Dreaming groups by `parentNodeId`; maintenance uses node-ID scope keys and
  verifies node invariants.
- Updated consumers after removal of Drawer wing/room bridge accessors.

## 2026-06-20 Governor and diffusion integration

- Adopted the shared governor-to-NeuronKit reorganization, distillation cycle,
  node-motion diffusion and Rust parity work.

## 2026-06-19 Distillation lens and feature extraction

- Added distillation result/depth types, thin wrappers and shared conformance
  tests in both ports.
- Defined the production HMM feature extractor and cross-port extraction rules
  (SPEC 1.1.0).

## 2026-06-18 Query precision

- Added the exact-token precision gate and discrimination scoring in both ports.

## 2026-06-15 Portable composition fixture

- Vendored composition-grid.json into the kit for Swift/Rust consumers,
  removing the tools-directory dependency.

## 2026-06-13 Shared math delegation

- Delegated SolverBandit sampling and shingle similarity to SubstrateML in
  both ports.

## 2026-06-12 Dreaming triggers, enrichment and composition parity

- Added event/hybrid trigger modes, explicit diary rewards and tournament-report
  state.
- Added bounded maintenance reads and the QID-pending retry/terminal workflow
  in both ports.
- Added dense-fused composition, Rust composition parity and shared grid/rank
  vectors.

## 2026-06-11 Bounded reduction pipeline

- Added composable reduction signals, temporal/assembly/association signals
  and narrow-then-hydrate reduction.
- Materialized pure-dense `reduceLate` output.

## 2026-06-10 Multilevel topology detection

- Switched graphTopology and constellations to full multilevel detection in
  both ports, with measured topology expectations.

## 2026-06-09 Topology and substrate-signal lenses

- Relocated topology analysis from GLK to NeuronKit and added lattice-star
  bonding in both ports.
- Added five substrate-signal lenses with shared fidelity vectors.
- Added the Rust SolverBandit implementation.

## 2026-06-08 Trigger-mode learning and proposal telemetry

- Added the Swift Thompson-Beta SolverBandit and dreaming reward observation.
- Emitted a think event when the estate dreaming sink proposes a change.

## 2026-06-06 Self-report telemetry

- Added IntellectusLib self-reporting and serialized telemetry tests to avoid
  process-wide races.
- Raised Swift tools to 6.2 and the deployment floor to 26
  (platform floor raised again on 2026-09-18).

## 2026-06-05 Rust seams and MMR validation

- Added Rust policy-store/reward/fingerprint-block parity and routed the estate
  readers through GLK with a boundary conformance test.
- Validated MMR lambda within [0, 1].

## 2026-06-04 Maintenance adapters and math ownership

- Implemented production maintenance readers/sinks and adapter tests in both
  ports.
- Rewired association-rule and formal-concept-analysis consumers to SubstrateML.

## 2026-06-03 Dreaming estate adapters

- Added co-occurrence building and estate dreaming readers/sinks in both ports,
  with round-trip and integration tests.

## 2026-06-01 Reasoning-lens parity and FDC integration

- Added Swift/Rust structure, topic, preference and prediction lens parity.
- Adopted the LatticeLib rename and FDC-backed EideticLib lookup.

## 2026-05-29 Lattice naming and kit documentation

- Replaced residual MDCC identifiers with lattice terminology in Swift and
  Rust and reconciled kit READMEs to the kit/library split.

## 2026-05-28 Initial ratification checkpoint

- Established the v1.0 ratification/audit-log migration checkpoint and updated
  NeuronKit tests from UnifiedHLC to HLC.


## Earlier entries, moved from NEURONKIT_INTERFACE.md on 2026-11-11

### 5.1.2 -- 2026-11-09

agent-ac2183f8bea3b8af7 (NeuronKit)

### 5.1.1 -- 2026-11-09

agent-a77a11d0091af952c (NeuronKit)

### 5.1.0 -- 2026-11-09

- MINOR. Amends the dreaming seam note to distinguish the GLK 16.1.0 sink,
  which creates or revives dreamed tunnels in both ports, from NeuronKit routing,
  which is not wired; REM-ALPHA still proposes Tunnel candidates.
- No code, test or signature changed. The SPEC is amended to match (5.1.0).

### 5.0.1 -- 2026-11-09

- Duplicate, assertion-free and GLK-decided tests removed in
  both ports. New tests cover the topology, graph-centrality and preference
  report gates, dense-fused low-lexical ranking, smoothed partial-overlap drift,
  and the injected Q-ID -> `qidCompleted` mapping in Swift.
- GLK's tests cover derivation, lineage depth, promote-to-won and merging
  requested drawers. Swift `GLK_COW_02_DisqualifyTests` covers refusal to promote
  a `.discarded` branch; Rust `br6_discard_and_not_tracked_guard` covers refusal
  to promote an untracked branch.
- Promote on `.won`, merge on a terminal or untracked branch, Swift untracked
  promote and drain-once have no test yet in GLK. The branch refusal gaps also
  have no test in NeuronKit.

### 5.0.0 -- 2026-11-05

- MAJOR. Swift `deriveBranch` requires trailing `now: Date`, forwarded unchanged
  to GLK without a default, wall-clock read or overload; Rust is unchanged.
- The branch section and parity row record the source-verified stored-row clocks,
  derive test twins and absent Swift promote and merge stored-time twins. K-811
  is not declared closed. Swift branch source anchors follow the current lines.

### 4.0.0 -- 2026-11-03

- MAJOR. The Swift `promoteBranch` and `mergeDrawers` signatures (branch
  operations section and the branch-operations parity row) take a required
  trailing `now: Date`, after `in`, and forward it unchanged to GLK
  `glkPromoteBranch` and `glkMergeDrawers`. There is no default, no wall-clock
  read and no fallback. Required public parameters are breaking, so the version
  is MAJOR. Swift `promoteBranch` still returns Void (BUG K-426); `mergeDrawers`
  still returns `MergeReport`. The Rust forwards take `now: i64` in epoch
  milliseconds and are unchanged.
- The time note states the boundary guarantee, the Swift-vs-Rust derive `now`
  asymmetry (Swift `deriveBranch` takes no `now`), and the stored-row time limit
  (S-282, K-811, still open downstream; GLK `EncodeIntake.swift:139` drops `now`,
  LocusKit `EstateVerbs.swift:179` and `:205` stamp `filedAt` from `Date()`).
- The parity row names the Rust now-passthrough tests with no Swift stored-time
  twin and the two distinct reasons; it marks BUG K-425 closed at the
  NeuronKit-to-GLK boundary and K-811 open downstream. The Swift line anchors
  for `promoteBranch` and `mergeDrawers` follow the current source.
- The branch section and parity row distinguish Rust's `BranchError` from
  Swift's GLK errors, including `GeniusLocusKitError` branch refusals; both
  wrappers propagate their downstream errors unchanged. The Rust GLK branch
  declaration anchors follow the current source.

### 3.1.6 -- 2026-10-28

- PATCH. The Swift `hybridRecall` signature comment, § 4 and the hybrid
  recall parity row state that Swift forwards an error from its
  recall-tuning and chest-diversity preference reads unchanged, as Rust
  forwards its preference read's error. Those reads fail only with
  `estateNotOpen`, which `recall` raises for the same handle, so no Swift
  test distinguishes them and the Rust test has no Swift twin.
- The Swift `HybridRecall.swift` anchors in § 7 and § 8 follow the current
  source lines (`hybridRecall` :127, `RecallFrameTuning` :326,
  `RecallStream` :378, `shingleSimilarity` :598, first telemetry emit :295).
- No signature change. The SPEC document is amended to match (3.1.6).

### 3.1.5 -- 2026-10-28

- PATCH. The Rust `hybrid_recall` signature comment and § 4 state the call
  order: the `recall` verb runs first and its error returns before any
  preference read, so a stale or quiesced handle fails with `EstateNotOpen`
  or `EstateQuiesced`; the `chest_recall_diversity` read follows only when
  the caller's `chest_diversity` is false, and its error is
  `VerbError::UnderlyingEstateFailure { verb: "preferenceTable" }` when the
  estate has no preference table. 3.1.4 said the read came first and named a
  quiesced or not-open handle as a read error; both are corrected. The Rust
  port does not read the provisioned recall tuning.
- The Swift `hybridRecall` signature comment and § 4 state that its reads run
  before `recall` through `try?`, taking the default on a failed read, and
  that `recall` raises the same `estateNotOpen` while the handle's open state
  does not change concurrently. The hybrid recall parity row says no
  deterministic Swift input tells a forwarded read error from a defaulted one.
- The Rust `hybrid_recall.rs` anchors in § 7 and § 8 follow
  the current source lines (`hybrid_recall` :46, `DrawerRow` :124,
  `RecallFrameTuning` :133, `RecallPage` :174, `rerank` :219,
  `shingle_similarity` :372, first telemetry emit :96).
- No contract, code, test or signature change. The SPEC document is amended
  to match (3.1.5).

### 3.1.4 -- 2026-10-28

- PATCH. The hybrid recall signature blocks and § 4 state the error contract
  (SPEC § 6, C-8). Rust `hybrid_recall` reads the estate preference
  `chest_recall_diversity` only when the caller's `chest_diversity` is false
  and returns that read's `VerbDispatchError` unchanged. Swift `hybridRecall`'s
  provisioned reads fail only with `estateNotOpen`, which its `recall` verb
  raises for the same handle. Neither port returns a result built from a
  defaulted read.
- § 5 lists `hybrid_recall_preference_read.rs` with
  `hybrid_recall_surfaces_preference_read_refusal` and
  `hybrid_recall_skips_preference_read_when_caller_sets_chest_diversity`; the
  hybrid recall parity row names them and why they have no Swift twin.
- No public signature changed. The SPEC document is amended to match (3.1.4).

### 3.1.3 -- 2026-10-27

- PATCH. The autonomic governor parity row pairs the K-327 gc-sweep test across
  ports by name (K-594): Swift
  `k327GCSweepReturnsStaleSignalsRowToNewThroughGovernor`
  (`GovernorGCSweepTests.swift`) and Rust
  `k327_gc_sweep_returns_stale_signals_row_to_new_through_governor`
  (`governor_gc_sweep_tests.rs`). The no-Swift-twin note is removed from the row.
- `NeuronKitTests` declares QueueKit and PersistenceKitSQLite as test-only
  dependencies (SPEC § 3). The Swift library target gains none.
- No public signature changed. The SPEC document is amended to match (3.1.3).

### 3.1.2 -- 2026-10-26

- PATCH. Classification note only. The 2.2.0 entry booked the Rust
  `GovernorReport` field `graph_analytics_fired` as MINOR and additive. That is
  wrong. The Rust struct has only public fields and no `#[non_exhaustive]`, so
  a struct literal written against 2.1.0 stops compiling, and S-174 classifies
  that as a breaking change: MAJOR under VERSIONING.md § 1.1. The 2.2.0 entry
  is not renumbered. The governor-duty feature promotes only in a set that also
  carries NeuronKit 3.0.0, so the breaking field ships under that MAJOR
  (S-175). The 2.2.0 entry is corrected to say so. The SPEC is amended to match
  (3.1.2). No contract, behavior, code, test or signature changed.

### 3.1.1 -- 2026-10-25

- PATCH. Wording only. Internal attribution names, report filenames and
  working-label prefixes are removed from the prose: the session-id rule keeps
  its 8-4-4-4-12 form, equality-only matching and its R-149 and K-79 citations.
  No contract, behavior, version or ruling changed. The SPEC is amended to
  match (3.1.1).

### 3.1.0 -- 2026-10-25

- MINOR. The daemon seam listing (the `DreamingSubstrateReader` and
  `DreamingProposalSink` protocols) is labelled CURRENT IMPLEMENTATION, and the
  `propose` comment states that the current seam has no Tunnel-create method.
  A separate R-284 intended-behavior note records the dreamed-tunnel write
  (one dreamed tunnel for a passing REM-ALPHA candidate, and audited same-id
  unretire of a retired dreamed pair) performed by the GeniusLocusKit dream
  sink. That note is not implemented and adds no method. The SPEC is amended
  to match (3.1.0). No signature, code or test changed.

### 3.0.2 -- 2026-10-25

- PATCH. The partial-recall labels in § 7.5 (Swift and Rust, the struct and
  function blocks) are corrected: the `FingerprintBlock`, `PartialMatch` and
  `partialRecall` / `partial_recall` entries move to § 7.7 (SPEC § 7.7, added in
  3.0.2), and anomaly and drift stay at § 7.5. The concordance anchors for
  `FingerprintBlock` (Swift `PartialRecall.swift:24`, Rust
  `partial_recall.rs:41`) and `PartialMatch` (Swift `PartialRecall.swift:42`,
  Rust `partial_recall.rs:70`) follow the current source lines. No signature,
  code or test changed. The SPEC document is amended to match (3.0.2).

### 3.0.1 -- 2026-10-25

- PATCH. Retires the `mootx01 upgrade` re-key of topology snapshot rows (S-68
  amended). The estate-key text for the topology sink methods is unchanged.
  Lowercase rows are not re-keyed and are not read; nothing migrates them. The
  next snapshot finds no previous snapshot under the uppercase key and re-folds
  (lays out) the map once. Amended sites: the front-matter description, and the
  storage-key sentence in the topology sink section that cites SPEC § 11. The
  SPEC document is amended to match (3.0.1). No code or test changed.

### 3.0.0 -- 2026-10-25

- MAJOR. `distillCluster(input:extractFeatures:renderLimits:)` (Swift) and
  `distill_cluster(input, extract_features, render_limits)` (Rust) take
  `renderLimits` / `render_limits` as a required parameter in both ports; neither
  has a default. Swift `distillCluster(input:)` and Rust `distill_cluster(&i, None)`
  no longer compile. A consumer must change its call, so the change is MAJOR per
  VERSIONING.md §1.1, whether or not an external caller exists today (K-648).
- Relative to 2.6.0, no interface text, code or test changed in this version.
  The 2.6.0 entry below describes the same change.

### 2.6.0 -- 2026-10-25

Booked MINOR in error; rebooked 3.0.0 (K-648).

- The distillation lens takes its render limits from the caller. Swift
  `distillCluster(input:extractFeatures:renderLimits:)` has
  `renderLimits: ReferenceExpansionLimits?` with no default; `extractFeatures`
  is optional with a `nil` default. Rust `distill_cluster(input, extract_features,
  render_limits)` takes `render_limits: Option<ReferenceExpansionLimits>`. The
  type is ContextDistillLib's, and the lens holds no limits of its own.
- The `drawerContent` row is replaced by `distilledText` / `distilled_text`, the
  pipeline output the lens passes through. `uncertain` is documented as
  `0.4 <= confidence < 0.7`, as the pipeline computes it.
- The result's `deltaType` / `delta_type` is the optional `DeltaType` enum
  (`DeltaType?` / `Option<DeltaType>`), not a string.
- The `extractFeatures` default is corrected to `nil` (Swift) and `None` (Rust),
  which selects `hmmFeatureExtractor`.
- ContextDistillLib is a direct dependency of both ports.

### 2.5.2 -- 2026-10-24

- The governor topology sink description names the uppercase hyphenated estate
  UUID storage key shared by both ports and telemetry (K-580, S-68; SPEC § 11),
  and the trait lists its fingerprint loader, optional snapshot loader and
  monitoring gate as well as its writer.
- The topology-output concordance cites the trait declaration and names the
  Swift/Rust key and telemetry twin tests (K-579).
- The governor test-parity cell records why the Rust K-327 signals-row sweep
  test has no Swift twin in NeuronKitTests (K-594), and points to GeniusLocusKit
  coverage of the Swift sweep.
- Rust governor body anchors are corrected; Swift governor anchors are
  verified against current source.

### 2.5.1 -- 2026-10-24

- Governor source anchors, including Rust health-duty wiring, public type and
  cap declarations and the Swift topology-inputs token, are re-verified by
  content against the current line numbers. No contract change.
- PATCH bump required by VERSIONING §5; there is no unreleased-entry exception.

### 2.5.0 -- 2026-10-24

- The Rust governor mints its signals lane through GLK
  `SerialLaneScheduler::for_estate`; the Rust port has no production PersistenceKit
  or QueueKit dependency (K-326 closed). K-97 is narrowed to the Rust DrawerStore
  half and stays open.
- Rust-only pending registration (R-271, MINOR): while `for_estate` returns an
  error the governor retries the lane mint on every tick while registrations are pending; an unregistered governor mints no lane. `register_standing_signal`
  and `register_default_standing_signals` keep their signatures and return a
  governor-minted SignalID for a held spec; replay on mint preserves that ID.
  `open_signal_count` and `signal_status` exclude pending signals. The Swift
  governor has no pending path.
- The Rust gc sweep calls `SerialLaneScheduler::sweep_stale_in_flight` when a
  lane exists (K-327). It never mints a lane to sweep.
- `recall_window_bound` formats its bound with GLK's re-exported `format_iso8601`.

### 2.4.1 -- 2026-10-24

- The estate id rendered as text in Think events and emission tags is uppercase
  hyphenated in both ports, as Swift's `uuidString` (K-566, ruling S-57). Rust
  renders it with `to_string().to_uppercase()`. The estate-string parity note
  and its status-cell mention are removed; the rule is stated once in SPEC
  § 10.1. Session ids are unchanged. The Rust sink, hybrid-recall and governor source anchors point to the current lines.

### 2.4.0 -- 2026-10-24

- Both production `EstateDreamingSink` implementations emit one `think` event
  for each stored proposal from ALPHA `pump`, the event pump, and THETA. The
  concordance and telemetry sections name the sink emitters, stored proposal
  row ids, and epoch-second timestamps (Swift cycle `now`; Rust sink millisecond
  `now` divided by 1000).
- The estate-string parity note records uppercase Swift `uuidString` versus
  lowercase hyphenated Rust UUID without changing either port's encoding.
- Sink and governor source anchors, including the private corpus-growth adapter,
  health-duty installation, governor/report/token declarations and pool cap,
  land on the current source. Earlier changelog entries are untouched.

### 2.3.3 -- 2026-10-24

- Citation and wording corrections only; no contract change. Live `§ 4.x`
  citations are repointed to existing SPEC anchors: ScenarioProfile to § 2
  (caller-supplied `profileID`); context synthesis to C-9; lattice-anchor
  inference to the § 5.1 failure-mode census and C-Det; hybrid recall to
  B-6 and C-8; standalone MMR to § 2 scope; migration benchmark to B-7
  and C-13; tournament ranking to I-16; Bradley-Terry batch MLE to B-5,
  § 6, C-6 and C-Det.
- ScenarioProfile report attachment is caller-supplied at construction
  (Swift `tournamentReport:`, Rust `ScenarioProfile::with_report`), not a
  `saveScenarioProfile` operation. Its report remains runtime-only and
  absent after deserialisation. Its `createdAt` is caller-supplied and
  NeuronKit does not persist it; the Swift listing and the concordance row
  no longer state a stored TEXT column. Earlier changelog entries retain
  their historical section references.
- Concordance source anchors corrected to the current declaration lines:
  `ScenarioProfile` (Swift :24); `RecallFrameTuning`, `RecallStream` and
  `shingleSimilarity` (Swift HybridRecall :310, :362, :582); `mmr_select`
  and `mmr_rank` (Rust :56, :120); the tournament rows (Swift Tournament
  :33, :53, :92, :124, :206; Rust tournament_live :24, :32, :41, :51, :63,
  :109); `LinguisticPipelineMode` (Swift NeuronKit :146); the synthesis
  rows (Swift ContextSynthesizer :21, :72; Rust context_synthesizer :14,
  :27, :65); the benchmark rows (Rust benchmark_live :26, :53; Swift
  BenchmarkScoring :19; Rust benchmark_scoring :16, :43).

### 2.3.2 -- 2026-10-23

- R-265, K-433: the Rust branch forwards (`derive_branch`, `promote_branch`,
  `merge_drawers`) take `now` as an `i64` in epoch milliseconds, the unit of
  LocusKit `Drawer.filed_at` (`packages/kits/LocusKit/rust/src/drawer.rs:25`).
  The 2.3.0 "epoch seconds" statement and its `intake.rs:245-249` authority were
  wrong; the concordance row and the signature anchors follow. No code behaviour
  changed.

### 2.3.1 -- 2026-10-23

- K-425 and K-426 labels: the branch-operations row's Delta and Status cells
  carry BUG K-426 for the Swift `promoteBranch` Void return, and the I-15
  time-parameter note carries BUG K-425 in both documents; the fix for both
  rides K-425. The four Swift refusal tests (terminal and untracked branches)
  are twinned in `BranchBenchmarkTests.swift`, so the row no longer calls
  them Rust-only. The three Rust now-passthrough tests have no Swift twin
  because the Swift GLK verbs take no time parameter (BUG K-425).

### 2.3.0 -- 2026-10-23

- K-286 closed: the Rust port forwards branch operations to GeniusLocusKit in
  `neuron_kit::branch_ops` (`derive_branch`, `promote_branch`, `merge_drawers`).
  The Swift-only branch divergence is removed from the branch-operations
  section and the concordance row. Rust `now` is epoch seconds. Additive
  MINOR: no existing signature changed.
- The branch-operations heading cites SPEC I-15 in place of the nonexistent
  SPEC § 4.3. The Swift anchors in the concordance row are corrected to
  `BranchOps.swift:23`, `:33`, `:47`.

### 2.2.1 -- 2026-10-22

- Governor source anchors re-pointed after the graph-analytics and HNSW reclaim insertions.

### 2.2.0 -- 2026-10-22

- Both governors run the graph-analytics duty and report the HNSW reclaim
  (K-289, K-290). Both `GovernorReport`s carry `graphAnalyticsFired` /
  `graph_analytics_fired` and `hnswReclaimFired` / `hnsw_reclaim_fired`.
  Rust adds the `GraphAnalyticsHandler` alias and the
  `set_graph_analytics_handler` and `set_graph_analytics_cadence_ms` setters.
  The port difference is recorded: Rust calls the handler synchronously on
  the governor thread, Swift runs it as a tracked duty Task.
- Classification (corrected at 3.1.2, S-174 and S-175): the Rust
  `GovernorReport` field `graph_analytics_fired` added here is a breaking
  change, MAJOR under VERSIONING.md § 1.1, not MINOR: the struct has only
  public fields and no `#[non_exhaustive]`, so a struct literal written
  against 2.1.0 stops compiling. This entry is not renumbered; the field is
  carried by 3.0.0. The handler alias and the two setters are additive; no
  other existing signature changed.

### 2.1.0 -- 2026-10-22

- The Rust estate sinks, `EstateDreamingSink` and `EstateMaintenanceSink`,
  hold `now` in epoch milliseconds, and the entries for them say so (R-221,
  K-277). The dreaming sink's `retire_tunnel` keeps seconds; the maintenance
  reader keeps seconds.
- The ScoredLane asymmetry row cites BUG K-155 (R-165 item 4).
- The Rust estate-sink and governor divergence notes cite BUG K-97 (SPEC B-1),
  including the Node-motion estate-read row (SPEC I-18, which the SPEC already
  ties to K-97). No public signature changed.
- Untracked divergence notes now carry ids: BUG K-286 (Branch operations),
  BUG K-287 (StructureGraph visibility), BUG K-289 and BUG K-290 (the
  GovernorReport fields). The Rust THETA basis-retrain row reads Confirmed:
  the inline retrain is the Rust contract (R-228, K-288).

### 2.0.5 -- 2026-10-20

- The package-layout and supporting-type descriptions name the
  `NeuronKitLogging.subsystem` default `com.mootx01.kit`; the concordance
  anchors the enum at `NeuronKitLogging.swift:7`.
- Version aligned with SPEC 2.0.5, whose three divergence notes cite open
  defect K-97. No public signature changed.

### 2.0.4 -- 2026-10-20

- Aligned with SPEC 2.0.4 (K-96): the Rust governor's THETA drift gate
  retrains without a baseline when the vocabulary read fails. The
  `TopologyInputsToken` anchor follows the governor edit. No public signature
  changed.

### 2.0.3 -- 2026-10-20

- Corrected the lens-result and SolverBandit concordance to the code's fields
  in both ports; removed the documentation-error BUG notes. No code signature
  changed, and SPEC § 7.5 already describes these results correctly.
- Replaced `lattice_proximity` with `lattice_anchor_similarity`: Swift's twin
  is internal; Rust exposes the helper through `reduction_signals`, not at
  the crate root.
- Removed `DreamingSubstrateReader.coOccurrenceObservations()` and replaced
  `CoOccurrenceObservation` with `DreamingDecision.Observation`, including
  String keys, Swift `Int` / Rust `i64` attempts and the actual conformances.
  Corrected the decision-core and adjacent result-type source anchors.
- Removed the absent `MaintenancePolicy.fingerprintDriftThreshold`; the
  policy has five fields in both ports.
  Other divergences, including NodeMotion's I-18 note, remain unchanged.

### 2.0.2 -- 2026-10-20

- Aligned with SPEC 2.0.2: the Rust governor's THETA drift gate narrows with
  `i64::try_from`. The `TopologyInputsToken` anchor follows the governor edit.
  No public signature changed.

### 2.0.1 -- 2026-10-20

- Aligned with SPEC 2.0.1: `BranchOps.swift` and `EstateManifestPolicyStore.swift`
  no longer import LocusKit. No public signature changed.

### 2.0.0 -- 2026-10-20

- MAJOR: Rust `CorpusGrowthProbe::maintain_scoped_basis(&mut self, f64)` and
  `CorpusGrowthProbe::reindex(&mut self, f64)` return
  `Result<bool, DreamingError>`; `CorpusGrowthProbe::vocab_anchor(&self)` returns
  `Result<i64, DreamingError>`; `ThetaBasisRetrainHook::retrain(&mut self, f64)`
  returns `Result<bool, DreamingError>`. Swift's async-throws signatures are
  unchanged. `DreamingError::{OperationFailed(String),CoordinatorPoisoned}`
  preserves errors separately from degraded `Ok(false)`.
- InMemory fakes have distinct error/degraded modes; the THETA fake adds
  `degraded()`. Gate and governor error metrics match Swift by name/count.
- `EstatePerformanceHealthDuty::new(coordinator: Arc<Mutex<EstateCoordinator>>,
  handle: EstateHandle)` replaces `new(store, estate_uuid)`. It reads audit
  events through GLK. `MaintenanceCycleReport::health_duty_due: bool` reports
  deferred work from `run_cycle_scoped`; the governor runs it after releasing
  coordinator and maintenance guards. Standalone `run_cycle` executes due
  work, with callers responsible for holding none of the duty's locks.
- Session ids are opaque, equality-only, lowercase hyphenated 8-4-4-4-12
  (R-149 and K-79). The paired Rust test is
  `default_source_stamps_lowercase_hyphenated_uuid`, matching Swift
  `defaultSourceStampsLowercaseHyphenatedUUID`.

### 1.41.0 -- 2026-10-20

- Aligned with SPEC I-1 / I-2 / B-2: the sink surfaces include bounded
  housekeeping, and the LocusKit exception permits read-only substrate value
  types. The interface lists all six dreaming-sink and three maintenance-sink
  methods. The no-Tunnel-creation and no-remediation clauses remain; public
  signatures are unchanged. Rust's storage-boundary BUG remains open in the
  SPEC.
- Two § 2 comments changed (comment text only). The `pruneRecallTraces`
  comment names its call sites, after the reward sweep and OMEGA step 4, in
  place of "BETA", which never calls it. The `updateEnrichmentStatus` comment
  names both outcomes, `qidCompleted` on a resolved retry and `qidProposed` on
  an unresolved one.

### 1.40.1 -- 2026-10-20

- Rust `hybrid_recall` retains epoch-millisecond `now` for the recall verb
  and converts it to epoch seconds at the telemetry stamp, preserving the
  fraction and matching Swift. PATCH: a stamp-value correction to the
  documented contract, with no signature or normative contract change.
- Recall emitter anchors use metric-name lines; Rust recall concordance
  anchors follow the conversion comment's line shift. The Rust regression
  and existing Swift caller-time test pin all three stamps to the same instant.

### 1.40.0 -- 2026-10-20

- Swift `ReductionCandidate.from(hit:coarseRank:nodeNames:)` replaces
  `from(hit:coarseRank:)`. `room` is now the room's display name, resolved
  from the drawer's `parentNodeId` through the `nodeNames` map (node id →
  wing and room names, the shape `GeniusLocusKit.resolveNodeNames` returns);
  a missing id and an unhydrated hit give `""`. This matches Rust `from_hit`.
  The § 7 Known divergence (BUG) on `ReductionCandidate.room` is closed.
- Source-line anchors on the § 7 reduction rows are resynced to the code
  (Swift anchors shift with the new signature; stale Rust anchors corrected).
- CognitionKit callers of the old signature (`PreciseRecall`, `ConnectedRecall`,
  `TemporalRecall`) move to the new one within CognitionKit.

### 1.39.0 -- 2026-10-19

- Rust `EstatePerformanceHealthDuty` (`new(store, estate_uuid)`, `PAGE_SIZE`,
  `MAX_PAGES`) added and installed by the Rust governor; the § 7 "no Rust estate
  duty" asymmetry and the § 12.6.2 BUG note are closed.
- Rust `DreamingDaemon::run_cycle_for_kind` added; the § 3 BUG note and the
  Swift doc comment naming it are now true. Rust `KG_FACT_GROUP_CAP` added in
  `graph_centrality`; the § 7 BUG note is closed.
- Rust emits the `neuronkit.dream.*` and `neuronkit.perf_health.*` metrics
  (§ 12 emit sites); new crate-visible producers `report_scoped_basis_degraded`,
  `report_theta_retrain`, `report_theta_retrain_skipped`. The three
  `*_error` metrics for the `bool` probe and hook seams remain Swift-only (closed by 2.0.0).
- The Rust default dreaming session id is `Uuid::new_v4().hyphenated()`
  (lowercase, hyphenated), no longer `.simple()`. Forward-only: ids already
  persisted in audit markers are not rewritten.
- The Rust maintenance reader (`EstateMaintenanceReader`) computes drawer ages
  through `age_seconds_since`, which widens the caller's epoch-seconds `now` to
  milliseconds before subtracting the store's epoch-ms `filed_at` /
  `tombstoned_at`. The decay and expunge scans now see real ages; the mixed-unit
  subtraction had clamped every age to 0.
- Source anchors for the Rust graph-centrality rows corrected.
- Concordance anchors re-verified against the declarations for every file this
  release changed: the `maintenance_cycle.rs`, `lib.rs` and `dreaming_cycle.rs`
  rows and the `DreamingDaemon.swift` `runCycleForKind` anchor corrected, and
  the Rust cell of the performance-health duty row now names
  `EstatePerformanceHealthDuty` as the Swift cell does. The three dream
  telemetry producers are `pub(crate)` (no caller outside the crate), so their
  signatures above are declared `pub(crate)`.

### 1.38.0 -- 2026-10-19

- Required caller-owned `sessionID` / `session_id` on every dreaming-cycle entry
  (including Swift kind dispatch and Rust probe dispatch), forwarded unchanged
  to audit brackets and persisted by Rust `EstateDreamingSink`.
- Swift governor init adds `sessionIDSource` after `clock`; Rust adds
  `with_session_id_source` and its private source, with sanctioned outermost
  real-identity defaults and one source invocation per dreaming call.
- Required caller time on BT, learned preference, Rust preference-score
  production and Swift hybrid recall; samples use it as `ts`, not the stopwatch.
- Examples, source anchors and SPEC aligned; V1-V10 contract tests cover both ports.

### 1.37.0 -- 2026-10-19

- Swift `NodeMotionLens.run` / `anomaly` require `now` and expose
  `MOOTx01Error.invalidRowID(rowID:)` before any estate read.
- Swift `ScenarioProfile.init` requires `profileID`.
- Swift `DreamingProposalSink.propose(_:now:)` carries cycle time into the
  production sink's `.think` event; all NeuronKit conformers use the signature.
- Rust `AutonomicGovernor::with_clock` configures the private shared clock for
  the run loop and subsequently built maintenance closures; constructors keep
  their signatures and default to the system clock.
- Error and concordance tables distinguish Swift-only row-ID validation and
  the ports' dreaming clock seams; node-motion anchors refreshed. SPEC aligned.

### 1.36.1 -- 2026-10-18

The 1.2.0 changelog entry no longer carries an internal review ID; no contract change.

### 1.36.0 -- 2026-10-16

Added "Governor change watermarks": both ports read the change watermark
before loading inputs and store the pre-load value; Swift public signatures
unchanged, seams internal. Version aligned with NEURONKIT_SPEC 1.36.0.

### 1.35.1 -- 2026-10-16

Correction only, no surface change. The § 5 suite list and the § 7 concordance
rows name `BranchBenchmarkTests.swift` (renamed from
`NK_BR_01_BranchBenchmarkTests.swift`). The cleanup removed the dead
governor stub, dropped "planned-hardening" from log strings and renamed tests
by behaviour in both ports.

### 1.35.0 -- 2026-10-16

Stop and join added to both ports. Rust (additive): `GovernorStop` (`Clone`,
`Default`; `new`, `from_flag`, `stop`, `is_stopped`, `wait_timeout`),
`GovernorThread` (`stop_signal`, `stop`, `is_finished`, `join`,
`stop_and_join`, `Drop` signals stop), `AutonomicGovernor::stop_signal`,
`loop_tick_counter`, `spawn`, `spawn_with_before_tick`. `stop()` now wakes the
inter-tick sleep. The run loop checks the stop between ticks, never mid-tick.
After a stop request no new duty Task starts. Existing signatures are unchanged. Swift: `requestStop()`, `isStopRequested`,
`stop() async` and `inFlightDutyCount` on the `AutonomicGovernor` actor;
`run()` keeps its signature. Rules are in NEURONKIT_SPEC "Governor stop and
join".

### 1.34.0 -- 2026-10-14

Interface synced to the code in both ports (spec-sync). The version number
moves 1.31.1 -> 1.34.0 to align with NEURONKIT_SPEC under the
one-version-per-kit rule; no 1.32.x or 1.33.x of this document was issued.

- § 1 layout: lists every Swift source file and every Rust module in the
  `lib.rs` module list; `hmm_extract` / `is_year` described as private
  helpers; the Rust paragraph now states the real dependency set and that the
  Rust port ships the daemons, `mmr_rank`, `benchmark_live`,
  `tournament_live` and `autonomic_governor`, with only branch operations
  Swift-only.
- § 2: dreaming seams gain `drainDreamingWindow`, `dreamedActiveTunnels`,
  `pruneRecallTraces`, `retireTunnel`, `dreamCycleWillStart`,
  `dreamCycleDidEnd`; `DreamingPolicy.eventObservationThreshold`; the full
  `DreamingDaemonState`; `SolverBandit`, `RemCycleKind` / `RemCycleEntry` /
  `remCycleTable`, `HNSWGraphMaintenance`; `CorpusGrowthProbe` in both ports
  with `maintainScopedBasis`; Rust blocks for the benchmark/tournament types,
  dreaming seams and maintenance seams; `MaintenanceProposalSink.updateEnrichmentStatus`;
  Q-ID and node-invariant counters on `MaintenanceCycleReport`; corrected
  `AutonomicGovernor.init`, `GovernorReport` field asymmetry,
  `TopologyInputsToken` and `GovernorTopologySink` in Rust;
  `compute_centrality_scores` signature; `ReductionCandidate` / `ReductionQuery`
  `qid` and `filedAt` fields and Rust `from_hit(node_names)`; `NodeMotion`
  `EntryUUID`; `NeuronKitLogging`, `ScoredLane`, `QueryDateWindow`,
  `TimingDerivation`.
- § 3: `hybridRecall` `cueTerms` / `scoredLane`; Rust `hybrid_recall` /
  `rerank` `cue_terms`; Rust `mmr_rank` / `mmr_select`; `shingleSimilarity`;
  Rust `benchmark`, `run_tournament`, `rank_tournament`; full `DreamingDaemon`
  initializer and method set (both ports); `dreamingDaemon(bandit:)`;
  `registerDreamingPolicy(eventObservationThreshold:)`;
  `MaintenanceDaemon.init(performanceHealthDuty:)` and the Rust daemon
  methods; `keystones` / `constellations` take estate + time; `complexity`
  defaults; Rust `reduce_late` is sync and infallible.
- § 4: `tooManyCompetitors` / `TooManyCompetitors` in both ports; the Rust
  untyped error surfaces (`Box<dyn Error>`, `Result<_, String>`).
- § 5: `make test-one` commands; the real Swift suites and Rust test files.
- § 7: concordance rebuilt with code-checked `file:line` anchors and real
  test files; rows added for every public type that lacked one; port
  asymmetries and BUGs marked in the Status column.
- § 8: Rust `hybrid_recall` emits the recall metrics; full emit-site table;
  manifest meta keys are not metrics.
- § 9: `epoch_to_iso8601` takes epoch milliseconds.
- Known divergences (BUG) recorded, surface kept: `coOccurrenceObservations()`
  and `CoOccurrenceObservation`; `lattice_proximity`;
  `MaintenancePolicy.fingerprintDriftThreshold`; `NodeMotionLens` `now: Date = Date()`
  defaults; no Rust `run_cycle_for_kind`; `ReductionCandidate.room` value
  differs by port; Rust maintenance sink and governor reach below the GLK
  verb surface (SPEC B-1).
- Documented members absent from code are retained beside the code's real
  shape with Known divergence (BUG) notes (§ 7 rows for `MomentSignatureResult`,
  `WindowRank`, `DominantPeriod`, `ComplexityResult`, `CalibratedValue`,
  `SolverBandit`, the Rust `kgFactGroupCap`, and the § 8 `hybrid_recall::rerank`
  emit site), not replaced.

### 1.31.1 -- 2026-10-13

Changelog wording: process references removed. No contract change.

### 1.31.0 -- 2026-10-07

`.decay` / `decay`: the decay category scans live Cluster-A drawers other than accepted ones (SPEC 1.33.0 B-4a). No signature changes.

### 1.30.0 -- 2026-09-30

`ScoredLane` gains `door: String?` (defaulted `nil`) and `init(frame:queryText:traceLimit:scoring:door:)`; `hybridRecall` passes it as the scored request's `GLKRecallRequest.door` (SPEC 1.32.0). Existing callers compile unchanged.

### 1.29.1 — 2026-09-28 — 2026-09-28

Removed links to private lab records and lab/test commentary; the contract text is unchanged.

### 1.29.0 — 2026-09-23

Document GLK-owned eligibility/input/report composition without adding NeuronKit protocol requirements.

### 1.28.0 (2026-09-18)

- `RecallFrameTuning.chestDiversity` / `chest_diversity` (ADR-027 D3).

### 1.27.0 (2026-09-17)

F11 security-hardening fix (skipped retraining advancing the vocabulary
baseline): `CorpusGrowthProbe.reindex(now:)` and
`ThetaBasisRetrainHook.retrain(now:)` (Swift; § "CorpusGrowthProbe" and §
"ThetaBasisRetrainHook") now return `@discardableResult ... -> Bool`
instead of `Void`: `true` on a completed retrain, `false` on a DEGRADED
one. `DreamingDaemon`'s ALPHA and THETA callers advance
`lastReindexVocab` only on `true`. The Rust production path
(`bounded_retraining::reindex_with_settings`, called directly from
`AutonomicGovernor`, not through a protocol seam) carries the matching
`Result<bool, CorpusKitError>` change; the Rust-only
`ThetaBasisRetrainHook` trait in `dreaming_cycle.rs` is a test seam and is
unaffected.

### 1.26.0 (2026-09-15)

Updated the security repair contract and cross-port API guarantees above.


### 1.25.0 -- 2026-09-15

Corrected the two manifest-backed policy-store comments: they use
`kit.meta(in:key:)` and `kit.setMeta(in:key:value:)` with an
`EstateHandle`; they do not obtain a raw estate accessor.

### 1.24.0 -- 2026-09-14

Maintenance engine surface as shipped in both ports: `MaintenanceCategories`
(`.tombstone` / `.decay` / `.byReference` / `.all`; Rust bool struct with
`ALL`), `MaintenanceDaemon.due(now:)`,
`triggerMaintenanceCycle(now:categories:)` and the Rust `run_cycle` /
`run_cycle_scoped` pair. `registerMaintenancePolicy` and
`MaintenanceCycleReport` drop the fingerprint-drift and forbidden-combination
fields; `MaintenanceSubstrateReader` reads `qidPendingDrawers(limit:)` and has
no fingerprint-baseline read; the fingerprint-drift observation type and its
concordance row are gone and a categories row is added. `GovernorReport.maintenanceFired` is gone: the governor
constructs the daemon but its tick does not pump it; the GeniusLocusKit
maintenance-family standing signals drive one category each.

### 1.22.0 -- 2026-09-13

`DrawerRowMeta` (Rust): added `parent_node_id: String` and `provenance: i64`
fields; the three-field form in 1.21.0 was drift. `synthesize` (Swift):
`maxKeyInsights: Int = 3` parameter documented; was missing. `synthesize`
(Rust): `max_key_insights: usize` parameter documented; was missing. Added
`make_key_insights` to the Rust interface block: `pub fn
make_key_insights(rows, meta, max_count)`: first-line excerpts from
provenance-admissible rows; missing meta entries fail closed. The comment
"empty meta => every row treated as DrawerRowMeta::default()" removed;
accurate only for `make_summary` and `currently_believed_rate`, never for
`make_key_insights`.

### 1.21.0 -- 2026-09-07

`HNSWGraphMaintenance` (Swift protocol / Rust trait): `rebuildFloatIndex(now:)`
/ `rebuild_float_index` and `compactFloatIndexTombstones(now:)` /
`compact_float_index_tombstones` are requirements only under the
`WholeRecordDense` trait (`MOOTX01_WHOLE_RECORD_DENSE`) / the
`whole-record-dense` cargo feature; `reclaimSupersededGenerations(now:)` /
`reclaim_superseded_generations` stays in every build.
`InMemoryHNSWGraphMaintenance.rebuild_calls` / `compact_calls` follow the
feature. `CompositionGrid.all` / `composition_grid::all()` list `dense-fused`
only in that build; `CompositionGrid.named("dense-fused")` resolves to the
default composition otherwise. The NeuronKit package declares the
`WholeRecordDense` trait.

### 1.20.0 -- 2026-09-05

Encoder Rerank Program: adornments dark. `ContextSynthesizer.synthesize`
loses the `activeAdornments` parameter both ports. Swift signature:
`synthesize(from:estate:maxKeyInsights:)`. Rust signature:
`synthesize(page, meta, max_key_insights)` (3 args, no adornment map).
`autonomic_governor::register_default_standing_signals` loses
`adornment_cycle` parameter (passes `None` to downstream). `HybridRecall`
`DrawerRow` doc updated: adornments dark, synthesis uses first-line excerpts.

### 1.19.0 -- 2026-09-04
Cross-reference updated: VECTORKIT_SPEC.md and VECTORKIT_INTERFACE.md renamed to SYNAPSEKIT_SPEC.md and SYNAPSEKIT_INTERFACE.md; VectorKit renamed to SynapseKit throughout. No behavioral changes.

### 1.18.1 -- 2026-08-26

Hedging-vocabulary sweep (ruling 2026-08-25): normative prose now states facts as facts. No contract change.

### 1.18.0 -- 2026-08-23

Validators moved to AdornmentLib.

**Removed:** `MarkerValidators` enum (previously Swift-only in NeuronKit),
`MarkerValidationFunctions` struct, and all `MV-*` public constants. These
were renamed `AdornmentValidators` / `AV-*` and moved to the new
`AdornmentLib` package. Callers that previously imported NeuronKit for
validators must import AdornmentLib instead.

**Rust:** `marker_validators` module removed from NeuronKit rust crate;
moved to `adornment_lib` crate as `adornment_validators` module.

### 1.17.0 -- 2026-08-20

W4 optimizer-owned recall tuning surface in NeuronKit (both ports).

**Swift additions:**

- `NeuronKit.CompositionGrid.named(_:applyingTuning:)`: new overload of the
  existing `named(_:)` function. Accepts a `RecallTuningManifest` (from
  `GeniusLocusKit`) and overrides `mmrLambda` on MMR compositions when the
  manifest is non-default. Non-MMR compositions are returned unchanged.
  Spec-default tuning returns the same composition as `named(_:)` exactly.

- `NeuronKit.HybridRecall` (hybridRecall function): now reads the estate's
  `"recall_tuning"` manifest key when the caller passes `.default` tuning.
  If the manifest is non-default, a `RecallFrameTuning` is constructed from
  the manifest's four fields and used for the recall frame. Explicit
  (non-default) caller tuning bypasses the manifest read entirely (caller-
  explicit > provisioned > spec-default precedence, mirroring lane weights).

**Rust additions:**

- `composition_grid::named_with_tuning(name: Option<&str>, tuning: &RecallTuningManifest) -> ReductionComposition`: mirrors Swift `named(_:applyingTuning:)`.

No existing public signatures change; all additions are purely additive.

### 1.12.0 -- 2026-08-14

- `PerformanceHealthDuty` protocol (Swift) / trait (Rust): 24 h
  timing-derivation health duty seam for `MaintenanceDaemon`. Injected via
  nil-defaulted `performanceHealthDuty` parameter (Swift) / `with_duty()`
  builder (Rust). `EstatePerformanceHealthDuty` production adapter (Swift,
  pages `GeniusLocusKit.auditEvents`, pageSize=2 000, maxPages=10).
  `MaintenanceDaemonState` gains `lastPerformanceHealthAt` /
  `performanceHealthWatermarkMs` (Swift: `decodeIfPresent` backward compat;
  Rust: `#[serde(default)]`). `AutonomicGovernor` wired.
  See NEURONKIT_SPEC § 12.6.2 and
  `docs/decisions/DECISION_OBSERVER_AGGREGATION_2026-08-14.md`.

### 1.11.0 -- 2026-08-13

- `ThetaBasisRetrainHook` protocol (Swift) + trait (Rust): THETA-gate daily
  corpus basis-retrain seam. `EstateThetaBasisRetrainHook` production adapter
  (Swift, GLK-bound). `DreamingDaemon.init` gains `thetaRetrainHook: (any
  ThetaBasisRetrainHook)? = nil` (nil-default; all existing callers unaffected).
  Rust: `InMemoryThetaBasisRetrainHook` test fake + `run_theta_cycle_with_hook`
  method. See NEURONKIT_SPEC § 12.6.1.

### 1.10.0 -- 2026-08-13

- Timing derivation (C3+A6): Swift `TimingAuditEvent` (verb,
  `physicalTimeMs`, `rowID: UUID`, `reason?`) and
  `deriveTimings(events:sinceExclusiveMs:) -> TimingDerivation`
  (`ingestExactMs`, `ingestBulk`, `cycleVectorMs`, `cycleNovelMs` +
  `cycleNovelUnbounded`, `cycleDreamtMs` + `cycleDreamtUnbounded`,
  `watermarkMs`); Rust twin `timing_derivation::{TimingAuditEvent,
  TimingDerivation, derive_timings}` (`row_id: String`). Pure engine, no
  storage deps: callers map their port's audit-event type and keep the
  watermark. Tests: Swift `TimingDerivationTests` (5) and the mirrored
  Rust module tests (5).

### 1.9.0 -- 2026-08-13

- `DreamingProposalSink` gains A3 lifecycle hooks with default no-ops:
  `dreamCycleWillStart(sessionID:now:)` / `dreamCycleDidEnd(sessionID:now:)`
  (Rust: `dream_cycle_will_start` / `dream_cycle_did_end`, infallible per
  the sync-port convention). The daemon mints one session id per cycle
  and calls start before step 1 and end after the cycle's last write.
  `EstateDreamingSink` overrides both to seal `dreamStart`/`dreamEnd`
  audit markers through the GLK seam; test fakes compile unchanged.

### 1.8.0 -- 2026-08-06

- New public `ScoredLane` (frame, queryText, traceLimit);
  `hybridRecall(_:handle:on:tuning:cueTerms:scoredLane:)` gains the
  defaulted `scoredLane` parameter (nil = single-lane behavior).

### 1.7.0 -- 2026-08-06

- `ContextSynthesizer.synthesize(from:estate:)` gains defaulted
  `maxKeyInsights: Int = 3` (Rust `synthesize` gains the positional
  param): bounds excerpted keyInsights rows; cue-grounded callers pass
  their post-rank cap so every ranked survivor is visible.
- `HybridRecallEngine.rerank` caches per-drawer shingle sets and
  memoizes pairwise similarities (output bit-identical; the selection
  loop's ~n³/6 evaluations measured 181 s over a 250-drawer pool).

### 1.6.0 -- 2026-08-06
`HybridRecallEngine.rerank` gains `cueTerms: [String] = []`. Added to § 3 Functions.
When non-empty the L-lexical lane ranks by distinct-cue-term-match count descending;
empty `cueTerms` is bit-identical to the previous output. Rust port mirrors Swift.

### 1.5.0 -- 2026-07-16
Audit pass: added all surface items shipped since 1.4.0 that were absent
from the doc. Additions:

- **1.16.0 (2026-08-20)**: ReductionQuery.init(text:udcCode:qid:) and ReductionCandidate `qid` field (additive, default unanchored); latticeAnchorSimilarity replaces latticeProximity; QIDClosureAdjacency provider (Rust twins: lattice_anchor_similarity, QIDClosureAdjacency).

- **v1.15.0 (2026-08-20)**: `isDateSeekingQuery(_:) -> Bool` (Rust `is_date_seeking_query`); `ReductionCandidate.filedAt: Date?` (Rust `filed_at: Option<i64>`, epoch ms), populated body-free from the hit drawer.

- **v1.14.0 (2026-08-19)**: `paddedWindow(_:days:) -> QueryDateWindow` (days <= 0 returns the window unchanged); Rust `padded_window(&QueryDateWindow, i64)` and `shift_iso_day(&str, i64)`.

- **v1.13.0 (2026-08-19)**: QueryDateWindow surface: `parseQueryDateExpression(_:) -> QueryDateParse` (.none/.anchored([QueryDateWindow])/.monthOnly), `expandMonthOnly(month:matchedText:years:)`, `windowContains(_:eventTime:)`; Rust twins in neuron_kit::query_date_window.

- **§ 1 layout**: added `BenchmarkScoring.swift`, `Lenses/NodeMotion.swift`,
  `Lenses/QueryPrecision.swift`, `Dreaming/CorpusGrowthProbe.swift`,
  `Governor/AutonomicGovernor.swift`, `Governor/GraphCentralityProducer.swift`,
  `Governor/PreferenceProducer.swift`, `Reduction/ReductionSignals.swift`,
  `Reduction/ReductionComposition.swift`, `Reduction/CompositionGrid.swift` (Swift);
  `benchmark_scoring.rs`, `query_precision.rs`, `reduction_signals.rs`,
  `reduction_composition.rs`, `composition_grid.rs`, `graph_centrality.rs`,
  `preference_producer.rs`, `autonomic_governor.rs`, `governor_topology_sink.rs`,
  `diffusion/node_motion.rs`, `diffusion/node_anomaly.rs` (Rust).
- **§ 2 types**: `BenchmarkScoring` + nested `Score`; `CorpusGrowthProbe` /
  `EstateCorpusGrowthProbe`; `NodeMotion`, `NodeAnomaly`, `NodeMotionLens`;
  `ReductionCandidate`, `ReductionQuery`, `ReductionSignal`, `WeightedSignal`,
  `ReductionComposition`; `CompositionGrid`; governor types: `AutonomicGovernor`,
  `GovernorReport`, `TopologyInputsToken`, `GraphCentralityCache`,
  `GraphCentralityAdjacency`, `PreferenceCache`, `PreferenceOutcomes`.
- **§ 3 functions**: `NeuronKit.queryPrecision`, `hasDistinctiveTokens`,
  `containmentSatisfied`; `NeuronKit.reductionScore`, `reduce`, `reduceLate`.
- **§ 7 concordance**: corrected rows for Reduction candidate, Reduction query,
  Reduction signal (was misdescribed as a signal vector struct; it is an enum of
  signal-case names), Reduction composition, and Weighted signal (was marked
  Rust-only; Swift also has `WeightedSignal` as a public struct). Added 21 new
  concordance rows covering the diffusion lens, query-precision helpers, reduction
  pipeline functions, composition grid, benchmark scoring, governor types, and
  corpus-growth probe.

### 1.4.0 -- 2026-06-25
Rust dreaming-daemon parity (closes the 1.3.0 port differences). The Rust
`DreamingDaemon` now holds the Thompson-Sampling `SolverBandit` and observes
reward + re-selects the trigger mode each cycle (NEURONKIT_SPEC § 3.4), matching
the Swift Brain algorithm; `DreamingPolicyStore` gains `load_bandit`/`save_bandit`
(default impls) and the manifest store persists the bandit under
`neuronkit.dreaming.bandit`. The Rust `MaintenanceDaemon` now owns the audit-check
cadence (`last_audit_check_epoch_secs` ≡ Swift `lastAuditCheckAt`, gated by
`audit_check_interval_ms`), so `MaintenanceDaemonState` matches the Swift shape.
Both ports are now structurally equal: same daemon algorithms, same persisted
state. (Supersedes the 1.3.0 note about Rust holding no bandit.)

### 1.3.0 -- 2026-06-25
F6 / the daemon-state persistence contract: manifest-backed daemon persistence. `DreamingPolicyStore` and
`MaintenancePolicyStore` gain `loadDaemonState`/`saveDaemonState` seams (default
no-op) plus the `DreamingDaemonState` / `MaintenanceDaemonState` codable carriers;
new `EstateManifestDreamingPolicyStore` / `EstateManifestMaintenancePolicyStore`
persist policy, bandit (dreaming), and daemon cycle state to the estate manifest
via `Estate.meta/setMeta` (Rust: through `DrawerStore::get_meta/set_meta`). The
production `AutonomicGovernor` wires the manifest-backed stores; daemons load state
on start and save after each cycle, so a restart resumes the prior run's
idempotency/cycle memory. Both ports. (Rust dreaming store is policy+state only:
the Rust dreaming daemon holds no bandit, a pre-existing port difference.)

### 1.2.0 -- 2026-06-22
Rust parity: added `hybrid_recall()` GLK entry point (§4.1, B-1 compliant)
with 3 telemetry metrics. Updated `EstateDreamingSink` parity row: now
`EstateDreamingSink<'a>` binding GLK coordinator (was generic over DrawerStore).

### 1.1.0 -- 2026-06-19
Added distillation lens surface: `NeuronKit.hmmFeatureExtractor` (production
HMM-tagger-backed `FeatureExtractor`, both ports), `NeuronKit.distillCluster`
(lens projection with HMM default), `DistillationLensResult`, `InjectionDepth`.
Added §Distillation lens section. Updated §1 package layout for both ports.
Added Rust `src/hmm_feature_extractor.rs` entry: the HMM distillation
feature extractor.

### 1.0.0 -- 2026-06-14
Established under VERSIONING.md: version number removed from the filename; front matter normalized; baselined at 1.0.0.

### 1.8.1 -- 2026-08-06
Annotation: `hybridRecall(_:handle:on:tuning:cueTerms:scoredLane:)`, the
`scoredLane: ScoredLane?` parameter is now documented as the public composition
seam for caller-supplied secondary scoring passes. First consumer: the
`session_hybrid` ShapedRecall path in CognitionKit (W1-session-hybrid).

### 1.20.1 -- 2026-09-06

Corrected the distillation lens consumer description. Inline text hydration
uses the separate compression library.

## Earlier entries, moved from NEURONKIT_SPEC.md on 2026-11-11

### 5.1.0 -- 2026-11-09

- MINOR. Amends § 1, I-1, B-2 and § 12 to distinguish the GLK 16.1.0 sink,
  which creates or revives dreamed tunnels in both ports, from NeuronKit routing,
  which is not wired; REM-ALPHA still proposes Tunnel candidates.
- No code, test or signature changed. The INTERFACE document is amended to match (5.1.0).

### 5.0.1 -- 2026-11-09

- Duplicate, assertion-free and GLK-decided tests removed in
  both ports. New tests cover the topology, graph-centrality and preference
  report gates, dense-fused low-lexical ranking, smoothed partial-overlap drift,
  and the injected Q-ID -> `qidCompleted` mapping in Swift.
- GLK's tests cover derivation, lineage depth, promote-to-won and merging
  requested drawers. Swift `GLK_COW_02_DisqualifyTests` covers refusal to promote
  a `.discarded` branch; Rust `br6_discard_and_not_tracked_guard` covers refusal
  to promote an untracked branch.
- Promote on `.won`, merge on a terminal or untracked branch, Swift untracked
  promote and drain-once have no test yet in GLK. The branch refusal gaps also
  have no test in NeuronKit.

### 5.0.0 -- 2026-11-05

- MAJOR. Swift `deriveBranch` requires trailing `now: Date`, forwarded unchanged
  to GLK without a default, wall-clock read or overload; Rust is unchanged.
- I-15 records snapshot filing and event-time preservation, the derive test
  twins, and the source-verified promote and merge capture paths. Swift
  stored-time twins for promote and merge remain absent; K-811 is not closed.

### 4.0.0 -- 2026-11-03

- MAJOR. § 4, I-15: the Swift `promoteBranch` and `mergeDrawers` take a
  required trailing `now: Date`, after `in`, and forward it unchanged to GLK
  `glkPromoteBranch` and `glkMergeDrawers`. There is no default, no wall-clock
  read and no fallback. Required public parameters are breaking under
  VERSIONING.md § 1.1, so the version is MAJOR. The Rust forwards already carry
  `now: i64` in epoch milliseconds and are unchanged. Swift `deriveBranch` is
  unchanged, and no return type changes; the Swift promote return stays Void
  (BUG K-426).
- The I-15 clock note records the boundary guarantee and its asymmetry (Swift
  derive takes no `now`, Rust derive does), and BUG K-425 is closed at the
  NeuronKit-to-GLK boundary.
- The I-15 limit names the downstream stored-row time defect (S-282, K-811):
  GLK's row-only capture (`EncodeIntake.swift:139`) drops `now`, and LocusKit's
  `EstateVerbs.swift:179` and `:205` stamp `filedAt` from `Date()`. That fix
  belongs to the LocusKit and GLK lanes and is still open; this version does
  not close K-811 and promises no stored-row time equality on the current base.
- Swift stored-time twins of the Rust now-passthrough tests are not added.
  The existing `BranchBenchmarkTests` callers now pass a fixed instant, and
  they exercise behaviour, not the stored time.

### 3.1.6 -- 2026-10-28

- PATCH. § 6, the forwarded-verb-error row and C-8 state that Swift
  `hybridRecall` forwards an error from its recall-tuning and
  chest-diversity preference reads unchanged, as Rust forwards its
  preference read's error. Those Swift reads fail only with
  `estateNotOpen`, which `recall` raises for the same handle, so no Swift
  test distinguishes the two; the Rust test covers the forwarding.
- The § 10 Swift telemetry anchors follow the current `HybridRecall.swift`
  lines (:295, :301, :307).
- No signature change. The INTERFACE document is amended to match (3.1.6).

### 3.1.5 -- 2026-10-28

- PATCH. § 6 states the order of hybrid recall's estate calls in each port.
  The Rust `hybrid_recall` calls the `recall` verb first, so a stale or
  quiesced handle fails there with `EstateNotOpen` or `EstateQuiesced`; only
  then, and only when the caller's `chest_diversity` is false, does it read
  the `chest_recall_diversity` preference and forward that read's error,
  which is `VerbError::UnderlyingEstateFailure { verb: "preferenceTable" }`
  when the estate has no preference table. 3.1.4 placed the read before
  `recall` and named a quiesced or not-open handle as a read error; both are
  corrected. The Rust port does not read the provisioned recall tuning.
- § 6 states that Swift `hybridRecall` reads the recall tuning and the
  preference before `recall` through `try?`, taking the default on a failed
  read; the call fails with recall's same `estateNotOpen` while the handle's
  open state does not change concurrently. No deterministic Swift input
  tells a defaulted read from a forwarded one. The forwarded-verb-error row
  and C-8 carry the same qualification.
- The § 10 Rust telemetry anchors follow the current `hybrid_recall.rs`
  lines (:96, :102, :108).
- No contract, code, test or signature change. The INTERFACE document is
  amended to match (3.1.5).

### 3.1.4 -- 2026-10-28

- PATCH. § 6 states that hybrid recall never replaces an error from a
  provisioned read with a default result. The Rust `hybrid_recall` reads the
  estate preference `chest_recall_diversity` only when the caller's
  `chest_diversity` is false and returns that read's `VerbDispatchError`
  unchanged. In Swift the provisioned reads fail only with `estateNotOpen`,
  which the `recall` verb raises for the same handle. The forwarded-verb-error
  row names hybrid recall and `VerbError.underlyingEstateFailure`.
- C-8 is corrected: hybrid recall itself resolves the estate preference into
  the chest-diversity flag when the caller leaves it false. GeniusLocusKit
  does not resolve it.
- No public signature changed. The INTERFACE document is amended to match
  (3.1.4).

### 3.1.3 -- 2026-10-27

- PATCH. The K-327 gc-sweep test has a Swift twin in `NeuronKitTests` (K-594).
  Swift `k327GCSweepReturnsStaleSignalsRowToNewThroughGovernor` pairs by name
  with Rust `k327_gc_sweep_returns_stale_signals_row_to_new_through_governor`.
  The Swift test seeds one claimed signals row on a SQLite estate with a queue
  sibling (in flight 1), runs a real governor tick that fires the gc sweep, and
  after stop joins finds no row in flight and one row pending. The Rust test
  asserts the same pending count.
- § 3 names the test-only dependencies: `NeuronKitTests` declares QueueKit and
  PersistenceKitSQLite. The Swift library target gains no dependency; B-1 is
  unchanged.
- No public signature, contract or production behavior changed. The INTERFACE
  document is amended to match (3.1.3).

### 3.1.2 -- 2026-10-26

- PATCH. Classification note only. The 2.2.0 entry booked the Rust
  `GovernorReport` field `graph_analytics_fired` as MINOR and additive. That is
  wrong. The Rust struct has only public fields and no `#[non_exhaustive]`, so
  a struct literal written against 2.1.0 stops compiling, and S-174 classifies
  that as a breaking change: MAJOR under VERSIONING.md § 1.1. The 2.2.0 entry
  is not renumbered. The governor-duty feature promotes only in a set that also
  carries NeuronKit 3.0.0, so the breaking field ships under that MAJOR
  (S-175). The 2.2.0 entry is corrected to say so. The INTERFACE document is
  amended to match (3.1.2). No contract, behavior, code, test or signature
  changed.

### 3.1.1 -- 2026-10-25

- PATCH. Wording only. Internal attribution names, report filenames and
  working-label prefixes are removed from the prose: the session-id rule keeps
  its 8-4-4-4-12 form, equality-only matching and its R-149 and K-79 citations,
  and the commit and fix identifiers are kept. No contract, behavior, version
  or ruling changed. The INTERFACE document is amended to match (3.1.1).

### 3.1.0 -- 2026-10-25

- MINOR. Records the R-284 dreamed-tunnel write contract as an intended
  contract, not yet implemented in either port. A REM-ALPHA candidate that
  passes § 12.5 creates one dreamed-provenance tunnel through the GeniusLocusKit
  dream sink instead of being proposed. An active tunnel for the pair (declared
  or dreamed) suppresses it. A retired dreamed pair is audited-unretired under
  the same tunnel id with no new row. A declared tunnel is never touched. No
  `associate` step is involved. Other proposal work remains proposal. The
  sections amended are the § 1 overview, I-1 (the housekeeping set, with the
  current seam table labelled CURRENT IMPLEMENTATION), B-2, § 12.1 (emergent
  bullet), § 12.5 (duplicate rule and REM-ALPHA write), § 12.6 (REM-ALPHA
  tunnel-writes cell and current-implementation note) and § 12.8 (revival). The
  INTERFACE document is amended to match (3.1.0). No code, test or signature
  changed, and the R-284 runtime is not claimed as implemented.

### 3.0.2 -- 2026-10-25

- PATCH. Adds § 7.7, the partial-recall lens, as an explicit contract section
  describing the current behavior of both ports: the Swift `partialRecall` and
  Rust `partial_recall` entry points, the `FingerprintBlock` block indices, the
  match/differ score, ordering and ties, empty and invalid inputs, the `k`
  limits, and the delegation to SubstrateML `PartialStateRecall`. The section
  documents behavior the code already has; no code, test or runtime behavior
  changed. The INTERFACE document is amended to match (3.0.2): its four
  partial-recall labels move from § 7.5 to § 7.7 (anomaly and drift stay at
  § 7.5), and its concordance anchors for `FingerprintBlock` and `PartialMatch`
  follow the current source lines.

### 3.0.1 -- 2026-10-25

- PATCH. Retires the `mootx01 upgrade` re-key of topology snapshot rows that
  the 2.5.2 entry names (S-68 amended). Rows written under a lowercase estate
  key are not re-keyed and are not read; nothing migrates them. The next
  snapshot finds no previous snapshot under the uppercase key and re-folds
  (lays out) the map once; later snapshots fold against the uppercase row.
  Amended sites: the front-matter description, the § 11 storage-key paragraph,
  the telemetry-section cross-reference to § 11, and the 2.5.2 entry (amendment
  note added; history kept). The INTERFACE document is amended to match
  (3.0.1). No code or test changed.

### 3.0.0 -- 2026-10-25

- MAJOR. The 2.6.0 change makes the render limits a required parameter of
  `NeuronKit.distillCluster` (Swift `renderLimits: ReferenceExpansionLimits?`,
  no default) and of `distill_cluster` (Rust `render_limits:
  Option<ReferenceExpansionLimits>`, no default). Existing callers break in both
  ports: Swift `distillCluster(input:)` and Rust `distill_cluster(&i, None)` no
  longer compile. VERSIONING.md §1.1 books a change that a consumer must act on
  as MAJOR, whether or not an external caller exists today (K-648).
- Relative to 2.6.0, no contract text, code or test changed in this version.
  The 2.6.0 entry below describes the same change.

### 2.6.0 -- 2026-10-25

Booked MINOR in error; rebooked 3.0.0 (K-648).

- `NeuronKit.distillCluster` (Swift) and `distill_cluster` (Rust) take the
  render limits from the caller. Swift `renderLimits: ReferenceExpansionLimits?`
  has no default; Rust `render_limits: Option<ReferenceExpansionLimits>` has no
  default either. The type is ContextDistillLib's. `nil` or `None` renders
  nothing and the distilled text is empty. A value returns the complete
  source-ordered text rendered under those limits. The lens holds no limits of
  its own (§ 7.6).
- Both ports declare ContextDistillLib as a direct dependency (§ Dependencies).
- The feature extractor argument is optional in both ports; `nil` or `None`
  selects `hmmFeatureExtractor`. Its behaviour is unchanged.

### 2.5.2 -- 2026-10-24

- § 11 states the uppercase hyphenated estate UUID snapshot storage key in
  both ports, identical to the telemetry estate tag (K-580, S-68); § 10.1
  cross-references it. `mootx01 upgrade` re-keys lowercase rows without
  dual-case reads or discarding persisted snapshots. (Amendment: retired in
  3.0.1, S-68 amended; lowercase rows are not re-keyed.)
- INTERFACE records the complete Rust topology sink, key and telemetry twin
  tests (K-579), and the NeuronKit-local Swift gc-sweep test exception (K-594).
- Rust governor body anchors and bare follow-on references are corrected;
  Swift governor anchors are verified against current source.

### 2.5.1 -- 2026-10-24

- Governor source anchors, including bare Rust follow-on line references for
  DrawerStore and THETA telemetry, are re-verified by content against the
  current line numbers. No contract change.
- PATCH bump required by VERSIONING §5; there is no unreleased-entry exception.

### 2.5.0 -- 2026-10-24

- The Rust governor mints its signals lane through GLK
  `SerialLaneScheduler::for_estate`, and the Rust port has no production
  PersistenceKit or QueueKit dependency (K-326 closed; B-1 holds for the signals
  queue). K-97 is narrowed to the Rust DrawerStore half (I-2, B-1) and stays open.
- Rust pending registration (R-271, MINOR): while `for_estate` returns an error
  the governor mints no lane and retries on every tick while registrations are pending; an unregistered governor mints no lane. Specs registered in the
  meantime are held under a governor-minted SignalID and replayed in
  registration order when a lane mints; the caller's ID stays valid.
- The Rust gc sweep returns stale in-flight signals jobs to new when a lane
  exists (K-327). It never mints a lane to sweep.
- `recall_window_bound` formats its bound with GLK's re-exported
  `format_iso8601`. No contract change.

### 2.4.1 -- 2026-10-24

- The estate id rendered as text in NeuronKit Think events and emission tags is
  uppercase hyphenated in both ports, as Swift's `uuidString` (K-566, ruling
  S-57). Rust renders it uppercase at the Think emission, the VizGraph
  `centrality.score` tags of the governor's graph-centrality duty and topology
  duty, and the `neuronkit.recall.*` tags. The parity note is removed; the
  rule is stated once in § 10.1. Session ids are unchanged. The Rust sink, hybrid-recall and governor source anchors point to the current lines.

### 2.4.0 -- 2026-10-24

- Both production `EstateDreamingSink` implementations emit one `think` event
  after every stored proposal from ALPHA `pump`, the event pump, and THETA.
  The event row id is the stored proposal id; `ts` is epoch seconds from
  Swift's cycle `now` or Rust's sink millisecond `now` divided by 1000.
- The Rust emitter anchor points to the sink's `report!` call. The estate-string
  parity note records Swift's uppercase UUID and Rust's lowercase hyphenated
  UUID without changing either port's encoding.
- Governor source citations, including shorthand anchors for queue setup and
  THETA telemetry, land on the current source after the governor emission
  deletion. Earlier changelog entries are untouched.

### 2.3.3 -- 2026-10-24

- Citation corrections only; no contract change. Live `§ 4.x` citations
  are repointed to existing anchors: lattice-anchor inference to the § 5.1
  failure-mode census and C-Det; hybrid recall to B-6; standalone MMR to
  § 2 scope; context synthesis to C-9; migration benchmark to B-7;
  tournament ranking to I-16; Bradley-Terry batch MLE to B-5 and § 6.
  B-3 uses the same benchmark, tournament and synthesis anchors, citing
  C-9 once. Earlier
  changelog entries retain their historical section references.

### 2.3.2 -- 2026-10-23

- R-265, K-433: the Rust branch forwards (`derive_branch`, `promote_branch`,
  `merge_drawers`) take `now` as an `i64` in epoch milliseconds, the unit of
  LocusKit `Drawer.filed_at` (`packages/kits/LocusKit/rust/src/drawer.rs:25`).
  The 2.3.0 "epoch seconds" statement and its `intake.rs:245-249` authority were
  wrong: the value flows unconverted into `filed_at`. The rustdoc on the three
  forwards and the `NOW` fixtures in `branch_ops_tests.rs`, `benchmark_live.rs`
  and `tournament_live.rs` move to milliseconds. No code behaviour changed.

### 2.3.1 -- 2026-10-23

- K-425 and K-426 labels: I-15 carries BUG K-425 for the Swift GLK verbs taking
  no time parameter. The Swift `promoteBranch` Void return (BUG K-426) is labelled
  in INTERFACE; the fix for both rides K-425. The four Swift refusal tests
  (terminal and untracked branches) are twinned in `BranchBenchmarkTests.swift`.

### 2.3.0 -- 2026-10-23

- K-286 closed: the Rust port forwards branch operations to GeniusLocusKit
  (`neuron_kit::branch_ops`). I-15 names both ports' forwards, the Rust
  epoch-seconds `now`, and the pass-through of `BranchError`. The reference
  to a nonexistent SPEC § 4.3 is repointed to I-15. MINOR: additive; no
  existing contract changed.

### 2.2.1 -- 2026-10-22

- Governor source anchors re-pointed after the graph-analytics and HNSW reclaim insertions.

### 2.2.0 -- 2026-10-22

- Added "Governor duties: graph analytics and HNSW reclaim". Both ports run
  the graph-analytics duty on a 10-minute default cadence and report it, and
  both report the HNSW reclaim for a due REM-BETA cycle. The section states
  the one port difference: Rust calls the handler synchronously on the
  governor thread, and Swift runs it as a tracked duty Task (K-289, K-290).
- Classification (corrected at 3.1.2, S-174 and S-175): the Rust
  `GovernorReport` field `graph_analytics_fired` added here is a breaking
  change, MAJOR under VERSIONING.md § 1.1, not MINOR: the struct has only
  public fields and no `#[non_exhaustive]`, so a struct literal written
  against 2.1.0 stops compiling. This entry is not renumbered; the field is
  carried by 3.0.0. No other existing requirement changed.

### 2.1.0 -- 2026-10-22

- The Rust estate sinks, `EstateDreamingSink` and `EstateMaintenanceSink`,
  hold `now` in epoch milliseconds (R-221, K-277). Callers convert their
  seconds instant once with `epoch_millis_from_secs`; the dreaming sink's
  `retire_tunnel` keeps seconds.
- The upstream GLK proposal-row clock note anchors to
  `VerbSurface.swift:1792` (`func propose`) and `:1802`, and carries
  BUG K-284 (R-224 item 4).
- The B-1 divergence notes that did not name an id now cite BUG K-97. The
  I-2 and I-18 K-97 paragraphs are unchanged.
- The readback tests compare the stored time to the call's instant at
  millisecond precision (R-226). The enrichment acceptance port-parity note
  carries BUG K-285 and BUG K-97 (R-227).

### 2.0.5 -- 2026-10-20

- The I-2, I-18 and B-1 Known divergence notes cite open defect K-97.
  Their governor, maintenance-sink and NodeMotion source anchors were verified;
  the guarantees and the documented divergences are unchanged.
- Version aligned with INTERFACE 2.0.5, which documents the logging subsystem
  default `com.mootx01.kit` and corrects the logging enum's source anchor.

### 2.0.4 -- 2026-10-20

- K-96: the Rust governor's THETA drift gate retrains without moving the
  vocabulary baseline when the checked `i64::try_from` of the vocabulary
  anchor fails, as Swift's THETA drift read does when `vocabAnchor` throws. The
  divergence note is removed from §10.1; the arm is unreachable on 64-bit
  targets. Governor line anchors follow the edit. No signature changed.
  (2.0.3 was an INTERFACE-only version; the SPEC carries 2.0.4 so the pair
  agrees.)

### 2.0.2 -- 2026-10-20

- The Rust governor THETA drift gate narrows the vocabulary anchor with
  `i64::try_from` instead of an `as` cast. §10.1 records the behaviour on an
  out-of-range value and names the Swift error-metric tests with their Rust
  twins; the two Swift tests without a Rust path are stated with reasons.
  Governor line anchors in §10.1 and §12.6 follow the edit. No signature
  changed.

### 2.0.1 -- 2026-10-20

- Swift `BranchOps.swift` and `EstateManifestPolicyStore.swift` no longer
  import LocusKit; both use only GeniusLocusKit. The I-2 list names the nine
  imports that remain, each reaching only value types and their read-only
  fields/accessors. No behaviour or signature changed.

### 2.0.0 -- 2026-10-20

- MAJOR: Rust corpus-growth and THETA-hook seams return Results, preserving
  error versus degraded outcomes and matching Swift's throwing protocols.
  Vocabulary read, scoped maintenance and retrain errors report their named
  error metric exactly once; poisoned scoped locks are Rust-only errors.
- Rust performance-health construction takes a GLK coordinator and handle.
  Scoped maintenance reports due work, then the governor runs it after both
  guards drop. Values, cadence, watermark, retries and error-cycle tags agree
  with Swift. The duty's B-1 breach is closed; governor/maintenance-sink
  breaches and K-77 remain open.
- Both estate dreaming sinks persist the caller's session id. Identity is
  opaque, equality-only, lowercase hyphenated 8-4-4-4-12 (R-149 and K-79).


### 1.41.0 -- 2026-10-20

- I-1 and B-2 include bounded housekeeping in both ports: recall-trace pruning,
  REM-OMEGA retirement, start/end cycle audit markers and enrichment-status
  updates (`qidCompleted` on resolution; `qidProposed` after an unresolved
  retry files an enrichment proposal). Tunnel creation and remediation remain
  proposal-only; § 5.1 and § 12.8 retain their contracts.
- I-2 permits read-only substrate value types (`Drawer`, `DiaryEntry`, `Tunnel`,
  `KGFact` and their value-state accessors). The eleven Swift LocusKit imports
  reach no verb, SQL or storage handle; two imports are unused (removed by
  2.0.1). The Rust
  `DrawerStore` boundary divergence remains an open BUG under I-2 and B-1.
- The I-2 Rust Known divergence note lists the governor and maintenance sink
  `DrawerStore` handles, and the B-1 note's call-site anchors in
  `rust/src/estate_maintenance_sink.rs` (`add_proposal` `:139`,
  `add_diary_entry` `:169`, `mutate_provenance` `:189`) point at the call
  lines. (The performance-health duty entry added here is closed by 2.0.0.)
- Comment text only in code: the `MaintenanceProposalSink` trait comment in
  `rust/src/maintenance_cycle.rs` (`:263-264`) says the Rust production
  adapter writes through LocusKit `DrawerStore::mutate_provenance`, an open B-1
  divergence; the `DreamingProposalSink` production-adapter paragraph in
  `Dreaming/DreamingDaemon.swift` (`:82-88`) also names the two cycle markers
  forwarded to `appendDreamCycleMarker`.

### 1.40.1 -- 2026-10-20

- Rust recall telemetry converts epoch-millisecond `now` to epoch seconds
  at the stamp, preserving fractional seconds and matching Swift. The recall
  verb still receives milliseconds; signatures are unchanged. PATCH: this
  corrects stamp values to the documented epoch-seconds contract, not a new
  capability or normative contract change.
- § 10.1 includes recall in the epoch-seconds timestamp guarantee. Recall
  emitter anchors use metric-name lines consistently with the other rows.

### 1.40.0 -- 2026-10-20

- Reduction-candidate projection now agrees across ports: Swift requires
  `nodeNames` in `from(hit:coarseRank:nodeNames:)`, matching Rust's required
  parent-node → `(wing, room)` display-name map. `room` is the mapped room
  display name, or `""` for an absent node or drawer. V1–V3 cover both ports;
  shared reduction scoring conformance is unchanged.
- § 9 gains the projection-parity paragraph stating this contract.

### 1.39.0 -- 2026-10-19

Rust port parity with Swift. Both ports now agree on the items below; the
`neuronkit.dream.{auto_reindex_error,scoped_basis_error,theta_retrain_error}`
metrics stay Swift-only (§ 10.1, Known divergence; closed by 2.0.0).

- Anchors resynced after the change; B-1 also records the Rust health duty's direct audit-store reach (closed by 2.0.0).
- § 12.6.2: Rust ships the production `EstatePerformanceHealthDuty` and the
  governor installs it; the duty reports the 11 `neuronkit.perf_health.*`
  metrics, and the Rust daemon reports `neuronkit.perf_health.duty_error`
  when the duty fails. The Known divergence (BUG) note for the missing Rust
  duty is closed.
- § 10.1: Rust reports `neuronkit.dream.{auto_reindex,auto_reindex_degraded,
  scoped_basis_degraded,theta_retrain,theta_retrain_degraded,
  theta_retrain_skipped,hnsw_rebuild,hnsw_rebuild_error,hnsw_compact,
  hnsw_compact_error,hnsw_reclaim,hnsw_reclaim_error}` with Swift's names,
  values, tags and `ts`. The Known divergence (BUG, port parity) note is
  replaced by the placement table and the remaining Known divergence. No
  hook trait signature changed.
- § 2: the Rust governor's default dreaming session id is lowercase
  hyphenated, as in Swift. The change is forward-only and needs no migration:
  earlier simple-form ids exist only inside stored audit reason strings
  (`session=<id>`), and no reader parses the format.
- Rust `DreamingDaemon::run_cycle_for_kind` matches Swift `runCycleForKind`.
- Rust `graph_centrality::KG_FACT_GROUP_CAP` (50) matches Swift
  `GraphCentralityAdjacency.kgFactGroupCap`: a KG fact group's first 50 sorted
  members receive clique edges and the rest stay nodes.
- Rust `EstateMaintenanceReader` converts the store's epoch-millisecond
  `filed_at` and `tombstoned_at` to seconds before computing ages, so the
  quiet-row decay scan and the tombstone-age checks now see real ages (before,
  every age was 0).

### 1.38.1 -- 2026-10-19

- The upstream `VerbSurface.swift:1800` citation now carries its `Verbs/` folder. Wording only; no contract change.

### 1.38.0 -- 2026-10-19

- Dreaming cycle identities are required caller inputs in both ports, passed
  unchanged to start/end hooks and persisted by Rust `EstateDreamingSink` as
  the dream-cycle audit marker; Swift kind dispatch uses the id only for ALPHA.
- The governor injects a session-id source alongside its clock, with a
  sanctioned outermost real-identity default and one source call per dreaming call.
- BT/preference and Swift hybrid-recall telemetry use required caller time;
  Rust preference-score production forwards it. Elapsed latency clocks stay.
- V1-V10 caller-id/time regression vectors cover both ports (Swift V9, Rust V5/V10);
  contract signatures are recorded in NEURONKIT_INTERFACE 1.38.0.

### 1.37.0 -- 2026-10-19

- Node-motion estate readers require caller-supplied `now` and reject malformed
  UUID row IDs before reading the estate; their I-18 purity divergence remains.
- `ScenarioProfile` construction requires an explicit profile identity.
- Swift dreaming proposals carry cycle `now` through ALPHA/THETA and the sink's
  topology event. GLK still timestamps the stored proposal independently.
- Rust governor ticks and maintenance-category closures use its injectable
  clock, defaulted at construction; public constructor signatures are unchanged.
- Determinism and error contracts distinguish these guarantees from deferred
  session-ID/metric timestamps and retained latency/sleep clocks; anchors refreshed.

### 1.36.1 -- 2026-10-18

No SPEC change. Version aligned with NEURONKIT_INTERFACE 1.36.1, whose changelog
no longer carries an internal review ID.

### 1.36.0 -- 2026-10-16

Added "Governor change watermarks" under the security repair contract: in
both ports the centrality and topology duties read their change watermark
before loading inputs and store that pre-load value, so a write during the
load is never marked seen. Interface 1.36.0 carries the same rule.

### 1.35.0 -- 2026-10-16

Added the "Governor stop and join" subsection under the security repair
contract. It states the stop-and-join contract for both ports: a stop never
interrupts a tick, a stop wakes the inter-tick sleep, a stop request is
idempotent, no new duty starts after a stop request, and a successful join
means no governor work for that loop is running. No existing requirement changed. Port signatures live in
NEURONKIT_INTERFACE.md 1.35.0.

### 1.34.0 -- 2026-10-14

Spec synced to the code in both ports; no section renumbered and no ID
changed. § 1 and § 3: consumers are CognitionKit, AriaMcpKit (Swift and
Rust) and the Swift `mootx01` app; § 3 lists the LatticeLib, SubstrateTypes
and IntellectusLib dependencies and the Rust PersistenceKit / QueueKit
dependencies. B-1: the statement that the Brain verb surface is not live
is replaced by the production adapters that bind the daemon seams to live
GeniusLocusKit verbs. I-1: the dreaming and maintenance sink methods the
code exposes are tabulated. § 6: the forwarded verb-error row names
GeniusLocusKit's cases and the per-port forwarding. § 10: every emitted
metric is listed with its emitter per port, and § 10.2 names the real
telemetry suites. § 12: the status banner records v2 dreaming as
implemented; § 12.6.1 and § 12.6.2 describe the production THETA retrain
and performance-health wiring per port. Known divergence (BUG) notes added
where the code does not honour a stated guarantee: § 2 determinism, I-1,
I-2, I-18, B-1, B-2, § 10.1 port parity, § 12.6.2 Rust duty.

### 1.33.1 -- 2026-10-13

Changelog wording: process references removed. No contract change.

### 1.33.0 -- 2026-10-07

B-4a: the quiet-row decay scan leaves accepted drawers out, both ports
(Swift `MaintenanceDaemon` agedActive, Rust `estate_maintenance_reader`
aged_active). The engine only
proposes decay; no production path applies a decay proposal. `activeDrawers()`
still returns all of Cluster A (it also feeds the node-invariant check).

### 1.32.0 -- 2026-09-30

`hybridRecall`'s scored lane carries the door of the recipe that composed it (`ScoredLane.door`): the scored `.unionBest` request names it as `GLKRecallRequest.door`, so the trace row and the developer signal log file carry the recipe that asked (`recall_shaped`, `synthesize`), not the lane that answered. `nil` writes a NULL door as before.

### 1.31.1 — 2026-09-28

Removed links to private lab records and lab/test commentary; the contract text is unchanged.

### 1.31.0 — 2026-09-23

Document GLK worker/resource admission under existing scheduling.

### 1.30.0 (2026-09-18)

- C-8: the MMR container term behind `RecallFrameTuning.chestDiversity` (ADR-027 D3).

### 1.29.0 (2026-09-17)

F11 security-hardening fix (skipped retraining advancing the vocabulary
baseline): § 12.6.1, `ThetaBasisRetrainHook.retrain(now:)` and the ALPHA
`CorpusGrowthProbe.reindex(now:)` seam both now return a completion `Bool`
(`true` = every provider retrained; `false` = DEGRADED, at least one
provider was skipped at its retraining backstop). `DreamingDaemon`'s ALPHA
and THETA callers advance `lastReindexVocab` only when the retrain reports
`true`; a DEGRADED retrain is logged and leaves the baseline unchanged so
the next cycle retries. No change to the retraining backstop budgets
themselves: this closes the gap where a DEGRADED retrain silently advanced
the baseline as if the full corpus had been reindexed.

### 1.28.0 (2026-09-16)

§ 12.7: `.event` mode no longer forks from stdio lifecycle hooks; `mootx01 dream` is launched by an operator, a script or the `drain` finisher, heartbeats its lease for its life, and pays one bounded batch per row-debt duty. Follows GeniusLocusKit § DUTY_LIFECYCLE.

### 1.27.0 (2026-09-15)

Updated the security repair contract and cross-port API guarantees above.


### 1.26.0 -- 2026-09-14

The maintenance engine is three checks (tombstone grace, quiet-row decay,
by-reference drift) with a category-scoped entry
(`triggerMaintenanceCycle(now:categories:)` / `run_cycle_scoped`), recorded
as B-4a. The governor tick no longer pumps the maintenance daemon; the three
GeniusLocusKit maintenance-family standing signals drive one category each
under the `maintenance` estate preference, and `GovernorReport` carries no
maintenance field. "Five health scans" wording corrected in § 1 and § 2.

### 1.24.0 -- 2026-09-13

C-19 added: key-insight excerpts are drawn only from provenance-admissible
rows (sensitivity raw 0 or 1 in bits 30-35 of `provenance`), and a row with
no metadata entry contributes nothing (fail closed). The summary line and
currently-believed rate still count every row. Records the behaviour that
landed with the KEYINSIGHTS-PROV ruling in both ports
(`ContextSynthesizer.makeKeyInsights` / `make_key_insights`). Gated in
Swift by AriaMcpKit's `DenseRowSensitivityGateTests` and in Rust by the
unit tests inside `context_synthesizer.rs`; NEURONKIT_INTERFACE 1.22.0
carries the signatures.

### 1.23.0 -- 2026-09-07

Whole-record float index duties become an opt-in unit, both ports. The
`HNSWGraphMaintenance` seam keeps `reclaimSupersededGenerations` /
`reclaim_superseded_generations` in every build (engram rows regenerate on a
basis swap); `rebuildFloatIndex` / `rebuild_float_index` (THETA) and
`compactFloatIndexTombstones` / `compact_float_index_tombstones` (BETA), the
daemon calls that fire them and the `neuronkit.dream.hnsw_rebuild*` /
`hnsw_compact*` counters exist only under the `WholeRecordDense` trait
(`MOOTX01_WHOLE_RECORD_DENSE`) / the `whole-record-dense` cargo feature. The
`dense-fused` reduction composition is gated the same way: precise recall
scores with `.raw`, where the dense column is never filled without the
whole-record lane (GENIUSLOCUSKIT_SPEC 3.7.0). `ReductionSignal.dense` and the
`weighted-all` composition are unchanged. The Rust reduction conformance test
skips fixture cases whose composition is not compiled in.

### 1.22.2 -- 2026-09-06

Encoder Rerank Program: adornments dark. `ContextSynthesizer` no longer
accepts or reads active adornments. `synthesize` (Swift: `from:estate:maxKeyInsights:`,
Rust: `synthesize(&page, &meta, max_key_insights)`) uses first-line content
excerpts only. The `activeAdornments` parameter and all adornment-augmentation
behavior are removed. `autonomic_governor::register_default_standing_signals`
no longer accepts an `adornment_cycle` parameter (W4 GeniusLocusKit will
remove the matching parameter from `default_standing_signal_specs` in its own
change). AdornmentLib is dark behind `MOOTX01_MINERS` / `miners` switch.

### 1.20.0 -- 2026-09-04
Cross-reference updated: VECTORKIT_SPEC.md and VECTORKIT_INTERFACE.md renamed to SYNAPSEKIT_SPEC.md and SYNAPSEKIT_INTERFACE.md; VectorKit renamed to SynapseKit throughout. No behavioral changes.

### 1.19.1 -- 2026-08-26

Hedging-vocabulary sweep (ruling 2026-08-25): normative prose now states facts as facts. No contract change.

### 1.19.0 -- 2026-08-25

ContextSynthesizer keyInsights weld corrections (rulings 2026-08-25):
the adornment AUGMENTS the first-line excerpt as an UNLABELED indented
sub-line, it never replaces the excerpt, and the former `adornment:`
prefix is removed (scaffold vocabulary taints the calling AI's context).
Both ports; tests pin the augment shape. The keyInsights surface itself is
scheduled for replacement by the canonical candidate row
(ARIA_MCP_SPEC.md § 9 (canonical candidate row)).


### 1.18.0 -- 2026-08-23

Validators moved to AdornmentLib.

- §Validators: `MarkerValidators` (MV-1..MV-8) removed from NeuronKit;
  renamed `AdornmentValidators` (AV-1..AV-8) and moved to the new
  standalone `AdornmentLib` package. Validation logic unchanged (containment,
  count, date grounding). NeuronKit no longer exports any validator type.
  `MarkerValidationFunctions` struct (protocol-adapter for injecting validators
  into GLK without circular dep) also moved to AdornmentLib.
- ContextSynthesizer §: `moot_synthesize` reads adornments preferentially;
  adorned drawers yield the adornment short form as the primary content line
  in candidate payloads.

### 1.13.0 -- 2026-08-14
Add § 12.6.2 documenting the performance-health duty (A7 from Phase 4).
`PerformanceHealthDuty` protocol (Swift) / trait (Rust) injected into
`MaintenanceDaemon` via a nil-defaulted parameter (same seam pattern as
THETA). Fires once per 24 h, pages the estate audit log from a persisted
watermark, calls `deriveTimings`, emits 11 `neuronkit.perf_health.*`
metrics via `Intellectus.report`. Watermark persisted in
`MaintenanceDaemonState` with `#[serde(default)]` / `decodeIfPresent`
backward compat. Production adapter `EstatePerformanceHealthDuty` wired
in `AutonomicGovernor`. Failures are non-fatal; watermark not advanced on
failure. D6 boundary expansion approved in
`docs/decisions/DECISION_OBSERVER_AGGREGATION_2026-08-14.md`.

### 1.12.0 -- 2026-08-13
Add § 12.6.1 documenting the THETA basis-retrain duty (A1 from Phase 4).
`ThetaBasisRetrainHook` protocol (Swift) / trait (Rust) injected into
`DreamingDaemon`, fired once per REM-THETA gate on both the consolidation
and early-return paths. Hook failures are non-fatal. Production adapter
`EstateThetaBasisRetrainHook` wired in `AutonomicGovernor`. No invariant
change to any existing cycle; the seam is purely additive via a nil-defaulted
parameter.

### 1.11.0 -- 2026-08-13

- Timing derivation engine (C3+A6, one-derivation-two-consumers): a pure,
  deterministic function from one HLC-ordered window of audit events
  (capture / `encodeComplete` / `reindexComplete` / `dreamEnd`) plus a
  caller-held watermark to the INGEST samples (exact for rows=1 units,
  bulk throughput otherwise) and the four CYCLE tiers (lexical 0 by
  construction; vector == INGEST; novel-term = first retrain after the
  capture; dreamt = first dream end after the capture). Rows with no
  qualifying marker are counted as UNBOUNDED, never dropped or averaged.
  Consumers: the `moot_timing_report` MCP tool today; the
  performance-health duty (A7) later. No clock, no I/O; the watermark
  makes successive scans measure each row exactly once.

### 1.10.0 -- 2026-08-13

- Dream-cycle bracketing (A3): every cycle is bracketed by a minted
  session id delivered through the sink's lifecycle hooks. An aborted
  cycle (throw) emits no end marker, which records the abort as such in
  the audit trail. CYCLE-dreamt time becomes attributable from the audit
  log alone (benchmark reset C3/C4 derivation input).

### 1.9.0 -- 2026-08-06

- § 4.1/4.3 hybrid recall FINISHED: `hybridRecall` gains an optional
  scored second lane (`ScoredLane`: a GLK `.unionBest`/`.raw` request
  over the raw query, the lane PreciseRecall's coarse grab uses). Union:
  evidence-bearing scored hits lead in relevance order, frame-lane extras
  follow in recency order, deduplicated by id.
- SCORING-EVIDENCE GATE: lane-B hits bearing no scoring evidence
  (corpusBM25 / vectorHamming / vectorDense) are dropped: under
  AllowDegraded their order is recency, not relevance.
- RECENCY-SHALL-NOT-DOMINATE invariant (owned by hybridRecall): with cue
  terms and zero evidence-bearing scored hits, the fusion split MUST be
  lexical-dominant (1.0/0.0); with a live lead block the caller's split
  (default 0.3/0.7) applies.

### 1.8.0 -- 2026-08-06
Added cue-term rerank contract (§ 4.3 cue-term lane). `HybridRecallEngine.rerank`
gains an optional `cueTerms: [String]` parameter. When non-empty, the two RRF
lanes become genuinely independent: L-lexical ranks drawers by distinct-cue-term-match
count descending with input-order tie-break; L-semantic remains input order (recency).
Empty `cueTerms` is bit-identical to the previous output. Swift and Rust ports both
updated with four conformance tests each.

### 1.4.1 -- 2026-06-25
Corrected § 12.2 to the recall-driven dreaming contract Decision 7: the dreaming work is a
`stream_id="dreaming"` stream in the **one per-estate queue** (backend by
estate storage class, encrypted SQLite queue DB / Postgres / InMemory, never a
plaintext maildir for a private estate), drained by a **stream-scoped drain**,
not a separate dreaming maildir. `recall_trace` stays the durable record (the
queue item carries the per-event co-recall grouping). Doc only.

### 1.4.0 -- 2026-06-25
Recall-driven dreaming v2 (the recall-driven dreaming contract, Phase 0: spec + conformance vectors only;
no code yet). Added § 12 as the normative form of the recall-driven dreaming contract: dreaming is sourced
from a recall-driven QueueKit stream (co-recall pairing, § 12.2–12.3),
`attempts` becomes the co-recall count (§ 12.4), the decide math is unchanged
(§ 12.5), and the daemon runs the four-cycle REM schedule (REM-ALPHA/THETA/
BETA/OMEGA, § 12.6) under redefined trigger modes with a forked `mootx01 dream`
process for stdio (§ 12.7). OMEGA retires only dreamed, recall-unreinforced
tunnels and never declared ones (§ 12.8); bulk import has ≈ zero dreaming
intersection (§ 12.9). § 12.10 fixes the canonical conformance vectors
(CV-D1..D5). § 12 supersedes the v1 blind-timer / co-location model (§ 9 C-1)
on Phase-3 landing; until then v1 is the shipped behavior.

### 1.3.0 -- 2026-06-25
Rust Brain-algorithm parity. The Rust dreaming daemon now runs the
Thompson-Sampling bandit (observe reward + re-select trigger mode each cycle,
§ 3.4) and persists it via the policy store's `load_bandit`/`save_bandit` seam;
the Rust maintenance daemon now owns the audit-check cadence (independent of the
scan tick, § 3.5), matching the Swift `lastAuditCheckAt` model. Both ports now
run identical dreaming/maintenance algorithms with the same persisted state shape
(this makes the 1.2.0 "Both ports … bandit" clause fully true on the Rust side).

### 1.2.0 -- 2026-06-25
F6 / the daemon-state persistence contract: daemon state is substrate-resident in the manifest. The dreaming
and maintenance policy-store seams gain `loadDaemonState`/`saveDaemonState`
(default no-op), and production wires manifest-backed stores
(`EstateManifestDreamingPolicyStore` / `EstateManifestMaintenancePolicyStore`)
that persist policy, bandit (dreaming), and the daemons' idempotency/cycle memory
(proposed keys, consolidated EWC++ confidence, cycle count, timer baselines) to
the estate manifest THROUGH the public substrate KV surface (Estate.meta/setMeta
// DrawerStore::get_meta/set_meta). The governor loads state on start and saves
after each fired cycle, so a restart resumes prior state instead of re-proposing,
re-consolidating, or repeating suppressed maintenance proposals: resolving the
B-1 "no manifest accessor" blocker. Both ports; in-memory stores (tests) are
unaffected by the default no-op seams. See NEURONKIT_INTERFACE.md 1.3.0.

### 1.1.0 -- 2026-06-19
Added: `NeuronKit.hmmFeatureExtractor` is now the production
`DistillationPipeline.FeatureExtractor`, replacing the capitalization-heuristic
stub as the default in `distillCluster`. `CognitionKit.Consolidate` routes
through `hmmFeatureExtractor` via the one-door pattern. Both ports (Swift
`HMMFeatureExtractor.swift` / Rust `hmm_feature_extractor.rs`) conform to
byte-identical extraction rules: ENT/noun, REL/verb, NUM/all-digit, TMP/4-digit
year. See NEURONKIT_INTERFACE.md § Distillation lens.

### 1.0.0 -- 2026-06-14
Established under VERSIONING.md: version number removed from the filename; front matter normalized; baselined at 1.0.0.

### 1.5.0 -- 2026-06-26
the recall-driven dreaming contract v2 reconciliation (T14). § 9 C-1 updated from the v1 blind-timer model
(`tickIntervalMs` fires a cycle once elapsed) to the v2 REM dispatch table model:
four cadences (ALPHA 30 s / THETA 24 h / BETA 7 d / OMEGA 14 d), ALPHA gated on
`pending_count(stream:"dreaming") > 0`, THETA/BETA/OMEGA gated on persisted
last-run timestamps; driven by resident governor (`.timer`) or forked `mootx01
dream` (`.event`). § 12 (ratified target, Phase 0) is the normative v2 contract
and is unchanged; § 9 C-1 previously contradicted it. The v2 build (T1–T14) is
shipped; the recall-driven dreaming contract status updated to decided.

### 1.7.0 -- 2026-07-16
Audit pass: added behavioral contracts for surfaces shipped since 1.6.0 that
were absent from the SPEC. Added § 7.6 (diffusion node-layer lenses: NodeMotion
fold and NodeAnomaly classify); updated C-18 to include
`nodeMotion`/`nodeAnomaly` in the both-legs lens taxonomy (with explicit note
that the GLK-bound `run`/`anomaly` entry points are Swift-only and outside C-18);
updated C-Det to cover the diffusion-lens pure folds and the new reduction-pipeline
functions (`queryPrecision`, `hasDistinctiveTokens`, `containmentSatisfied`,
`reductionScore`, `reduce`). Doc-only; no algorithm or conformance change.

### 1.6.0 -- 2026-07-09
AUDIT-ALERT-RESTORE (option-1 ruling). Added § 9 C-4 and C-12, both
were referenced pervasively across GLK/NeuronKit code and test comments
("NEURONKIT_SPEC §3.5 / invariant C-4/C-12") but were never actually
defined in this document's conformance list; this entry closes that gap
while updating the invariant to the new behavior. security fix 5101e112 made
`UnifiedAuditLog` ingress rejection silent (log-only), which made the
audit-chain integrity monitor's alerting structurally unreachable, a
rejected entry never reaches the chain walk, so the walk always reported
vacuously valid and the daemon never proposed. C-4 now defines two
independent alert conditions (broken-chain walk, and ingress rejection
observed via the new `rejectedEntryCount`/`rejected_count()` counter);
C-12 documents the ingress defence's unconditional-rejection guarantee
and its counted observability. No change to the rejection defence itself:
rejected entries are still never re-admitted; this is observability
only.

### 1.9.1 -- 2026-08-06
Document the `scoredLane: ScoredLane?` seam on `hybridRecall` as the composition
point for caller-supplied evidence-scoring passes. The `session_hybrid` preset in
GLK RecallShape.presetNames (W1-session-hybrid) is the first consumer: it drives
`hybridRecall` with a `ScoredLane` built from the query text, enforcing the
RECENCY-SHALL-NOT-DOMINATE invariant while SessionHybridFusion applies bounded
temporal-window + speaker-aware boosts as a secondary sort key. No invariant
change; this is a conformance annotation only.- **1.17.0 (2026-08-20)**: The `lattice` reduction signal is now cookbook §8.3 (W2.5 Track S): 1 − LatticeDistance with reference alphas 0.5/0.5, the Wikidata half a depth-4 BFS over the pinned QIDClosure adjacency. Replaces the earlier prefix-share approximation. §8.3 semantics: null Q-ID = maximally far on that axis (identical UDC without Q-IDs scores 0.5); a fully unanchored QUERY stays neutral (0.5). ReductionQuery and ReductionCandidate gain the `qid` anchor half (candidate reads Drawer.wikidataQID).

- **v1.21.0 (2026-09-04)**: Preference governor window: the autonomic-governor cadence preference fit now runs over the most-recent 1,000 recall traces (by ascending recalledAt), not the full retained history. Named constant `preferenceTracesWindowLimit` (Swift) / `PREFERENCE_TRACES_WINDOW_LIMIT` (Rust) = 1,000. Both ports apply a suffix cap on the ascending-sorted result; parity is absolute. Doc entry added to § 7.3.

- **v1.16.0 (2026-08-20)**: QueryDateWindow gains the date-seeking intent scanner (`isDateSeekingQuery` / `is_date_seeking_query`): deterministic token-bigram detection of questions that ASK FOR a date ("when did/was/will/is", "what/which date/day/year/month", "how long ago"). ReductionCandidate gains `filedAt`/`filed_at` (body-free, paired with eventTime) so recall can distinguish real-dated memories from streaming captures. Golden-pinned both ports.

- **v1.15.0 (2026-08-19)**: QueryDateWindow gains the sliding-window expansion primitive: paddedWindow(window:days:) widens both bounds by N civil days (Hinnant day arithmetic, no clock, time-of-day suffixes preserved); shiftISODay is the underlying date shifter. Rust twins padded_window/shift_iso_day. Golden-pinned across month, leap-February, and year edges in both ports.

- **v1.14.0 (2026-08-19)**: Added QueryDateWindow (Reduction/): deterministic absolute-date-expression parsing (day/month-year/month-only/year forms; month-only expands against a caller-supplied year span) and inclusive UTC window containment. The query-date reading consumed by the CognitionKit temporal_recall recipe. No clock, no locale; golden-pinned in both ports.



### 1.22.2 -- 2026-09-06

Separated the surviving mathematical distillation lens from inline hydration.

## 6.0.0 -- 2026-11-11

- 2026-11-11 — doc-level-restate-2 (R-205, R-351, R-352, R-353, S-462): The rulings register restates the dropped document levels and lands R-351 (Doc-Level lines), R-352 (ARIA_LEXICON trust values) and R-353 (first-promote figures, counted over the first promotion's range: 2,336 first-parent commits of which 813 merges in total and 30 on the first-parent line; 1,186 reached only through second parents); R-205 item 3 names which ruling item removes each source scan. No code change.
- 2026-11-11 — agent-a08abd4f4b9d4a556 (R-349, rule 11): NeuronKit's REM-ALPHA declared-suppression work. The production reader's provenance test (existing_tunnel_rows_carry_each_row_with_its_provenance) moves from the unit program to the integration program over a real GeniusLocusKit estate, body unchanged; Cargo.toml gates tests/integration with test = false. Closes the evidence-missing finding neuron-alpha-declared-suppression#1 (the test had been removed with no integration test in its place).

## 7.0.0 -- 2026-11-12

- 2026-11-12 — agent-a554472cb01988f17 (NeuronKit SPEC § 12.5, theta-declared-suppression): the comments for THETA's declared-tunnel filter now list the clauses the code checks (not tombstoned, not dreamed, not retired, lifecycle active, both drawer endpoints) and no longer say the rule equals LocusKit's all_active_tunnels. Comment-only change in DreamingDaemon.swift and dreaming_cycle.rs; no behaviour or public surface change.

## 7.1.0 -- 2026-11-13

- 2026-11-12 — agent-ac627e7afb403f980 (S-510, K-155): NeuronKit's Swift hybridRecall pages carry each row's GeniusLocusKit span hit (Page.spanHit(for:)), taken from the scored lane by drawer id; the Rust port has no scored lane and carries none, as SPEC C-8 states.

## 7.2.0 -- 2026-11-13

- 2026-11-13 — neuron-topology-snapshot-growth (S-479, R-361 partial): the governor topology snapshot carries each tunnel's kind, lifecycle, strength, retired, endorsed, contested and sensitivity, and each drawer's sensitivity, in both ports; the Rust duty reads through the GeniusLocusKit coordinator.

## 8.0.0 -- 2026-11-16

- 2026-11-16 — agent-a41b551be35fc5ced (S-588): NeuronKit maintenance scan: a failed GLK read is returned by the scan and by run_cycle, run_cycle_scoped and pump, unchanged, in place of an empty scan; the node-invariant check counts empty parent ids only, and the node-name read is gone.
- 2026-11-16 — nk-maintenance-scan-spec (S-588, S-593): NEURONKIT_SPEC § 6 lists the maintenance scan read among the forwarded verb errors, read once before step 0 in Rust and step by step in Swift; the line cites follow the NeuronKit code.

## 8.1.0 -- 2026-11-18

- 2026-11-17 — agent-a06f510a46f5f67af (no K or R id; settled S-623 item 1): a THETA proposal key leaves the proposed-keys memory once an active tunnel suppresses its pair, in both ports; a dreaming daemon state equal to the last one saved is not saved again (Swift state writer, Rust governor gate); INTERFACE parity anchors moved to the code. Doc-Level none.
- 2026-11-17 — nk-dream-spec-b4 (no K or R id; settled S-623 item 1): NEURONKIT_SPEC B-4 and § 12.5 say that REM-THETA drops a proposed key once its pair has an active tunnel in the suppression input, and that the pair can be proposed again only after that tunnel retires.

## 9.0.0 -- 2026-11-18

- 2026-11-18 — agent-abcc6ed27f8b62c4b (S-623, S-638): REM-BETA drops the last-co-recall time of a pair that the floor or orphan rule removes, and of a pair in neither map; the Rust port's time-map cut is tested by its twin of the Swift case, and the 14-day prune window and NaN-unconfident rule match in both ports.
- nk-beta-prune-spec: docs(neuronkit): REM-BETA prunes by last co-recall age (S-623, S-638); topology signature names its nine counts

## 9.1.0 -- 2026-11-19

- 2026-11-18 — agent-adb645a05283d1b62 (no K or R id; request nk-export-dream-save-gate): NeuronKit's Rust DreamingStateSaveGate moves from autonomic_governor/ to the crate's public surface (src/dreaming_state_save_gate.rs, re-exported at the crate root), so a host that saves dreaming state can gate the save; a save counts only after the store reads back the same state; NEURONKIT_INTERFACE documents the Rust gate and how each port counts a save. MINOR.

## 10.0.0 -- 2026-11-28

- pmkzlslzuttzwoknvpsnoznqpkszqorv: NeuronKit: small-files split carried (pure move, both ports), 5.1.0 description fix, Swift store/daemon tests to the integration group, Rust DreamingStateSaveGate::load_seeded
- sqosxqsoppyxnuxtvwroqxomqpmlrrok: NeuronKit: the THETA retrain respects the retrain-basis duty claim in both ports, and the R-284 twin coverage and stale notes are made true.
- styoxxoopzkylklklokkywvknsrlnmzz: NeuronKit: the Rust governor passes GeniusLocusKit's r295 refusals up as the Swift port does.
- rrnsmytpuzwwqvqmxpsmkqxnqnzzvpnk: NeuronKit: ALPHA's corpus-growth retrain takes the retrain-basis duty claim in both ports, skips when another process holds the lease, and passes a refused enqueue up as auto_reindex_error instead of retraining.
- lpsusqxpnuuutxnklwxxuqxmtqmkntvx: NeuronKit: ALPHA and THETA run the retrain-basis duty through one claim/drain helper per port (Rust run_retrain_basis_duty, Swift runRetrainBasisDuty), and the Rust ALPHA and THETA blocks move into their own files under autonomic_governor/; behaviour unchanged. Comments and NEURONKIT_INTERFACE say the THETA retrain, THETA HNSW rebuild and performance-health duty failures are reported as metrics, not logged. Test cleanups: the retrain-owed estate fixture moves into a shared EstateFixtures.swift, six DreamingThetaTests that duplicate the Beta and Omega suites are deleted, and learnedPreference(records:now:) gets explicit types to cut its type-check time.
- mlnqzlxnpkkwzzruwpymzwnlomtnupqx: NeuronKit docs: the retrain-basis production adapter and completion signal match the code (enqueueDuty + drainDuty through runRetrainBasisDuty, the Rust claimed RetrainBasis job; false also covers a retrain that did not run), and the bias lens rows anchor to their own Swift and Rust files.
- ryvxkxzvysvovpzlkpsqxmsyvqyxnrqw: NeuronKit: the Rust governor's THETA and ALPHA retrains follow GeniusLocusKit's outside-retrain contract (began, budget, outcome, ended on every exit); SPEC and INTERFACE lines brought true
- qkynwuxnokxwwqwpltqumtuqluyprtxw: NeuronKit: governor store drop, topology snapshot containment (v4), Rust dead-drawer parity
- puqmlqsznnpoqvmpyoruvxyknyurlkwn: NeuronKit: maintenance proposals go through GeniusLocusKit system-state propose; one topology live rule for room, wing and chest-group counts; retrain claim-lease test setup; review comments, anchors and small-file splits. The Swift and Rust maintenance daemons send audit-integrity and by-reference drift proposals through the system-state propose, record a candidate only when its propose succeeds, and no longer hold the policy store. A drawer tombstoned by stamp or by state is dead in its room, its wing and its chest group, in both ports; the topology fingerprint gains an lr1 segment. Doc-Level: NEURONKIT_SPEC major, NEURONKIT_INTERFACE major.
- ypzwwsusnvsqnslzptpoomnxyxllzsxx: NeuronKit: spreading activation drops NaN, infinite and negative edge weights at the lens boundary in both ports, so such input returns the activations of the valid edges instead of aborting (SPEC C-16, section 7.1); the Swift lens body carries explicit types so it type-checks fast. Doc-Level: NEURONKIT_SPEC minor.
- wkupkusoystpwpyvzukkwvmkuzxxlzzz: NeuronKit: topology signature eleven counts, Rust tombstone instants from each row audit trail, governor store parameter dropped

## 10.1.0 -- 2026-12-09

- zosslmlysptqtzmzkosllvypmoqwqqxv: land zosslmlysptqtzmzkosllvypmoqwqqxv (zone/orc)
- nmssrqzquvmpkvmytqsxqqrlunzxtonl: NeuronKit: the maintenance daemon scans for the I-3 secret + public forbidden combination again, both ports (fix-forward of Kong's I-3 finding); SPEC and INTERFACE name it; doc cites re-anchored after the M3 small-files splits

## 10.1.1 -- 2026-12-09

- wptoyunrwmkquwsrlolsvmttsyvqzkyq: land wptoyunrwmkquwsrlolsvmttsyvqzkyq (orc)

## 10.2.0 -- 2026-12-09

- nlzplmmtoyntprzqtsyrmpuokrxrxwzt: land nlzplmmtoyntprzqtsyrmpuokrxrxwzt (NeuronKit)

## 10.2.1 -- 2026-12-09

- nuvwrrwwrywqpoltlkyvrzslxpooxyww: orc: spec text for published NeuronKit and mootx01 code. NEURONKIT_SPEC C-19 names LocusKit's fail-closed provenance decode; 12.6.1 counts a failed claim, estateNotOpen on a closed estate included, as an error; theta retrain duty anchors re-pinned; Ok(false) defined once. MOOTX01_CLI_INTERFACE and MOOTX01_CLI_SPEC state the closed-estate line drain and dream print. Doc-Level: minor

## 10.2.2 -- 2026-12-09

- lzqylpvvoyuvxwppsrtwzzlsyqrxkktz: NeuronKit: the Rust retrain-basis duty doc, its record_retrain_outcome call comment and NEURONKIT_INTERFACE state that on a handle no longer open no retrain outcome is recorded and no census changes, while the entry census cursor is still dropped (GeniusLocusKit's registry-first stale-handle behaviour). Comment and doc lines only; the Swift twin already matched.

## 11.0.0 -- 2026-12-10

- oypowmllywwxwzxkmlwkylmxsovrznso: land oypowmllywwxwzxkmlwkylmxsovrznso (NeuronKit)
- ssytosztvsmrkournmzvltvmvttzznus: land ssytosztvsmrkournmzvltvmvttzznus (orc)

## 11.0.1 -- 2026-12-10

- rzlpknqsrponnlurpoluxwstzmlmrvov: land rzlpknqsrponnlurpoluxwstzmlmrvov (orc)

## 11.1.0 -- 2026-12-10

- pkutlnpytupkzymoquwtsyswtnvolnvm: NeuronKit: nk-policy-load-result. Rust DreamingPolicyStore gains try_load_policy -> Result<Option<DreamingPolicy>, DreamingPolicyLoadError>: Err for a GLK meta error (kept typed) or a poisoned coordinator, Ok(None) for an absent or undecodable value (Swift parity, NEURONKIT_SPEC 6, INTERFACE :1084-1086). Default body wraps load_policy so AriaMcpKit's caller and conformer compile unchanged; the estate and in-memory stores override it. load_policy stays until AriaMcpKit adopts the new read. ZIT for absent, saved, malformed, stale handle and poisoned lock; unit cases in dreaming_cycle.rs. No doc file edited: SPEC/INTERFACE drafts go to Orc.

## 11.1.1 -- 2026-12-10

- trwnoqlmkpxsxwvnmptlkonyxrsmyyvv: docs: GENIUSLOCUSKIT_SPEC I-8 and K-284 for GLK now stage 4 (propose, addDiaryEntry, vagueRecall and associate take a staged now); NEURONKIT_INTERFACE/SPEC try_load_policy; ARIA_MCP_INTERFACE: both ports run the four REM cycles

## 12.0.0 -- 2026-12-10

- txsslxmzlqysvqyqvxynqzxmzxnytums: NeuronKit: nk-sink-now. The Swift dreaming and maintenance sinks pass the caller's cycle instant to GLK propose(_:_:now:) and addDiaryEntry(in:_:now:), so no NeuronKit call relies on a GLK now default. DreamingProposalSink and MaintenanceProposalSink gain recordCycleDiary(_:now:) (GLK addDiaryEntry: now is the caller's instant, never derived from entry.filedAt; GENIUSLOCUSKIT_SPEC I-8); the daemons pass their cycle now; every test conformer takes it. The public init(handle:kit:) is unchanged. The stored Swift proposal row now carries the cycle now. Unit tests show both sinks hand the caller's now to GLK; an integration test shows the stored proposal's filedAt is the cycle now. Rust already passed self.now; no Rust change. No doc file edited: NEURONKIT_SPEC/INTERFACE drafts (Doc-Level major) go to Orc. FIX-FORWARD: packages/kits/NeuronKit/Tests/NeuronKitTests/EstateMaintenanceSinkTests.swift:14-30 (sev 3): fake actor MaintenanceAdapterWrites lives in the test file; small-files rule 4 puts it in a support file beside the tests. FIX-FORWARD: packages/kits/NeuronKit/Tests/Integration/NeuronKitIntegrationTests/EstateMaintenanceSinkTests.swift:129 (low): test named 'recordCycleDiary stores the cycle instant' passes only because filedAt equals the instant; name it for filedAt. FIX-FORWARD: packages/kits/NeuronKit/rust (low, parity): the Swift sink-now unit assertions have no Rust twin; the Rust diary entry has no filedAt, so a twin checks only the now handover. FIX-FORWARD: docs/reference/GENIUSLOCUSKIT_SPEC.md:3881-3882 (sev 2, boundary, GeniusLocusKit): says the NK sink's now stamps only the topology event and cites recordCycleDiary(_:); both false now. FIX-FORWARD: docs/reference/GENIUSLOCUSKIT_SPEC.md:2081-2083 (low, GeniusLocusKit): I-8 lists addDiaryEntry as a verb with no now; it has a staged one.

## 12.0.1 -- 2026-12-10

- omvqlzpzlvoywpqvznnupnwmrxwlvtso: land omvqlzpzlvoywpqvznnupnwmrxwlvtso (orc)

## 12.0.2 -- 2026-12-10

- yupvsoupymslknynlrulorpxwxrwrszt: land yupvsoupymslknynlrulorpxwxrwrszt (orc)

## 12.0.3 -- 2026-12-10

- yqrysppurmysmknuyvuptskkqqsprklw: docs: ADR 0026 and ENCODER_MODEL_PACKAGING: a Neural Engine model may ship as two flat Core AI assets (<A>-embed.aimodel + <A>-encode.aimodel), and a directory holding one of the pair is not a usable model; NEURONKIT_INTERFACE DreamingPolicyStore has try_load_policy as its one read (load_policy removed); NativeLLMLingua fp16 id-lookup placement matches its measured table. Doc-Level: major

## 12.0.4 -- 2026-12-11

- wmtpvltuvoxzotpmpmkqvluzpxkpmuwy: squash zone/orc

## 12.0.5 -- 2026-12-11

- okxxyzrposquymkkuuktltroukrvyvtu: squash zone/orc

## 12.1.0 -- 2026-12-21

- yzkxvkzlnyvozlqtornusrktroprsnvp: NeuronKit: the AutonomicGovernor preference scan no longer fails with tooManyCompetitors on estates with more than 200 candidate rooms. PreferenceOutcomes.fitterRecords(traces:) (Swift) and preference_fitter_records (Rust) take the 1,000-trace window, build the records and keep the 200 rooms with the most endorsements plus dismissals (ties by ascending label), returned in label order; both scan duties fit only those. learnedPreference keeps its throw for direct callers. NEURONKIT_SPEC 6 and 7.3 and NEURONKIT_INTERFACE describe the cap. Requests: nk-preference-scan-competitors, nk-preference-scan-docs-2 (Orc 79341, creator 79337).
- olvuxsmltpkrxmyrxmwxnmvynykttkvt: land olvuxsmltpkrxmyrxmwxnmvynykttkvt (orc)

## 12.1.1 -- 2026-12-23

- nxntrknwklklosqqylopuonzzkpnlrrt: docs(orc): reapply the designer's spec work held back for the recovery batch: ADRs 0206-0230 with their spec and interface lines, public twins and jin.toml (the reverse of the recovery back-out; ConvergenceKit spec lines already on develop)

## 12.2.0 -- 2026-12-24

- utrpzqsymylqzqstpmzosonqxmxqoyku: land utrpzqsymylqzqstpmzosonqxmxqoyku (NeuronKit)

## 12.3.0 -- 2026-12-24

- yukllunsmopkomuwlnnpkrqvsorvvznr: land yukllunsmopkomuwlnnpkrqvsorvvznr (NeuronKit)

## 12.3.1 -- 2026-12-24

- xxupyrykvuyuwottzzxopoptosztnxzr: orc: kit docs homes, spec rulings and public twins since 13d41671cb

## 12.4.0 -- 2026-12-24

- lyslrvxzmnlopmkswztprskxpoplrqyt: NeuronKit fix-forwards on utrpzqsy and vpxsxulk: the REM-ALPHA drained-queue tests pin the 300 s timer boundary in both ports (utrpzqsy#10, #11); a public whole-millisecond REM-ALPHA reward window bound, rem_alpha_reward_window_since_ms / remAlphaRewardWindowSinceMs(now:), both ports, with NeuronKit's one floor-to-millisecond shared with the governor (vpxsxulk#17); Rust graph analytics and centrality gate on GLK topology_change_signature (the three-count gate is deleted) and graph analytics records the change mark whatever the handler outcome, both ports; the background KG-read ZIT proves each read site (utrpzqsy#1, #3, #4).

## 12.5.0 -- 2026-12-24

- ksqzuwwmvqxvoxwoplxpluswvxxrnuur: land ksqzuwwmvqxvoxwoplxpluswvxxrnuur (NeuronKit)

## 12.6.0 -- 2026-12-25

- lqnkskywqmyqsxysloltpyvllvrpunyp: NeuronKit: expose the records-level preference cap (PreferenceOutcomes.cappedRecords / preference_cap_records), saturating in both ports; fitterRecords and preference_fitter_records call it. SPEC 7.3 and INTERFACE updated.

## 12.6.1 -- 2026-12-28

- konzouuzqwpklwwottvzzvqmnszxokoy: land konzouuzqwpklwwottvzzvqmnszxokoy (orc)

## 12.6.2 -- 2026-12-28

- nmznspsmvtmyumrnxwytrlqrwrzxpwmt: land nmznspsmvtmyumrnxwytrlqrwrzxpwmt (orc)
