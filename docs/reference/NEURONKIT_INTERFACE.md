---
title: NeuronKit Interface
status: active
version: 12.6.1
spec_type: kit
authors: MOOTx01 maintainers
date: 2026-12-28
description: "5.1.0: GLK 16.1.0 implements the R-284 dreamed-tunnel sink in both ports; REM-ALPHA candidates that pass § 12.5 write dreamed tunnels through that GeniusLocusKit sink instead of proposals; code and tests changed; MINOR. 5.0.1: test cleanup and new coverage in both ports; GLK branch coverage and remaining gaps clarified; drift comments corrected to base-2 (bits); no requirement or public surface change (PATCH). 5.0.0: Swift `deriveBranch` takes a required trailing `now: Date`, forwarded unchanged to GLK with no default, wall-clock read or overload; Rust is unchanged; the branch section and parity row record source-verified stored-row clocks, derive test twins and absent Swift promote and merge stored-time twins; K-811 is not declared closed; MAJOR, a required public parameter (VERSIONING.md § 1.1). 4.0.0: the Swift `promoteBranch` and `mergeDrawers` signatures in § 3 and the branch-operations parity row take a required trailing `now: Date`, forwarded unchanged to GLK `glkPromoteBranch` / `glkMergeDrawers` (no default, no wall-clock read, no fallback); the Rust forwards are unchanged; the clock note states the stored-row time limit (S-282, K-811, still open downstream) and the Swift-vs-Rust derive `now` asymmetry; BUG K-425 is closed at the NeuronKit-to-GLK boundary; MAJOR, a required public parameter (VERSIONING.md § 1.1). 3.1.6: the Swift `hybridRecall` signature comment, § 4 and the parity row state that Swift forwards an error from its recall-tuning and chest-diversity preference reads unchanged, as Rust forwards its preference read's error; those reads fail only with `estateNotOpen`, which `recall` raises for the same handle, so no Swift test distinguishes them; the Swift `HybridRecall.swift` anchors in § 7 and § 8 follow the current lines; no signature change. 3.1.5: the hybrid recall signature blocks, § 4 and the parity row state each port's call order: Rust `hybrid_recall` runs the `recall` verb first (a stale or quiesced handle fails there with `EstateNotOpen` or `EstateQuiesced`), then reads the chest-diversity preference only when the caller's `chest_diversity` is false and returns that read's error (`UnderlyingEstateFailure` under the verb `preferenceTable` when the estate has no preference table); Swift `hybridRecall` reads the recall tuning and the preference before `recall` through `try?` and fails with recall's same `estateNotOpen` while the handle's open state does not change concurrently; the parity row says no deterministic Swift input distinguishes the two; the Rust `hybrid_recall.rs` source anchors follow the current lines; no contract, code or signature change. 3.1.4: the hybrid recall signatures state their error contract: Rust `hybrid_recall` returns the chest-diversity preference read's `VerbDispatchError` unchanged (the read runs only when the caller's `chest_diversity` is false); Swift `hybridRecall` throws `estateNotOpen` for a handle that is not open, from its provisioned reads or the recall verb; the Rust tests in `hybrid_recall_preference_read.rs` are listed and paired in the parity row; no signature change. 3.1.3: the autonomic governor parity row pairs the K-327 gc-sweep test across ports by name (K-594); the Swift test target has QueueKit and PersistenceKitSQLite as test-only dependencies; no signature change. 3.1.2: classification note only. The Rust `GovernorReport` field `graph_analytics_fired` added at 2.2.0 is a breaking change (MAJOR under VERSIONING.md §1.1, S-174), booked MINOR in error; 2.2.0 is not renumbered and the field is carried by 3.0.0 (S-175). No contract, behavior, code, test or signature change. 3.1.1: wording only. Internal attribution names, report filenames and working-label prefixes are removed from the prose; the session-id rule keeps its R-149 and K-79 citations. No contract, behavior, version or ruling change. 3.1.0: the dreaming seam listing is labelled CURRENT IMPLEMENTATION, and the intended R-284 dreamed-tunnel write (create one dreamed tunnel for a passing REM-ALPHA candidate; audited same-id unretire of a retired dreamed pair; performed by the GeniusLocusKit dream sink) is stated as a separate, unimplemented note; no signature, code or test changed. 3.0.2: the partial-recall labels move from SPEC § 7.5 to § 7.7 (anomaly and drift stay at § 7.5), and the FingerprintBlock and PartialMatch concordance anchors follow the current source lines; no signature, code or test changed. 3.0.1: the `mootx01 upgrade` re-key of topology snapshot rows is retired (S-68 amended 2026-10-25, K-580). The sink methods' uppercase hyphenated estate UUID key is unchanged; lowercase rows are neither re-keyed nor read, and the next snapshot re-folds (lays out) the map once. No code or test changed. 3.0.0: `distillCluster` / `distill_cluster` take `renderLimits` / `render_limits` as a required parameter in both ports (no default; Swift and Rust calls that omit it no longer compile), booked MAJOR per VERSIONING.md §1.1 (K-648); the interface text is unchanged from 2.6.0. 2.6.0 (booked MINOR in error; rebooked 3.0.0, K-648): `distillCluster` / `distill_cluster` take `renderLimits` / `render_limits` (`ReferenceExpansionLimits`, ContextDistillLib) from the caller; no default in either port; the lens holds no limits; the result's `distilledText` / `distilled_text` is empty when none is passed; `uncertain` is `0.4 <= confidence < 0.7`; ContextDistillLib is a direct dependency. 2.5.2: topology snapshot sink methods and their uppercase hyphenated estate UUID key are explicit (K-580, S-68); twin coverage (K-579), the K-594 gc-sweep test exception and verified governor anchors are recorded. 2.5.1: governor source anchors re-verified against the current Rust and Swift content; no contract change. 2.5.0: the Rust governor mints its signals lane through GLK `SerialLaneScheduler::for_estate` (K-326 closed); Rust-only pending registration while no lane exists (R-271), replayed when the lane mints; the gc sweep calls `sweep_stale_in_flight` when a lane exists (K-327); K-97 narrowed to the DrawerStore half and open. 2.4.0: both production dreaming sinks emit think per stored proposal across ALPHA, event-pump and THETA paths; stored row ids, epoch-second timestamps and the estate UUID case parity note are explicit; sink and governor source anchors verified. 2.3.3: reasoning-surface citations point to the existing SPEC anchors and ScenarioProfile report construction is explicit; no contract change. 2.3.2: the Rust branch forwards' `now` is epoch milliseconds, the unit of LocusKit `Drawer.filed_at`; the 2.3.0 seconds statement was wrong (R-265, K-433). 2.3.1: the Swift GLK verbs' missing time parameter is labelled BUG K-425 and the Swift `promoteBranch` Void return BUG K-426 in the branch-operations row and its Status cell; the four Swift refusal tests (terminal and untracked branches) are twinned; the three Rust now-passthrough tests have no Swift twin (BUG K-425). 2.3.0: the Rust port forwards branch operations (`neuron_kit::branch_ops`: `derive_branch`, `promote_branch`, `merge_drawers`) to GeniusLocusKit; the Swift-only branch divergence is closed (K-286). 2.2.1: governor source anchors re-pointed after the graph-analytics and HNSW reclaim insertions; no contract change. 2.2.0: both governors run the graph-analytics duty and report the HNSW reclaim (K-289, K-290); the Swift and Rust GovernorReport fields are in parity, and the Rust graph-analytics handler and cadence setters are documented. 2.1.0: the Rust estate sinks hold `now` in epoch milliseconds (R-221, K-277); the ScoredLane asymmetry cites BUG K-155; the B-1 divergence notes cite BUG K-97. 2.0.5: NeuronKitLogging defaults to com.mootx01.kit; its enum anchor is corrected; aligned with SPEC 2.0.5 (K-97 citations). 2.0.4: no signature change; aligned with SPEC 2.0.4 (K-96 THETA baseline). 2.0.3: documentation-only correction of lens results, SolverBandit, lattice-helper visibility, dreaming observations and MaintenancePolicy to the live code. 2.0.2: no signature change; aligned with the SPEC (checked THETA vocabulary narrowing, test twin names). 2.0.1: no signature change; aligned with the SPEC after the two unused Swift LocusKit imports were removed. 2.0.0: Rust Result-based dreaming seams and GLK-bound performance-health construction; scoped maintenance defers the duty until locks are released; opaque session identity. 1.41.0: aligned with the SPEC's bounded autonomic housekeeping seams and read-only LocusKit value-type exception; public signatures unchanged; the pruneRecallTraces and updateEnrichmentStatus comments name their call sites and outcomes. 1.40.1: Rust recall telemetry converts the caller's epoch milliseconds to epoch seconds at the stamp, matching Swift; no signature change. 1.40.0: Swift ReductionCandidate.from(hit:coarseRank:nodeNames:) resolves room to the room's display name, as Rust from_hit does; the room divergence is closed. 1.39.0: Rust port parity: EstatePerformanceHealthDuty, DreamingDaemon::run_cycle_for_kind and KG_FACT_GROUP_CAP in Rust, dream and perf_health telemetry from both ports, maintenance ages in seconds, and a lowercase hyphenated default session id. 1.38.0: caller-owned dreaming session ids and telemetry now in both ports, with an injectable governor session-id source alongside its clock. Interface contract for NEURONKIT. 1.36.0: governor change watermarks are read before the load in both ports; Swift seams internal. 1.35.1: concordance and suite names follow the renamed test files and behaviour names. 1.35.0: stop and join in both ports; Rust GovernorStop, GovernorThread, spawn and spawn_with_before_tick are additive; Swift requestStop, isStopRequested, stop() async and inFlightDutyCount. 1.23.0: gated_compositions() always returns an empty list; dense-fused composition is always active. 1.24.0: MaintenanceCategories and the category-scoped cycle entry (triggerMaintenanceCycle(now:categories:) / run_cycle_scoped) in both ports; GovernorReport.maintenanceFired and the fingerprint-drift fields are gone. 1.25.0: manifest-backed policy stores use GLK handle-scoped meta verbs. 1.27.0 (F11 security-hardening fix): CorpusGrowthProbe.reindex / ThetaBasisRetrainHook.retrain (Swift) return a completion Bool instead of Void. 1.34.0: synced to the code in both ports (layout, seams, signatures, errors, conformance commands and suites, concordance anchors, telemetry); surface the code lacks is kept and marked as a known divergence (BUG); version aligned with NEURONKIT_SPEC. Earlier, 2.4.1: the estate string in Think events, the VizGraph centrality.score and topology `estate` tags, and the neuronkit.recall.* `estate` tag is uppercase hyphenated in both ports (K-566, S-57); the parity note is removed. The Rust sink, hybrid-recall and governor source anchors point to the current lines. 2.4.0: both production dreaming sinks emit think per stored proposal across ALPHA, event-pump and THETA paths; stored row ids, epoch-second timestamps and the estate UUID case parity note are explicit; sink and governor source anchors verified. 2.3.3: reasoning-surface citations point to the existing SPEC anchors and ScenarioProfile report construction is explicit; no contract change. 2.3.2: the Rust branch forwards' `now` is epoch milliseconds, the unit of LocusKit `Drawer.filed_at`; the 2.3.0 seconds statement was wrong (R-265, K-433). 2.3.1: the Swift GLK verbs' missing time parameter is labelled BUG K-425 and the Swift `promoteBranch` Void return BUG K-426 in the branch-operations row and its Status cell; the four Swift refusal tests (terminal and untracked branches) are twinned; the three Rust now-passthrough tests have no Swift twin (BUG K-425). 2.3.0: the Rust port forwards branch operations (`neuron_kit::branch_ops`: `derive_branch`, `promote_branch`, `merge_drawers`) to GeniusLocusKit; the Swift-only branch divergence is closed (K-286). 2.2.1: governor source anchors re-pointed after the graph-analytics and HNSW reclaim insertions; no contract change. 2.2.0: both governors run the graph-analytics duty and report the HNSW reclaim (K-289, K-290); the Swift and Rust GovernorReport fields are in parity, and the Rust graph-analytics handler and cadence setters are documented. 2.1.0: the Rust estate sinks hold `now` in epoch milliseconds (R-221, K-277); the ScoredLane asymmetry cites BUG K-155; the B-1 divergence notes cite BUG K-97. 2.0.5: NeuronKitLogging defaults to com.mootx01.kit; its enum anchor is corrected; aligned with SPEC 2.0.5 (K-97 citations). 2.0.4: no signature change; aligned with SPEC 2.0.4 (K-96 THETA baseline). 2.0.3: documentation-only correction of lens results, SolverBandit, lattice-helper visibility, dreaming observations and MaintenancePolicy to the live code. 2.0.2: no signature change; aligned with the SPEC (checked THETA vocabulary narrowing, test twin names). 2.0.1: no signature change; aligned with the SPEC after the two unused Swift LocusKit imports were removed. 2.0.0: Rust Result-based dreaming seams and GLK-bound performance-health construction; scoped maintenance defers the duty until locks are released; opaque session identity. 1.41.0: aligned with the SPEC's bounded autonomic housekeeping seams and read-only LocusKit value-type exception; public signatures unchanged; the pruneRecallTraces and updateEnrichmentStatus comments name their call sites and outcomes. 1.40.1: Rust recall telemetry converts the caller's epoch milliseconds to epoch seconds at the stamp, matching Swift; no signature change. 1.40.0: Swift ReductionCandidate.from(hit:coarseRank:nodeNames:) resolves room to the room's display name, as Rust from_hit does; the room divergence is closed. 1.39.0: Rust port parity: EstatePerformanceHealthDuty, DreamingDaemon::run_cycle_for_kind and KG_FACT_GROUP_CAP in Rust, dream and perf_health telemetry from both ports, maintenance ages in seconds, and a lowercase hyphenated default session id. 1.38.0: caller-owned dreaming session ids and telemetry now in both ports, with an injectable governor session-id source alongside its clock. Interface contract for NEURONKIT. 1.36.0: governor change watermarks are read before the load in both ports; Swift seams internal. 1.35.1: concordance and suite names follow the renamed test files and behaviour names. 1.35.0: stop and join in both ports; Rust GovernorStop, GovernorThread, spawn and spawn_with_before_tick are additive; Swift requestStop, isStopRequested, stop() async and inFlightDutyCount. 1.23.0: gated_compositions() always returns an empty list; dense-fused composition is always active. 1.24.0: MaintenanceCategories and the category-scoped cycle entry (triggerMaintenanceCycle(now:categories:) / run_cycle_scoped) in both ports; GovernorReport.maintenanceFired and the fingerprint-drift fields are gone. 1.25.0: manifest-backed policy stores use GLK handle-scoped meta verbs. 1.27.0 (F11 security-hardening fix): CorpusGrowthProbe.reindex / ThetaBasisRetrainHook.retrain (Swift) return a completion Bool instead of Void. 1.34.0: synced to the code in both ports (layout, seams, signatures, errors, conformance commands and suites, concordance anchors, telemetry); surface the code lacks is kept and marked as a known divergence (BUG); version aligned with NEURONKIT_SPEC."
package: NeuronKit
languages: [swift, rust]
relates_to:
  - NEURONKIT_SPEC.md  (the contract this interface implements)
purpose: |
  Public API surface of NeuronKit in both ports: the lattice-anchor
  inference path, the hybrid-recall + MMR reasoning surface, context
  synthesis, branch operations, the migration benchmark, tournament
  ranking, the Bradley-Terry batch MLE fitter, the dreaming and
  maintenance autonomic daemons with their seam protocols, and the
  reasoning-lens surface: the structural, topic, preference, and
  prediction lenses that shape the gated SubstrateML / GeniusLocusKit
  math primitives into substrate-shaped reasoning results. The
  companion SPEC carries the behavioral contracts (invariants I-1…I-18,
  behaviors B-1…B-8, conformance C-1…C-18).
---

# NeuronKit Interface

## Composition interface (ADR-035)

Worker/resource admission is implemented in GLK and consumed inside its existing
fact-extraction and learned filing duties. No new NeuronKit protocol requirement
is introduced. Existing governor and `ThetaBasisRetrainHook`/`CorpusGrowthProbe`
callers remain compatible.

| Existing composition dependency | Current owner / interface |
|---|---|
| Trusted preferred-worker decision and claim | GLK `PreferredWorkerContext.status` / `.admit`; Rust also has additive `_with_execution` methods |
| Live local input | GLK `LocalExecutionInputProvider`, `setLocalExecutionInputProvider` / `set_local_execution_input_provider`; per-estate slot clears on close |
| Bounded eligibility report | GLK `LocalExecutionAdmission.evaluate` / `local_execution_admission`; `DutyEligibility`, `LocalExecutionReport` |
| Effective status and local presets | GLK `localExecutionEligibility` / `local_execution_eligibility`, `localWorkerChoices` / `local_worker_choices` |
| Feature consumers | GLK fact duty and `runLatticeScoreBatch` / `run_lattice_score_batch`; default background requests remain source-compatible |

`DutyEligibility` has runnable, deferredToProvider, waitingResource, disabled and
unavailable cases; `LocalExecutionReport` carries eligibility, reason and
maximumSources. These are GLK values, not a new NeuronKit `ProducerSelection`
protocol. `foregroundSingleSource` must be explicitly selected and still pass
local-mode, foreground and resource checks. Ordinary mobile batches require
foreground and external power; missing data is not evidence of charging.

Apple composition reuses app lifecycle/power and ProcessInfo. Rust has pure
input parity and injection only. Neither port gains authorization for background
model execution from an unrelated iOS refresh task. See the current
[GLK interface](GENIUSLOCUSKIT_INTERFACE.md) for exact public names.


This interface covers the full NeuronKit surface in both ports, including
the reasoning-lens surface, nine result types (§ 2) and eight lens
functions (§ 3), specified as first-class bilingual design (SPEC § 7,
§ 8; C-18). The lens functions share one signature set across the Swift
and Rust legs.

## § 1: Package layout

**Swift:** `packages/kits/NeuronKit/`

- `Sources/NeuronKit/NeuronKit.swift`: the `NeuronKit` namespace,
  `inferLatticeAnchor`, the `dreamingDaemon` Interface, `LinguisticPipelineMode`
- `Sources/NeuronKit/LatticeAnchorInference.swift`: `LatticeAnchorInference`,
  `AnchorConfidence`, `EnrichmentStatus`
- `Sources/NeuronKit/NeuronKitLogging.swift`: `NeuronKitLogging` (the
  OSLog subsystem every NeuronKit `Logger` binds; default `com.mootx01.kit`)
- `Sources/NeuronKit/HybridRecall.swift`: `hybridRecall`,
  `RecallFrameTuning`, `RecallStream` (+ `Page`), `Drawer` typealias,
  `ScoredLane`, `NeuronKit.shingleSimilarity`
- `Sources/NeuronKit/MMRRank.swift`: standalone Engram-distance `mmrRank`
- `Sources/NeuronKit/ContextSynthesizer.swift`: `ContextSynthesizer`,
  `ContextDocument`
- `Sources/NeuronKit/ScenarioProfile.swift`: `ScenarioProfile`
- `Sources/NeuronKit/SolverBandit.swift`: `SolverBandit` (+ nested `Arm`), the
  Thompson-Sampling trigger-mode selector
- `Sources/NeuronKit/EstateManifestPolicyStore.swift`:
  `EstateManifestDreamingPolicyStore`, `EstateManifestMaintenancePolicyStore`
- `Sources/NeuronKit/Timing/TimingDerivation.swift`: `TimingAuditEvent`,
  `TimingDerivation`, `deriveTimings(events:sinceExclusiveMs:)`
- `Sources/NeuronKit/BranchOps.swift`: `deriveBranch` / `promoteBranch` /
  `mergeDrawers`
- `Sources/NeuronKit/BenchmarkAlgorithm.swift`: `benchmark`, `BenchmarkReport`
- `Sources/NeuronKit/BenchmarkScoring.swift`: `BenchmarkScoring` (enum, nested `Score`), `BenchmarkScoring.score(…)`
- `Sources/NeuronKit/Tournament.swift`: `runTournament`, `TournamentReport`,
  `BranchScore`, `DisqualifiedBranch`, `DisqualificationReason`
- `Sources/NeuronKit/Tournament/BradleyTerry.swift`: `bradleyTerry`,
  `MOOTx01Error`
- `Sources/NeuronKit/Tournament/BradleyTerryScore.swift`,
  `Sources/NeuronKit/Tournament/PairwiseOutcome.swift`
- `Sources/NeuronKit/Lenses/Keystones.swift`: `keystones`, `Keystone`
- `Sources/NeuronKit/Lenses/Constellation.swift`: `constellations`,
  `Constellation`
- `Sources/NeuronKit/Lenses/SpreadingActivation.swift`:
  `spreadingActivation`, `Activation`
- `Sources/NeuronKit/Lenses/ThemeWeather.swift`: `themeWeather`,
  `recencyWeight`, `CategoryMomentum`
- `Sources/NeuronKit/Lenses/LatentThemes.swift`: `latentThemes`,
  `LatentThemes`, `ThemeLoading`
- `Sources/NeuronKit/Lenses/Bias.swift`: `representationBias`
- `Sources/NeuronKit/Lenses/NeuronKit+LearnedPreference.swift`: `learnedPreference`
- `Sources/NeuronKit/Lenses/CategoryBias.swift`: `CategoryBias`
- `Sources/NeuronKit/Lenses/PreferenceStrength.swift`: `PreferenceStrength`
- `Sources/NeuronKit/Lenses/Anticipation.swift`: `anticipate`,
  `ActionObservation`, `ActionPrediction`
- `Sources/NeuronKit/Lenses/AnomalyScan.swift`: `anomalies`, `Anomaly`
- `Sources/NeuronKit/Lenses/Drift.swift`: `drift`, `DriftScore`
- `Sources/NeuronKit/Lenses/PartialRecall.swift`: `partialRecall`,
  `FingerprintBlock`, `PartialMatch`
- `Sources/NeuronKit/Lenses/MindOverlap.swift`: `dpSummary`, `summaryOverlap`
- `Sources/NeuronKit/Lenses/Distillation.swift`: `distillCluster`,
  `DistillationLensResult`, `InjectionDepth`
- `Sources/NeuronKit/Lenses/HMMFeatureExtractor.swift`: `hmmFeatureExtractor`
  (the production HMM-tagger-backed `DistillationPipeline.FeatureExtractor`)
- `Sources/NeuronKit/Lenses/MomentSignature.swift`: `momentSignature`,
  `MomentSignatureResult`, `WindowRank`
- `Sources/NeuronKit/Lenses/Rhythm.swift`: `rhythm`, `DominantPeriod`
- `Sources/NeuronKit/Lenses/Precedence.swift`: `precedence`, `AntecedentRank`
- `Sources/NeuronKit/Lenses/Complexity.swift`: `complexity`, `ComplexityResult`
- `Sources/NeuronKit/Lenses/Calibration.swift`: `calibrate`, `CalibratedValue`
- `Sources/NeuronKit/Lenses/StructureGraph.swift`: internal `StructureGraph`
  adjacency builder shared by the structure lenses (not public)
- `Sources/NeuronKit/Lenses/TopologyAnalysis.swift`: `NeuronKit.graphTopology`,
  the `Topology*Input` descriptors, `GraphTopology*` outputs, and the
  `topologyMaxPasses` / `topologyMaxLevels` / `topologyResolution` /
  `kgFactCliqueCap` constants
- `Sources/NeuronKit/Lenses/TopologyProjection.swift`: internal
  `PersistentTopologyProjection` / `TopologyProjector` (not public; used by the
  governor's topology-snapshot duty)
- `Sources/NeuronKit/Lenses/NodeMotion.swift`: `NodeMotion`, `NodeAnomaly`,
  `NodeMotionLens` (diffusion node-layer lens: `fold`, `classify`, `run`, `anomaly`)
- `Sources/NeuronKit/Lenses/QueryPrecision.swift`: `NeuronKit.queryPrecision`,
  `NeuronKit.hasDistinctiveTokens`, `NeuronKit.containmentSatisfied`
- `Sources/NeuronKit/Dreaming/CorpusGrowthProbe.swift`: `CorpusGrowthProbe`
  protocol, `EstateCorpusGrowthProbe`, `autoReindexVocabGrowthFraction`,
  `autoReindexVocabGrowthFloor`
- `Sources/NeuronKit/Dreaming/DreamingDaemon.swift`: `DreamingDaemon` (actor),
  `DreamingSubstrateReader`, `DreamingProposalSink`, `DreamingCycleReport`
- `Sources/NeuronKit/Dreaming/DreamingPolicy.swift`: `DreamingPolicy`,
  `DreamingDaemonState`, `DreamingPolicyStore`, `InMemoryDreamingPolicyStore`
- `Sources/NeuronKit/Dreaming/DreamingPolicy+RemAlphaRewardWindow.swift`:
  `DreamingPolicy.remAlphaRewardWindowSince(now:)`
- `Sources/NeuronKit/Dreaming/DreamingPolicy+RemAlphaRewardWindowSinceMs.swift`:
  `DreamingPolicy.remAlphaRewardWindowSinceMs(nowEpochMs:)` and
  `remAlphaRewardWindowSinceMs(now:)`
- `Sources/NeuronKit/Dreaming/DreamingDecision.swift`: `DreamingDecision`
  (pure decision core; nested `Observation` / `EmittedCandidate` / `Outcome`)
- `Sources/NeuronKit/Dreaming/DreamingTriggerMode.swift`: `DreamingTriggerMode`
- `Sources/NeuronKit/Dreaming/RewardSource.swift`: `RewardSourceKind`,
  `RewardSource`, `RecallTraceRewardSource`, `ExplicitDiaryRewardSource`
- `Sources/NeuronKit/Dreaming/RemCycleTable.swift`: `RemCycleKind`,
  `RemCycleEntry`, `remCycleTable`
- `Sources/NeuronKit/Dreaming/HNSWGraphMaintenance.swift`: `HNSWGraphMaintenance`
  protocol (the BETA HNSW maintenance seam)
- `Sources/NeuronKit/Dreaming/ThetaBasisRetrainHook.swift`:
  `ThetaBasisRetrainHook`, `EstateThetaBasisRetrainHook`
- `Sources/NeuronKit/Dreaming/EstateDreamingReader.swift`,
  `Sources/NeuronKit/Dreaming/EstateDreamingSink.swift`: the GLK-bound
  `EstateDreamingReader` / `EstateDreamingSink` seam adapters
- `Sources/NeuronKit/Maintenance/MaintenanceDaemon.swift`: `MaintenanceDaemon` (actor)
- `Sources/NeuronKit/Maintenance/MaintenancePolicy.swift`: `MaintenancePolicy`,
  `MaintenanceDaemonState`, `MaintenancePolicyStore`, `InMemoryMaintenancePolicyStore`
- `Sources/NeuronKit/Maintenance/MaintenanceSeams.swift`: `MaintenanceSubstrateReader`
- `Sources/NeuronKit/Maintenance/MaintenanceProposalSink.swift`: `MaintenanceProposalSink`
- `Sources/NeuronKit/Maintenance/PerformanceHealthDuty.swift`,
  `LearnedReferenceObservation.swift`, `MaintenanceCategories.swift`,
  `MaintenanceCycleReport.swift`: the type each file is named after
- `Sources/NeuronKit/Maintenance/MaintenanceDecision.swift`: `MaintenanceDecision`
  (pure decision core; nested `Category` / `Decision` / `AuditVerdict` /
  `AgedRow` / `DriftRow` / `Outcome`; `Category.disciplineViolation` carries
  the I-3 forbidden-combination scan)
- `Sources/NeuronKit/Maintenance/MaintenanceDecision+Decide.swift`:
  `decide(audit:forbiddenDrawerIDs:agedActive:…)`, the pure decision the I-3
  scan feeds
- `Sources/NeuronKit/Maintenance/EstateMaintenanceReader.swift`,
  `Sources/NeuronKit/Maintenance/EstateMaintenanceSink.swift`,
  `Sources/NeuronKit/Maintenance/EstatePerformanceHealthDuty.swift`: the GLK-bound
  maintenance seam adapters
- `Sources/NeuronKit/Governor/AutonomicGovernor.swift`: `AutonomicGovernor`
  (actor), `GovernorReport`, `TopologyInputsToken`,
  `autonomicGovernorDefaultTopologyCadenceMs()`,
  `autonomicGovernorDefaultPoolReduceCadenceMs()`
- `Sources/NeuronKit/Governor/GraphCentralityProducer.swift`: `GraphCentralityCache`,
  `GraphCentralityAdjacency`
- `Sources/NeuronKit/Governor/PreferenceProducer.swift`: `PreferenceCache`,
  `PreferenceOutcomes`
- `Sources/NeuronKit/Governor/PreferenceOutcomes+FitterRecords.swift`:
  `PreferenceOutcomes.fitterRecords(traces:)`
- `Sources/NeuronKit/Governor/PreferenceOutcomes+CappedRecords.swift`:
  `PreferenceOutcomes.cappedRecords(_:)`
- `Sources/NeuronKit/Reduction/ReductionSignals.swift`: `ReductionCandidate`,
  `ReductionQuery`, `ReductionSignal`, `NeuronKit.reductionScore(_:query:candidate:)`
- `Sources/NeuronKit/Reduction/ReductionComposition.swift`: `WeightedSignal`,
  `ReductionComposition`, `NeuronKit.reduce(composition:query:candidates:limit:)`,
  `NeuronKit.reduceLate(composition:query:candidates:limit:survivorMultiple:hydrate:)`
- `Sources/NeuronKit/Reduction/CompositionGrid.swift`: `NeuronKit.CompositionGrid`
- `Sources/NeuronKit/Reduction/QueryDateWindow.swift`: `QueryDateWindow`,
  `QueryDateParse`, `parseQueryDateExpression`, `expandMonthOnly`,
  `windowContains`, `paddedWindow`, `isDateSeekingQuery`
- `Tests/NeuronKitTests/`, `Package.swift`

**Rust:** `packages/kits/NeuronKit/rust/` (crate `neuron-kit`, lib
`neuron_kit`)

- `src/lib.rs`: `VERSION`, `linguistic_pipeline_mode`, `infer_lattice_anchor`,
  the module list, and crate-root re-exports (for example
  `benchmark_live::benchmark` is re-exported as `benchmark_branch` and
  `benchmark_scoring::score` as `benchmark_score`)
- `src/lattice_anchor.rs`: `LatticeAnchorInference`, `LinguisticPipelineMode`,
  `AnchorConfidence`, `EnrichmentStatus`
- `src/hybrid_recall.rs`: `hybrid_recall`, `rerank`, `rerank_with_containers`,
  `page_recall`, `shingles`, `shingle_similarity`, `DrawerRow`,
  `RecallFrameTuning`, `RecallPage`
- `src/mmr_rank.rs`: standalone Engram-distance `mmr_rank` / `mmr_select`
- `src/context_synthesizer.rs`: `synthesize`, `ContextDocument`, `DrawerRowMeta`,
  and the pure helpers `make_summary`, `top_patterns`, `currently_believed_rate`,
  `make_recommendations`, `make_key_insights`, `tokens`
- `src/scenario_profile.rs`: `ScenarioProfile`
- `src/tournament.rs`: `bradley_terry`, `PairwiseOutcome`, `BradleyTerryScore`,
  `TournamentError`
- `src/benchmark_live.rs`: `benchmark`, `BenchmarkReport`
- `src/branch_ops.rs`: `derive_branch`, `promote_branch`, `merge_drawers` (one-call
  forwards to GeniusLocusKit; the crate root does not re-export them)
- `src/tournament_live.rs`: `run_tournament`, `rank_tournament`,
  `TournamentReport`, `BranchScore`, `DisqualifiedBranch`, `DisqualificationReason`
- `src/solver_bandit.rs`: `SolverBandit`, `Arm`, `DreamingTriggerMode`
- `src/dreaming_cycle.rs`: `DreamingDaemon`, `DreamingPolicy`,
  `DreamingDaemonState`, `DreamingPolicyStore`, `InMemoryDreamingPolicyStore`,
  `DreamingSubstrateReader`, `DreamingProposalSink`, `RewardSource`,
  `RewardSourceKind`, `RecallTraceRewardSource`, `ExplicitDiaryRewardSource`,
  `CorpusGrowthProbe`, `InMemoryCorpusGrowthProbe`, `ThetaBasisRetrainHook`,
  `InMemoryThetaBasisRetrainHook`, the seam value types (`RecallTraceItem`,
  `TunnelLink`, `DreamingTunnelItem`, `ProposeFrameOut`, `DreamingDiaryEntry`,
  `DreamingCycleReport`), `tunnel_key`, `rem_alpha_reward_window_since`,
  `rem_alpha_reward_window_since_ms`, `rem_alpha_reward_window_since_epoch_ms`,
  `RECALL_TRACE_RETENTION_DAYS`,
  `AUTO_REINDEX_VOCAB_GROWTH_FRACTION`, `AUTO_REINDEX_VOCAB_GROWTH_FLOOR`
- `src/dreaming_decision.rs`: pure dreaming decision core (`decide`,
  `candidate_key`, `contrastive_confidence`, `Observation`, `EmittedCandidate`,
  `Outcome`, `TEMPERATURE`, `EWC_RETENTION`)
- `src/dreaming_state_save_gate.rs`: `DreamingStateSaveGate` (re-exported at the
  crate root)
- `src/dreaming_state_save_gate/dreaming_state_save_gate_load_seeded.rs`:
  `DreamingStateSaveGate::load_seeded`
- `src/rem_cycle_table.rs`: `RemCycleKind`, `RemCycleEntry`, `rem_cycle_table()`
- `src/hnsw_graph_maintenance.rs`: `HNSWGraphMaintenance` trait,
  `InMemoryHNSWGraphMaintenance`
- `src/estate_dreaming_reader.rs`, `src/estate_dreaming_sink.rs`:
  `EstateDreamingReader<'a>`, `EstateDreamingSink<'a>` (GLK-coordinator-bound
  seam adapters; the sink's `now` is epoch milliseconds, and `retire_tunnel`
  keeps seconds)
- `src/maintenance_cycle.rs`: `MaintenanceDaemon`, `MaintenancePolicy`,
  `MaintenanceDaemonState`, `MaintenancePolicyStore`,
  `InMemoryMaintenancePolicyStore`, `MaintenanceSubstrateReader`,
  `MaintenanceProposalSink`, `PerformanceHealthDuty`, `MaintenanceCategories`,
  `MaintenanceScan` (with `forbidden_drawer_ids`), `MaintenanceCycleReport`, and the seam value types
  (`NodeInvariantRow`, `ProposeFrameOut`, `MaintenanceDiaryEntry`, `QidPendingRow`)
- `src/maintenance_decision.rs`: pure maintenance decision core (`decide`,
  `broken_tag`, `Category`, `Decision`, `AuditVerdict`, `AgedRow`, `DriftRow`,
  `Outcome`, `Inputs`; `Category::DisciplineViolation` and
  `Inputs::forbidden_drawer_ids` carry
  the I-3 forbidden-combination scan; its kind tag `disciplineViolation` maps
  to GLK `ProposalKind::DisciplineViolation`)
- `src/estate_maintenance_reader.rs`, `src/estate_maintenance_sink.rs`:
  `EstateMaintenanceReader<'a>`, `EstateMaintenanceSink<'a>` (the sink's `now`
  is epoch milliseconds; the reader takes epoch milliseconds,
  `EstateMaintenanceReader::new(.., now_epoch_ms)`, and reports ages in
  seconds). Rust has no separate
  method for Swift's `allActiveDrawers`: `build_scan` fills
  `MaintenanceScan.forbidden_drawer_ids` from its full `all_drawers` read.
- `src/estate_manifest_policy_store.rs`: `EstateManifestDreamingPolicyStore<C>`,
  `EstateManifestMaintenancePolicyStore<C>`, `CoordinatorAccess`
- `src/timing_derivation.rs`: `TimingAuditEvent`, `TimingDerivation`, `derive_timings`
- `src/query_date_window.rs`: `QueryDateWindow`, `QueryDateParse`,
  `parse_query_date_expression`, `expand_month_only`, `padded_window`,
  `shift_iso_day`, `window_contains`, `is_date_seeking_query`
- `src/topology_analysis.rs`: `graph_topology`, `epoch_to_iso8601`, the
  `Topology*Input` descriptors, `GraphTopology*` outputs, and the
  `TOPOLOGY_*` / `KGFACT_CLIQUE_CAP` constants
- `src/topology_projection.rs`: private module (`mod`, not `pub mod`) used by
  the governor's topology-snapshot duty
- `src/hmm_feature_extractor.rs`: `hmm_feature_extractor()` (the production
  HMM-tagger-backed `FeatureExtractor` fn pointer) and `DISTILLATION_STOPWORDS`.
  `hmm_extract` and `is_year` are private helpers inside this module, not
  public surface.
- `src/distillation.rs`: `distill_cluster`, `noop_extractor`,
  `DistillationLensResult`, `InjectionDepth`
- `src/benchmark_scoring.rs`: `BenchmarkScore`, `score`
- `src/query_precision.rs`: `query_precision`, `has_distinctive_tokens`,
  `containment_satisfied`, `DEFAULT_DISTINCTIVE_BONUS`
- `src/reduction_signals.rs`: `ReductionCandidate`, `ReductionQuery`, `ReductionSignal`,
  `reduction_score`, `hamming_similarity`, `lattice_anchor_similarity`, `squash`, `clamp01`,
  `temporal_text_score`, `token_exact_rate`, `reference_codes`.
  `reduction_signals::lattice_anchor_similarity` (`rust/src/reduction_signals.rs:276`)
  is public through the module path only, not re-exported at the crate root
  (`rust/src/lib.rs:157-159`). Its Swift twin is the internal
  `NeuronKit.latticeAnchorSimilarity(queryUDC:queryQID:candidateUDC:candidateQID:)`
  (`Sources/NeuronKit/Reduction/ReductionSignals.swift:353`). The Rust module
  also exposes `QIDClosureAdjacency` (`rust/src/reduction_signals.rs:301`).
- `src/reduction_composition.rs`: `WeightedSignal`, `ReductionComposition`, `reduce`,
  `reduce_late`, `mmr_diversity_rerank`, `assembly_expand`,
  `DEFAULT_SURVIVOR_MULTIPLE`
- `src/composition_grid.rs`: `composition_grid::all()`, `composition_grid::named()`,
  `composition_grid::named_with_tuning()`, `composition_grid::names()`,
  `composition_grid::is_known()`, `DEFAULT_NAME`
- `src/graph_centrality.rs`: `GraphCentralityCache`, `CentralityGraph`,
  `build_centrality_graph`, `compute_centrality_scores`
- `src/preference_producer.rs`: `PreferenceCache`, `PreferenceRecord`,
  `preference_outcomes`, `compute_preference_scores`
- `src/preference_fitter_records.rs` (`pub mod preference_fitter_records`):
  `preference_fitter_records`
- `src/preference_cap_records.rs` (`pub mod preference_cap_records`):
  `preference_cap_records`
- `src/autonomic_governor.rs`: `AutonomicGovernor` (struct), `GovernorReport`,
  `TopologyInputsToken`, `GRAPH_CENTRALITY_SCAN_NODE_CAP`, `POOL_REDUCE_FILE_CAP`,
  `PREFERENCE_TRACES_WINDOW_LIMIT`, and the private `EstateCorpusGrowthProbe`
- `src/governor_topology_sink.rs`: `GovernorTopologySink` trait (the Rust seam
  the Swift governor expresses as its `topologyHandler` closure)
- `src/diffusion/node_motion.rs`: `NodeMotion`, `fold`, `DEFAULT_NODE_LAMBDA`
- `src/diffusion/node_anomaly.rs`: `NodeAnomaly`, `classify`, `DEFAULT_CHURN_THRESHOLD`
- the reasoning lenses: `src/keystones.rs`, `src/constellation.rs`,
  `src/spreading_activation.rs`, `src/theme_weather.rs`,
  `src/latent_themes.rs`, `src/bias.rs`, `src/anticipation.rs`,
  `src/anomaly_scan.rs`, `src/drift.rs`, `src/partial_recall.rs`,
  `src/mind_overlap.rs`, `src/moment_signature.rs`, `src/rhythm.rs`,
  `src/precedence.rs`, `src/complexity.rs`, `src/calibration_lens.rs`,
  `src/structure_graph.rs` (shared adjacency builder, `pub fn build`)
- depends on `serde`, `serde_json`, `eidetic-lib`, `lattice-lib` (UAX #29
  tokeniser + HMM tagger for the feature extractor), `intellectus-lib`
  (telemetry), `engram-lib` (the `Engram` type and Hamming distance for
  `mmr_rank`), `genius-locus-kit` (including the matrix-tier `MatrixNMF` that
  `latent_themes` factorises through, `rust/src/latent_themes.rs:15`) and
  `locus-kit` (estate coordinator, recall verb, branch surface, substrate types),
  `substrate-ml` (the gated lens math),
  `substrate-types`, and `uuid`; `persistence-kit` and `queuekit` are Rust
  dev-dependencies for tests only. The Rust port therefore ships the dreaming
  and maintenance daemons, the estate seam adapters, the standalone
  `mmr_rank`, the migration benchmark (`benchmark_live`), tournament
  orchestration (`tournament_live`), and the `autonomic_governor`. Only the
  COW branch operations are in both ports: `BranchOps.swift` (`deriveBranch` /
  `promoteBranch` / `mergeDrawers`) and `src/branch_ops.rs` (`derive_branch` /
  `promote_branch` / `merge_drawers`).

## § 2: Public types

Behavioral contracts: SPEC § 4–§ 5, § 7.

### `NeuronKit` (module namespace)

The roll-up namespace. Carries the module version and the compile-time
linguistic-pipeline mode; reasoning and autonomic entry points hang off
it via extensions (§ 3).

**Swift:**

```swift
public enum NeuronKit {
    public static let version: String           // "0.1.0"
    public static var linguisticPipelineMode: LinguisticPipelineMode
}
```

**Rust:** (free items in `neuron_kit`, no namespace type)

```rust
pub const VERSION: &str;                              // "0.1.0"
pub const fn linguistic_pipeline_mode() -> LinguisticPipelineMode;
```

### `LinguisticPipelineMode`

The compile-time pipeline mode recorded in the estate manifest.

**Swift:**

```swift
public enum LinguisticPipelineMode: String, Sendable, Codable {
    case deterministicReference = "deterministic-reference"
    case appleNLAccel           = "apple-nl-accel"   // Apple NL acceleration; federation-disabled
}
```

**Rust:**

```rust
#[serde(rename_all = "kebab-case")]
pub enum LinguisticPipelineMode { DeterministicReference, AppleNlAccel }
// linguistic_pipeline_mode() always returns DeterministicReference in Rust.
```

### `LatticeAnchorInference`

The output of lattice-anchor inference: the FDC code, optional Wikidata
Q-ID, packed confidence, and the provenance enrichment-status bit
transition (cookbook § 2.5). Pure data; identical shape across ports.

**Swift:**

```swift
public struct LatticeAnchorInference: Equatable, Sendable, Codable {
    public let code: String                        // "" => the FDC encoder matched nothing
    public let wikidataQID: String?                // nil => qidPending
    public let confidence: UInt8                   // packed 6-bit field value
    public let enrichmentStatusBits: UInt8         // OR into provenance bits 36-41
    public let pipelineMode: LinguisticPipelineMode
    public init(code: String, wikidataQID: String?, confidence: UInt8,
                enrichmentStatusBits: UInt8, pipelineMode: LinguisticPipelineMode)
}

public enum AnchorConfidence: UInt8 { case null = 0, low = 16, medium = 32, high = 48, verified = 56 }
public enum EnrichmentStatus: UInt8 { case none = 0, qidPending = 1, qidCompleted = 2, closureCached = 3, qidProposed = 4 }
```

**Rust:**

```rust
pub struct LatticeAnchorInference {
    pub code: String,
    pub wikidata_qid: Option<String>,
    pub confidence: u8,
    pub enrichment_status_bits: u8,
    pub pipeline_mode: LinguisticPipelineMode,
}
#[repr(u8)] pub enum AnchorConfidence { Null = 0, Low = 16, Medium = 32, High = 48, Verified = 56 }
#[repr(u8)] pub enum EnrichmentStatus { None = 0, QidPending = 1, QidCompleted = 2, ClosureCached = 3, QidProposed = 4 }
// EnrichmentStatus::raw(self) -> u8 ; AnchorConfidence::raw(self) -> u8
```

### `RecallFrameTuning`

Hybrid-recall fusion / rerank / page-size knobs (SPEC § 5, B-6).

**Swift:**

```swift
public struct RecallFrameTuning: Sendable, Equatable {
    public let bm25Weight: Float    // 0.3
    public let vectorWeight: Float  // 0.7
    public let rrfK: Int            // 60
    public let mmrLambda: Float     // 0.7
    public let pageSize: Int        // 50
    public let chestDiversity: Bool // false; true = same-container pairs score 1.0 in MMR (ADR-027 D3)
    public init(bm25Weight: Float = 0.3, vectorWeight: Float = 0.7,
                rrfK: Int = 60, mmrLambda: Float = 0.7, pageSize: Int = 50,
                chestDiversity: Bool = false)
    public static let `default`: RecallFrameTuning
}
```

**Rust:**

```rust
pub struct RecallFrameTuning {
    pub bm25_weight: f32, pub vector_weight: f32,
    pub rrf_k: i32, pub mmr_lambda: f32, pub page_size: i32,
    pub chest_diversity: bool,
}
impl RecallFrameTuning { pub const fn default_tuning() -> Self; }   // also impl Default
```

### `Drawer` / `RecallStream` (Swift): `DrawerRow` / `RecallPage` (Rust)

**Swift:**

```swift
public typealias Drawer = LocusKit.Drawer   // cosmetic alias; the stored type stays LocusKit.Drawer

public struct RecallStream: AsyncSequence, Sendable {
    public typealias Element = Page
    public struct Page: Sendable, Equatable {
        public let rows: [Drawer]
        public let pageIndex: Int
        public let isLast: Bool
        public init(rows: [Drawer], pageIndex: Int, isLast: Bool,
                    spanHits: [RowID: SpanRerankHit] = [:])   // GLK types; equality includes the map
        // The scored lane's RecallHit.spanHit for this row, by drawer id. nil for frame-lane-only
        // rows, no scored lane, hits the evidence gate dropped, spans only a later duplicate hit carried, and hits
        // with no span. SPEC C-8.
        public func spanHit(for row: Drawer) -> SpanRerankHit?
    }
    public func makeAsyncIterator() -> AsyncIterator
    public struct AsyncIterator: AsyncIteratorProtocol {
        public mutating func next() async -> Page?
    }
    // Even an empty result emits one page (rows empty, isLast == true). SPEC C-8.
}
```

**Rust:**

```rust
pub struct DrawerRow { pub id: String, pub content: String }
pub struct RecallPage { pub rows: Vec<DrawerRow>, pub page_index: i32, pub is_last: bool }
```

`RecallPage` carries no span hit: Rust `hybrid_recall` has no scored lane and no `RecallHit` (see the parity
row "Recall row span hit").

### `ContextDocument`

The ephemeral synthesis output handed to a foundation model; never
persisted (SPEC C-9).

**Swift:**

```swift
public struct ContextDocument: Sendable, Equatable, Codable {
    public let summary: String
    public let patterns: [String]          // count desc, ties by first appearance
    public let successRate: Float          // fraction currently-believed, [0,1]
    public let averageReward: Float        // 0.0 (no Drawer reward field)
    public let recommendations: [String]
    public let keyInsights: [String]
    public init(summary: String, patterns: [String], successRate: Float,
                averageReward: Float, recommendations: [String], keyInsights: [String])
}
```

**Rust:** (synthesis takes per-row metadata explicitly, since Rust has
no `Drawer`)

```rust
pub struct ContextDocument { /* same fields: summary, patterns, success_rate,
                                average_reward, recommendations, key_insights */ }
pub struct DrawerRowMeta {
    pub parent_node_id: String,
    pub wing: String,
    pub room: String,
    pub is_currently_believed: bool,
    pub provenance: i64,
}
```

### `ScenarioProfile`

Preference signal carried alongside a tournament outcome (SPEC § 2 names its
caller-supplied `profileID` requirement).

`tournamentReport` / `tournament_report` is a **runtime-only** field: it is
excluded from JSON serialisation because `TournamentReport` carries
`any BranchHandle` which is not `Codable` / serde-serialisable. The JSON wire
shape never contains the key; the field is always `nil` / `None` after
deserialisation. Callers can attach a report at construction (Swift
`tournamentReport:` argument, default `nil`; Rust `ScenarioProfile::with_report`).

**Swift:**

```swift
public struct ScenarioProfile: Sendable, Equatable, Codable {
    public let profileID: UUID
    public let name: String
    public let framingParameters: [String: String]   // [String: Any] narrowed for Codable
    public let scoringBreakdown: [String: Double]
    public let preferenceWeights: [String: Double]
    public let createdAt: Date                        // caller-supplied; NeuronKit does not persist it
    public let trainingEligible: Bool                 // value-type Bool; not a SQLite entity (B-1)
    // Runtime-only — NOT in JSON. Custom CodingKeys + init(from:) exclude it.
    public let tournamentReport: TournamentReport?
    public init(profileID: UUID, name: String, framingParameters: [String: String],
                scoringBreakdown: [String: Double], preferenceWeights: [String: Double],
                createdAt: Date, trainingEligible: Bool = false,
                tournamentReport: TournamentReport? = nil)
}
// Custom Equatable: excludes tournamentReport so decode(encode(p)) == p
```

**Rust:**

```rust
pub struct ScenarioProfile {
    pub profile_id: String, pub name: String,
    pub framing_parameters: BTreeMap<String, String>,
    pub scoring_breakdown: BTreeMap<String, f64>,
    pub preference_weights: BTreeMap<String, f64>,
    pub created_at: String,                          // ISO8601
    pub training_eligible: bool,
    #[serde(skip)]
    pub tournament_report: Option<TournamentReport>, // runtime-only, excluded from JSON
}
// ScenarioProfile::new(...)       — tournament_report: None
// ScenarioProfile::with_report(..., tournament_report: TournamentReport)
```

### `PairwiseOutcome` / `BradleyTerryScore`

Input record and fitted-strength output of the Bradley-Terry fitter
(SPEC B-5, § 6, C-Det). `strength` is on the log BT scale, gauge-fixed so all
returned strengths sum to zero; the CI is symmetric (`strength ± 1.96·SE`).

**Swift:**

```swift
public struct PairwiseOutcome: Sendable, Equatable, Codable {
    public let winner: String
    public let loser: String
    public let count: Int   // default 1; non-positive contributes nothing; winner != loser
    public init(winner: String, loser: String, count: Int = 1)
}

public struct BradleyTerryScore: Sendable, Equatable, Codable {
    public let competitorID: String
    public let strength: Double          // log scale, sums to zero
    public let confidenceLow: Double     // strength - 1.96*SE
    public let confidenceHigh: Double    // strength + 1.96*SE
    public init(competitorID: String, strength: Double, confidenceLow: Double, confidenceHigh: Double)
}
```

**Rust:**

```rust
pub struct PairwiseOutcome { pub winner: String, pub loser: String, pub count: i64 }
impl PairwiseOutcome { pub fn new(winner: &str, loser: &str, count: i64) -> Self;
                       pub fn single(winner: &str, loser: &str) -> Self; }  // count == 1
pub struct BradleyTerryScore {
    pub competitor_id: String, pub strength: f64, pub confidence_low: f64, pub confidence_high: f64,
}
```

### Branch / benchmark / tournament types

**Swift:**

```swift
public struct BenchmarkReport: Sendable, Equatable {
    public let branchID: BranchID
    public let queryCount: Int
    public let recallOverlap: Float        // |found ∩ expected| / |found ∪ expected|
    public let recallPrecision: Float      // |found ∩ expected| / |found|
    public let meanReciprocalRank: Float
    public let notFoundInBranch: [String]  // C-13 zero-tolerance signal; sorted
    public let newInBranch: [String]       // sorted
    public let evaluatedAt: Date
    public init(...)                        // public initializer for fixtures
}

public enum DisqualificationReason: Sendable, Equatable { case silentLoss(notFoundCount: Int) }

public struct BranchScore: Sendable, Equatable {        // not Codable (BranchHandle not Codable)
    public let branch: any BranchHandle
    public let report: BenchmarkReport
    public let combinedScore: Float                     // recallOverlap * meanReciprocalRank
    public init(branch: any BranchHandle, report: BenchmarkReport, combinedScore: Float)
}

public struct DisqualifiedBranch: Sendable, Equatable {
    public let branch: any BranchHandle
    public let reason: DisqualificationReason
    public let report: BenchmarkReport
    public init(...)
}

public struct TournamentReport: Sendable, Equatable {
    public let winner: BranchScore?                     // advisory only (I-16); nil if no survivor
    public let ranking: [BranchScore]                   // score desc, ties by branchID string
    public let disqualified: [DisqualifiedBranch]
    public let evaluatedAt: Date
    public let interval: DateInterval
    public init(...)
}
```

**Rust** (`benchmark_live.rs`, `tournament_live.rs`): the branch is named by
its id string rather than a handle, and timestamps are epoch integers.

```rust
pub struct BenchmarkReport {
    pub branch_id: String, pub query_count: usize,
    pub recall_overlap: f32, pub recall_precision: f32, pub mean_reciprocal_rank: f32,
    pub not_found_in_branch: Vec<String>, pub new_in_branch: Vec<String>,
    pub evaluated_at: i64,
}
pub enum DisqualificationReason { SilentLoss { not_found_count: usize } }
pub struct BranchScore { pub branch_id: String, pub report: BenchmarkReport, pub combined_score: f32 }
pub struct DisqualifiedBranch { pub branch_id: String, pub reason: DisqualificationReason,
                                pub report: BenchmarkReport }
pub struct TournamentReport {
    pub winner: Option<BranchScore>, pub ranking: Vec<BranchScore>,
    pub disqualified: Vec<DisqualifiedBranch>, pub evaluated_at: i64,
}   // no `interval` field: the Rust report carries the evaluation instant only
```

### Reasoning-lens result types (SPEC § 7)

Pure data carried out of the lenses; identical shape across ports (member
names match; the only sanctioned cross-port divergence anywhere in
NeuronKit is the fitter error name in § 4, SPEC C-6). All Swift result
types are `Sendable, Equatable, Codable`; all Rust result types derive
`Debug, Clone, PartialEq` and serde where serialised.

**Swift:**

```swift
// § 7.1 Structure
public struct Keystone: Sendable, Equatable, Codable {
    public let id: String
    public let centrality: Double
    public init(id: String, centrality: Double)
}

public struct Constellation: Sendable, Equatable, Codable {
    public let communities: [[String]]        // each community = ascending-sorted drawer ids
    public init(communities: [[String]])
}

public struct Activation: Sendable, Equatable, Codable {
    public let node: Int
    public let activation: Double              // normalised visit frequency, seed excluded
    public init(node: Int, activation: Double)
}

// § 7.2 Topics
public struct CategoryMomentum: Sendable, Equatable, Codable {
    public let category: String
    public let momentum: Double                // attention share − historical share
    public init(category: String, momentum: Double)
}

public struct ThemeLoading: Sendable, Equatable, Codable {
    public let label: String
    public let loadings: [Double]              // soft membership over k themes
    public let dominantTheme: Int              // argmax index into loadings
    public init(label: String, loadings: [Double], dominantTheme: Int)
}

public struct LatentThemes: Sendable, Equatable, Codable {
    public let k: Int                          // effective theme count (clamped to label count)
    public let loadings: [ThemeLoading]
    public let reconstructionError: Double     // Frobenius residual of the NMF factorisation
    public init(k: Int, loadings: [ThemeLoading], reconstructionError: Double)
}

// § 7.3 Preference
public struct CategoryBias: Sendable, Equatable, Codable {
    public let label: String
    public let estateShare: Double
    public let referenceShare: Double
    public let bias: Double                    // estateShare − referenceShare
    public init(label: String, estateShare: Double, referenceShare: Double, bias: Double)
}

public struct PreferenceStrength: Sendable, Equatable, Codable {
    public let label: String
    public let strength: Double                // BT log strength, baseline re-centred to 0
    public let confidenceLow: Double
    public let confidenceHigh: Double
    public let endorsements: Int
    public let dismissals: Int
    public init(label: String, strength: Double, confidenceLow: Double,
                confidenceHigh: Double, endorsements: Int, dismissals: Int)
}

// § 7.4 Prediction
public struct ActionObservation: Sendable, Equatable, Codable {
    public let action: UInt8
    public let outcome: UInt8
    public let success: Bool
    public init(action: UInt8, outcome: UInt8, success: Bool)
}

public struct ActionPrediction: Sendable, Equatable, Codable {
    public let action: UInt8
    public let successRate: Float              // Wilson lower bound, ranked desc
    public let count: UInt32                   // observations supporting this action
    public init(action: UInt8, successRate: Float, count: UInt32)
}

// § 7.5 Anomaly / drift lenses
public struct Anomaly: Sendable, Equatable, Codable {
    public let index: Int                      // series position flagged
    public let zScore: Float                   // signed z-score of the entry
    public init(index: Int, zScore: Float)
}

public struct DriftScore: Sendable, Equatable, Codable {
    public let jensenShannon: Float            // symmetric, bounded — primary drift signal
    public let klDivergence: Float             // D(p‖q), asymmetric
    public init(jensenShannon: Float, klDivergence: Float)
}

// § 7.7 Partial-recall lens (SPEC § 7.7)
public enum FingerprintBlock: Int, Sendable, Equatable, Codable, CaseIterable {
    case structure = 0, concept = 1, temporal = 2, channel = 3
}

public struct PartialMatch: Sendable, Equatable, Codable {
    public let rowID: UUID
    public let score: Double                   // combined match/differ score
    public init(rowID: UUID, score: Double)
}

// § 7.5 Substrate-signal lens results (Sendable, Equatable)
public struct WindowRank { public let candidate: Fingerprint256; public let hammingDistance: Int }
public struct MomentSignatureResult { public let signature: Fingerprint256; public let ranking: [WindowRank] }
public struct DominantPeriod { public let periodSeconds: Double; public let relativeMagnitude: Double }
public struct AntecedentRank { public let source: TemporalFieldCoord; public let lagBucket: Int; public let count: Int64 }
public struct ComplexityResult { public let entropyA: Float32; public let entropyB: Float32?
                                 public let mutualInformation: Float32? }
public struct CalibratedValue { public let claimed: Float; public let calibrated: Float
                                public let isCalibrated: Bool }
```

**Rust:**

```rust
// § 7.1 Structure
pub struct Keystone { pub id: String, pub centrality: f64 }
pub struct Constellation { pub communities: Vec<Vec<String>> }
pub struct Activation { pub node: usize, pub activation: f64 }

// § 7.2 Topics
pub struct CategoryMomentum { pub category: String, pub momentum: f64 }
pub struct ThemeLoading { pub label: String, pub loadings: Vec<f64>, pub dominant_theme: usize }
pub struct LatentThemes { pub k: usize, pub loadings: Vec<ThemeLoading>, pub reconstruction_error: f64 }

// § 7.3 Preference
pub struct CategoryBias { pub label: String, pub estate_share: f64, pub reference_share: f64, pub bias: f64 }
pub struct PreferenceStrength {
    pub label: String, pub strength: f64,
    pub confidence_low: f64, pub confidence_high: f64,
    pub endorsements: i64, pub dismissals: i64,
}

// § 7.4 Prediction
pub struct ActionObservation { pub action: u8, pub outcome: u8, pub success: bool }
pub struct ActionPrediction { pub action: u8, pub success_rate: f32, pub count: u32 }

// § 7.5 Anomaly / drift lenses
pub struct Anomaly { pub index: usize, pub z_score: f32 }
pub struct DriftScore { pub jensen_shannon: f32, pub kl_divergence: f32 }
// § 7.7 Partial-recall lens (SPEC § 7.7)
pub enum FingerprintBlock { Structure = 0, Concept = 1, Temporal = 2, Channel = 3 }
impl FingerprintBlock { pub fn as_block_index(self) -> u8; }   // raw u8 block index
// partial_recall returns Vec<(RowId, f64)> inline — no PartialMatch wrapper type
pub const BLOCK_STRUCTURE: u8; pub const BLOCK_CONCEPT: u8;
pub const BLOCK_TEMPORAL: u8;  pub const BLOCK_CHANNEL: u8;

// § 7.5 Substrate-signal lens results
pub struct WindowRank { pub candidate: Engram, pub hamming_distance: u32 }
pub struct MomentSignatureResult { pub signature: Engram, pub ranking: Vec<WindowRank> }
pub struct DominantPeriod { pub period_seconds: f64, pub relative_magnitude: f64 }
pub struct AntecedentRank { pub source: TemporalFieldCoord, pub lag_bucket: i32, pub count: i64 }
pub struct ComplexityResult { pub entropy_a: f32, pub entropy_b: Option<f32>,
                              pub mutual_information: Option<f32> }
pub struct CalibratedValue { pub claimed: f32, pub calibrated: f32, pub is_calibrated: bool }
```

### Dreaming daemon surface

```swift
public actor DreamingDaemon { /* see § 3 for methods */ }

public struct DreamingPolicy: Sendable, Equatable, Codable {
    public var minSuccessRate: Float              // 0.6
    public var minConfidence: Float               // 0.7
    public var minAttempts: Int                   // 3
    public var tickIntervalMs: Int                // 300_000
    public var eventObservationThreshold: Int     // 1: queue depth that fires pumpOnEvent
    public var betaPruneWindowSeconds: Double     // 1_209_600 (14 d): REM-BETA drops an unconfident pair not co-recalled for this long
    public init(minSuccessRate: Float = 0.6, minConfidence: Float = 0.7,
                minAttempts: Int = 3, tickIntervalMs: Int = 300_000,
                eventObservationThreshold: Int = 1,
                betaPruneWindowSeconds: Double = DreamingPolicy.defaultBetaPruneWindowSeconds)
    public static let `default`: DreamingPolicy
    public static let defaultBetaPruneWindowSeconds: Double   // 1_209_600
    // REM-ALPHA reward window start (SPEC § 12.5): nowEpochMs - tickIntervalMs,
    // saturating, no zero clamp; the Date forms convert through EpochMillis.from.
    public func remAlphaRewardWindowSinceMs(nowEpochMs: Int64) -> Int64
    public func remAlphaRewardWindowSinceMs(now: Date) -> Int64
    public func remAlphaRewardWindowSince(now: Date) -> Date
}
// A policy saved without betaPruneWindowSeconds decodes with the default.

public protocol DreamingPolicyStore: Sendable {
    func loadPolicy() async throws -> DreamingPolicy?
    func savePolicy(_ policy: DreamingPolicy) async throws
    func loadBandit() async throws -> SolverBandit?                  // default: nil
    func saveBandit(_ bandit: SolverBandit) async throws            // default: no-op
    func loadDaemonState() async throws -> DreamingDaemonState?     // default: nil   (F6)
    func saveDaemonState(_ state: DreamingDaemonState) async throws // default: no-op (F6)
}
public actor InMemoryDreamingPolicyStore: DreamingPolicyStore { public init(_ initial: DreamingPolicy? = nil) }
// Manifest-backed store (F6 / the daemon-state persistence contract): persists policy, bandit, and daemon cycle
// state to the estate manifest through kit.meta(in:key:) and
// kit.setMeta(in:key:value:).
public struct EstateManifestDreamingPolicyStore: DreamingPolicyStore {
    public init(handle: EstateHandle, kit: GeniusLocusKit)
}
// Daemon cycle state carried across restarts (F6). Codable; the fields after
// cycleCount decode with defaults when absent.
public struct DreamingDaemonState: Sendable, Equatable, Codable {
    public var lastTickAt: Date?
    public var proposedKeys: [String]
    public var lastReindexVocab: Int
    public var consolidated: [String: Float]
    public var cycleCount: Int
    public var coRecallCounts: [String: Int]      // ALPHA co-recall pair counts
    public var lastCoRecalledAt: [String: Date]   // pair key -> last co-recall time
    public var lastThetaRunAt: Date?
    public var lastBetaRunAt: Date?
    public var lastOmegaRunAt: Date?
    public init(lastTickAt: Date?, proposedKeys: [String], lastReindexVocab: Int,
                consolidated: [String: Float], cycleCount: Int,
                coRecallCounts: [String: Int] = [:], lastThetaRunAt: Date? = nil,
                lastBetaRunAt: Date? = nil, lastOmegaRunAt: Date? = nil,
                lastCoRecalledAt: [String: Date] = [:])
}
// A state saved without lastCoRecalledAt decodes with [:]; each pair with no time
// is stamped with the now of the first ALPHA, THETA or BETA cycle after load.

// All three modes are live: .timer fires through pump(now:sessionID:), .event through
// pumpOnEvent(observationCount:now:sessionID:) at DreamingPolicy.eventObservationThreshold,
// .hybrid through both. The SolverBandit re-selects the mode each cycle.
public enum DreamingTriggerMode: String, Sendable, Codable, CaseIterable, Equatable {
    case timer, event, hybrid
    public static let `default`: DreamingTriggerMode   // .timer
}

// Thompson-Sampling Beta bandit over the trigger modes (SPEC § 3.4).
public struct SolverBandit: Sendable, Codable, Equatable {
    public struct Arm: Sendable, Codable, Equatable {
        public let mode: DreamingTriggerMode
        public var alpha: Double
        public var beta: Double
        public init(mode: DreamingTriggerMode, alpha: Double = 1, beta: Double = 1)
    }
    public private(set) var arms: [Arm]
    public init()
    public func select(seed: UInt64) -> DreamingTriggerMode
    public mutating func observe(arm mode: DreamingTriggerMode, reward: Double)
}

// REM cycle schedule: ALPHA 300 s (pump), THETA 24 h, BETA 7 d, OMEGA 14 d.
public enum RemCycleKind: Sendable, Equatable, CaseIterable { case alpha, theta, beta, omega }
public struct RemCycleEntry: Sendable {
    public let name: String
    public let cadenceSecs: Double
    public let kind: RemCycleKind
}
public let remCycleTable: [RemCycleEntry]

// HNSW maintenance seam, injected into DreamingDaemon (BETA compact + reclaim).
// nil disables the duty.
public protocol HNSWGraphMaintenance: Sendable {
    func compactFloatIndexTombstones(now: Date) async throws
    func reclaimSupersededGenerations(now: Date) async throws
}

public enum RewardSourceKind: String, Sendable, Codable, CaseIterable, Equatable {
    case recallTrace          // implicit: RecallTraceItem.used (default, C-15)
    case explicitDiaryReward  // explicit: DiaryEntry.reward (live since schema v1)
}
public protocol RewardSource: Sendable {
    var kind: RewardSourceKind { get }
    func reward(for item: RecallTraceItem) -> Float   // [0,1]
}
public struct RecallTraceRewardSource: RewardSource { public init() }   // used -> 1.0, else 0.0
// Explicit diary reward (NEURONKIT_SPEC § 3.1 step 1a).
// Precedence: explicit → fallback (RecallTraceRewardSource when target absent).
public struct ExplicitDiaryRewardSource: RewardSource {
    public let rewardsByTarget: [String: Float]   // keyed by DrawerTarget ID
    public let fallback: any RewardSource         // default: RecallTraceRewardSource
    public init(rewardsByTarget: [String: Float], fallback: any RewardSource = RecallTraceRewardSource())
    public var kind: RewardSourceKind { .explicitDiaryReward }
    public func reward(for item: RecallTraceItem) -> Float  // explicit ?? fallback.reward(for:)
}

// CURRENT IMPLEMENTATION. Daemon seams (the B-1 boundary; EstateDreamingReader /
// EstateDreamingSink bind them to GLK verbs):
public protocol DreamingSubstrateReader: Sendable {
    func recentRecallTraces(since: Date, now: Date) async throws -> [RecallTraceItem]
    func drainDreamingWindow() async throws -> [[String]]   // co-recall windows drained from the dreaming queue
    func existingTunnels() async throws -> [Tunnel]         // GLK allTunnels; ALPHA suppresses the declared rows, THETA the active declared rows
    func dreamedActiveTunnels() async throws -> [Tunnel]    // default: []; ALPHA and THETA suppression, OMEGA retire input
}
public struct DreamTunnelPair: Sendable, Equatable {
    public let sourceDrawerID: String  // canonical smaller endpoint
    public let targetDrawerID: String
    public init(sourceDrawerID: String, targetDrawerID: String)
}
public protocol DreamingProposalSink: Sendable {
    func propose(_ frame: ProposeFrame, now: Date) async throws  // caller's cycle time
    func writeDreamedTunnels(_ pairs: [DreamTunnelPair], changedBy: String, now: Date) async throws  // R-284; default: no-op
    func recordCycleDiary(_ entry: DiaryEntry, now: Date) async throws  // caller's cycle instant
    @discardableResult
    func pruneRecallTraces(olderThan cutoff: Date) async throws -> Int   // recall_trace retention prune (after the reward sweep; OMEGA step 4)
    func retireTunnel(id: String, changedBy: String, now: Date) async throws  // OMEGA retire; default: no-op
    func dreamCycleWillStart(sessionID: String, now: Date) async   // default: no-op
    func dreamCycleDidEnd(sessionID: String, now: Date) async      // default: no-op
}
// R-284: the seam routes REM-ALPHA pairs to GLK `writeDreamedTunnels` /
// `write_dreamed_tunnels`. The adapter supplies passed gates, fresh UUIDs, a
// batch-size limit, changedBy "dreaming-daemon" and the cycle time (Rust converts
// seconds to epoch milliseconds at the I/O edge). GLK accepts
// `DreamedTunnelCandidate`s with `DreamGateVerdict`s and returns a
// `DreamedTunnelReport` of `DreamedTunnelOutcome`s. A passing candidate can create
// a dreamed tunnel via LocusKit `addTunnelAudited` / `add_tunnel_audited`, or
// revive a retired dreamed tunnel under the same id, with no new row, via
// LocusKit `unretireTunnelAudited` / `unretire_tunnel_audited`
// (clearing bit 13). Declared tunnels block writes and are never touched; active
// dreamed tunnels are already linked. Creates and revivals count against the
// caller's limit, and each write and audit event share one transaction.
// Outcomes are not returned through the seam. Swift rethrows GLK errors and
// aborts before the diary; Rust records `write_dreamed_tunnels: <error>` in
// `write_errors` and continues. ALPHA files no proposal and emits no Think event.
// See GENIUSLOCUSKIT_SPEC § 9 Dreamed tunnels and GENIUSLOCUSKIT_INTERFACE
// Dream sink (GLK 16.1.0).
public enum DreamingDecision {   // excerpt: Observation only; Decision, EmittedCandidate and Outcome are in the concordance
    public struct Observation: Sendable, Equatable {
        public let endpointA: String
        public let endpointB: String
        public let attempts: Int
        public let evidenceTargets: [String]
        public init(endpointA: String, endpointB: String, attempts: Int, evidenceTargets: [String])
    }
}
// Sources/NeuronKit/Dreaming/DreamingDecision.swift:39; public initializer at :44.
// Rust's flat Observation (rust/src/dreaming_decision.rs:38) derives
// Clone, Debug, PartialEq and has endpoint_a: String, endpoint_b: String,
// attempts: i64 (Swift: Int), evidence_targets: Vec<String>; no constructor.
// It is re-exported at the crate root (rust/src/lib.rs:105-108).
public struct DreamingCycleReport: Sendable, Equatable {
    public let tickedAt: Date
    public let candidatesConsidered: Int
    public let proposalsEmitted: [ProposeFrame]  // proposals filed; empty for ALPHA
    public let dreamedTunnelPairs: [DreamTunnelPair]  // pairs sent by ALPHA; empty for other cycles
    public let suppressedDuplicates: Int
    public let belowThreshold: Int
    public let candidateScores: [String: Float]     // post-EWC++ effective confidence
    public let rewardByTarget: [RowID: Float]       // C-15: used -> 1.0
    public let diaryEntry: DiaryEntry
}
```

**Rust** (`dreaming_cycle.rs`, `solver_bandit.rs`, `rem_cycle_table.rs`,
`hnsw_graph_maintenance.rs`, `estate_manifest_policy_store.rs`): sync traits and structs; timestamps are epoch
seconds (`f64`) or ISO strings; substrate types are replaced by local seam
value types (see the seam-helper sub-table in § 7), except LocusKit `Tunnel` in
`existing_tunnel_rows`.

```rust
pub struct DreamingPolicy {
    pub min_success_rate: f32, pub min_confidence: f32, pub min_attempts: i64,
    pub tick_interval_ms: i64, pub event_observation_threshold: i64,
    pub beta_prune_window_secs: f64,   // serde default 1_209_600.0
}
pub const DEFAULT_BETA_PRUNE_WINDOW_SECS: f64;   // 1_209_600.0
// REM-ALPHA reward window start (SPEC § 12.5): now_epoch_ms - tick_interval_ms,
// saturating, no zero clamp; the seconds forms convert through epoch_millis_from_secs.
pub fn rem_alpha_reward_window_since_epoch_ms(policy: &DreamingPolicy, now_epoch_ms: i64) -> i64;
pub fn rem_alpha_reward_window_since_ms(policy: &DreamingPolicy, now_epoch_secs: f64) -> i64;
pub fn rem_alpha_reward_window_since(policy: &DreamingPolicy, now_epoch_secs: f64) -> f64;
pub struct DreamingDaemonState {
    pub last_timer_fire_epoch_secs: Option<f64>, pub proposed_keys: Vec<String>,
    pub last_reindex_vocab: i64, pub consolidated: BTreeMap<String, f32>,
    pub cycle_count: i64, pub co_recall_counts: BTreeMap<String, u64>,
    pub last_theta_run_epoch_secs: Option<f64>, pub last_beta_run_epoch_secs: Option<f64>,
    pub last_omega_run_epoch_secs: Option<f64>,
    pub last_co_recalled_epoch_secs: BTreeMap<String, f64>,   // serde default empty
}
pub trait DreamingSubstrateReader {
    fn recent_recall_traces(&self) -> Vec<RecallTraceItem>;
    fn drain_dreaming_window(&self) -> Vec<Vec<String>>;
    fn existing_tunnels(&self) -> Vec<TunnelLink>;
    // Default: empty. EstateDreamingReader returns the non-tombstoned rows of its
    // `all_tunnels` snapshot; ALPHA suppresses the declared rows, THETA the active declared
    // rows (twin of Swift existingTunnels()).
    fn existing_tunnel_rows(&self) -> Vec<locus_kit::tunnel::Tunnel> { Vec::new() }
    fn dreamed_active_tunnels(&self) -> Vec<DreamingTunnelItem> { Vec::new() }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DreamTunnelPair {
    pub source_drawer_id: String, // canonical smaller endpoint
    pub target_drawer_id: String,
}
pub trait DreamingProposalSink {
    fn propose(&mut self, frame: ProposeFrameOut);
    fn write_dreamed_tunnels(&mut self, _pairs: &[DreamTunnelPair], _changed_by: &str, _now_epoch_secs: f64) {}
    fn record_cycle_diary(&mut self, entry: DreamingDiaryEntry);
    fn prune_recall_traces(&mut self, cutoff_iso: &str);
    fn retire_tunnel(&mut self, tunnel_id: &str, changed_by: &str, now_epoch_secs: i64) {}
    fn dream_cycle_will_start(&mut self, session_id: &str, now_epoch_secs: f64) {}
    fn dream_cycle_did_end(&mut self, session_id: &str, now_epoch_secs: f64) {}
}
pub const RECALL_TRACE_RETENTION_DAYS: f64;   // 30.0
pub struct DreamingCycleReport {
    pub candidates_considered: usize,
    pub proposals_emitted: Vec<ProposeFrameOut>, // proposals filed; empty for ALPHA
    pub dreamed_tunnel_pairs: Vec<DreamTunnelPair>, // pairs sent by ALPHA; empty for other cycles
    pub suppressed_duplicates: usize,
    pub below_threshold: usize,
    pub candidate_scores: BTreeMap<String, f32>,
    pub reward_by_target: BTreeMap<String, f32>,
    pub diary_entry: DreamingDiaryEntry,
}
pub enum DreamingTriggerMode { Timer, Event, Hybrid }
pub struct Arm { pub mode: DreamingTriggerMode, pub alpha: f64, pub beta: f64 }
pub struct SolverBandit { pub arms: Vec<Arm> }
pub enum RemCycleKind { Alpha, Theta, Beta, Omega }
pub struct RemCycleEntry { pub name: &'static str, pub cadence_secs: f64, pub kind: RemCycleKind }
pub fn rem_cycle_table() -> [RemCycleEntry; 4];
pub trait HNSWGraphMaintenance {
    fn compact_float_index_tombstones(&mut self, now_epoch_secs: f64) -> bool;
    fn reclaim_superseded_generations(&mut self, now_epoch_secs: f64) -> bool;
}
pub struct InMemoryHNSWGraphMaintenance { /* test fake */ }
// neuron_kit::estate_manifest_policy_store: manifest-backed policy stores over
// GLK `meta` / `set_meta` for the estate `handle` addresses. A `load_*` read
// returns None on a GLK error, an unreachable coordinator or an undecodable
// value; the dreaming store's `try_load_policy` returns Err for a GLK error or
// an unreachable coordinator and Ok(None) for an absent or undecodable value. A
// save drops every failure, including GLK's refusal on a quiesced or draining estate.
pub trait CoordinatorAccess {
    // None when the coordinator cannot be reached (a poisoned lock).
    fn with_coordinator<R>(&self, f: impl FnOnce(&EstateCoordinator) -> R) -> Option<R>;
}
impl CoordinatorAccess for Arc<Mutex<EstateCoordinator>> {}  // locks for each call
impl CoordinatorAccess for &EstateCoordinator {}             // the caller holds the guard
pub struct EstateManifestDreamingPolicyStore<C: CoordinatorAccess> { /* coord, handle */ }
impl<C: CoordinatorAccess> EstateManifestDreamingPolicyStore<C> {
    pub fn new(coord: C, handle: EstateHandle) -> Self;
}
impl<C: CoordinatorAccess> DreamingPolicyStore for EstateManifestDreamingPolicyStore<C> {}
pub trait DreamingPolicyStore {
    fn try_load_policy(&self) -> Result<Option<DreamingPolicy>, DreamingPolicyLoadError>;   // required; Ok(None): absent or undecodable
    // save_policy, load/save bandit and state unchanged
}
pub enum DreamingPolicyLoadError { CoordinatorPoisoned, Glk(GeniusLocusKitError) }  // Display + Error; no source()
// Every conformer implements try_load_policy, the one dreaming-policy read
// (MaintenancePolicyStore::load_policy is a separate trait and stays).
// The governor logs a failed try_load_policy and keeps the DreamingPolicy defaults.
```

### `DreamingStateSaveGate` (Rust)

`neuron_kit::DreamingStateSaveGate` (also
`neuron_kit::dreaming_state_save_gate::DreamingStateSaveGate`) writes the
dreaming daemon's state to a `DreamingPolicyStore` only when it changed since
the last counted save. It is for hosts that save the dreaming state themselves,
such as AriaMcpKit's dream runner, and for the Rust governor.

```rust
#[derive(Debug)]
pub struct DreamingStateSaveGate { /* last counted save */ }
impl DreamingStateSaveGate {
    pub fn seeded(loaded: Option<DreamingDaemonState>) -> Self;
    pub fn load_seeded(store: &dyn DreamingPolicyStore) -> (Self, Option<DreamingDaemonState>);
    pub fn save_if_changed(&mut self, store: &mut dyn DreamingPolicyStore, state: DreamingDaemonState) -> bool;
}
```

- `seeded` takes the state the caller loaded at start; that state counts as
  written. `seeded(None)` gives a gate that writes on its first call.
- `load_seeded` calls `store.load_daemon_state()` once and returns a gate
  seeded with that state, plus the state, so the caller can `restore_state` its
  daemon. Rust only: Swift's `DreamingDaemon.loadPersistedPolicy` loads the
  state and seeds its writer with `restored` itself.
- `save_if_changed` returns false and does not call the store when `state`
  equals the last counted save. Otherwise it calls `save_daemon_state` and
  returns true.
- A save counts only when `load_daemon_state()` then returns exactly `state`.
  `save_daemon_state` returns nothing and the manifest-backed store drops write
  errors, so an uncounted save is written again on the next call with that
  state. A true return means the store was called, not that the write landed.
- The ports count a save differently. Swift's `DreamingDaemonStateWriter`
  counts a save when `saveDaemonState` does not throw, with no read-back,
  because its store throws on a failed write; the Rust gate reads back because
  the manifest store drops write errors. In both, a failed save leaves the
  last-saved state unchanged, so the same state is written again.
- The Rust governor holds one gate, built with `load_seeded` at construction,
  and calls it after a tick that ran a cycle.
- Swift's counterpart, `DreamingDaemonStateWriter`, is internal: Swift has no
  public surface for this.

### `BenchmarkScoring`

The pure benchmark scoring core: separates the per-query score computation
from the benchmark orchestration (`BenchmarkAlgorithm` in Swift,
`benchmark_live` in Rust). Rust has the flat `BenchmarkScore` struct and free
`score` function (re-exported at the crate root as `benchmark_score`).

**Swift:**

```swift
public enum BenchmarkScoring {
    public struct Score: Sendable, Equatable {
        public let queryCount: Int
        public let recallOverlap: Float
        public let recallPrecision: Float
        public let meanReciprocalRank: Float
        public let notFoundInBranch: [String]
        public let newInBranch: [String]
    }
    public static func score(expected: [String: Set<String>],
                             found: [String: [String]]) -> Score
}
```

**Rust:**

```rust
pub struct BenchmarkScore {
    pub recall_overlap: f32, pub recall_precision: f32,
    pub mean_reciprocal_rank: f32, pub not_found: Vec<String>, pub new_in_branch: Vec<String>,
}
pub fn score(expected_ids: &[String], found_per_query: &[Vec<String>]) -> BenchmarkScore;
```

### `CorpusGrowthProbe` / `EstateCorpusGrowthProbe`

Seam protocol injected into `DreamingDaemon` for auto-reindex triggering.
The daemon calls `vocabAnchor()` each cycle to measure vocabulary growth since
the last retrain, then calls `reindex(now:)` when growth crosses the
configured fraction/floor thresholds; `maintainScopedBasis(now:)` runs the
scoped-basis duty (default implementation returns `true`). Both ports carry
the seam: Rust declares `trait CorpusGrowthProbe` and the test fake
`InMemoryCorpusGrowthProbe` in `dreaming_cycle.rs`, and its production
adapter `EstateCorpusGrowthProbe` is private to `autonomic_governor.rs`.
`EstateCorpusGrowthProbe.reindex(now:)` makes one `enqueueDuty` and one
`drainDuty` of the `retrainBasis` duty, as `EstateThetaBasisRetrainHook` does.
`reindex(now:)` returns `true` on a completed retrain, and `false` on a
DEGRADED one (v1.27.0) or when no retrain job ran here (normally because
another process holds the claim lease; no wait); the daemon advances
`lastReindexVocab` only when it returns `true`. `reindex(now:)` throws when
the retrain-basis enqueue or claim fails (GeniusLocusKit `counterExhausted` for a
refused stamp, `estateNotOpen` for a stale handle, or a failed claim; nothing runs), or when the retrain itself throws (its claimed
job is completed with concerns); the daemon reports `auto_reindex_error` and
keeps the baseline, and Rust's governor reports the same.

```swift
public let autoReindexVocabGrowthFraction: Double   // 0.10 — 10 % vocab growth
public let autoReindexVocabGrowthFloor: Int          // 25 — absolute term floor

public protocol CorpusGrowthProbe: Sendable {
    func maintainScopedBasis(now: Date) async throws -> Bool   // default: true
    func vocabAnchor() async throws -> Int
    /// - Returns: `true` if every provider fully retrained; `false` if at
    ///   least one provider was skipped at its retraining backstop
    ///   (DEGRADED) or no retrain job ran here (normally because another
    ///   process holds the claim lease). Callers advance the vocabulary
    ///   baseline only on `true`.
    /// - Throws: when the retrain-basis enqueue or claim fails (nothing runs), or when
    ///   the retrain itself throws (its claimed job is completed with
    ///   concerns).
    @discardableResult
    func reindex(now: Date) async throws -> Bool
}
public struct EstateCorpusGrowthProbe: CorpusGrowthProbe {
    public init(handle: EstateHandle, kit: GeniusLocusKit)
    public func maintainScopedBasis(now: Date) async throws -> Bool
    public func vocabAnchor() async throws -> Int
    @discardableResult
    public func reindex(now: Date) async throws -> Bool
}
```

**Rust (`dreaming_cycle.rs`):**

```rust
pub const AUTO_REINDEX_VOCAB_GROWTH_FRACTION: f64;   // 0.10
pub const AUTO_REINDEX_VOCAB_GROWTH_FLOOR: i64;      // 25
pub trait CorpusGrowthProbe {
    fn maintain_scoped_basis(&mut self, now_epoch_secs: f64) -> Result<bool, DreamingError> { Ok(true) }
    fn vocab_anchor(&self) -> Result<i64, DreamingError>;
    fn reindex(&mut self, now_epoch_secs: f64) -> Result<bool, DreamingError>;
}
pub enum DreamingError { OperationFailed(String), CoordinatorPoisoned }
pub struct InMemoryCorpusGrowthProbe {
    pub vocab: i64, pub reindex_calls: Vec<f64>,
    pub error_on_reindex: bool, pub degraded_on_reindex: bool,
    pub error_on_vocab_anchor: bool,
    pub error_on_scoped_basis: bool, pub degraded_on_scoped_basis: bool,
}
```

`Ok(true)` is completed; `Ok(false)` is degraded; `Err` is an error. The
InMemory modes distinguish all three. `DreamingError` implements Display and
std::error::Error, preserving provider diagnostics in `OperationFailed`.
Vocabulary-anchor errors and reindex errors (a failed retrain-basis
enqueue or claim among them) each emit `auto_reindex_error` once; scoped-basis errors
emit `scoped_basis_error` once. Rust-only poisoned coordinator locks are errors, not degraded results. No error advances baseline.

### `PerformanceHealthDuty` / `EstatePerformanceHealthDuty` (v1.12.0)

Seam for the maintenance daemon's daily timing-derivation performance-health
duty (NEURONKIT_SPEC § 12.6.2). Injected into `MaintenanceDaemon` as a
nil-defaulted optional parameter. The daemon calls `runHealthDuty(watermarkMs:now:)`
once per 24 h (gated on `lastPerformanceHealthAt`). Failures are caught and
reported by the daemon as the metric `neuronkit.perf_health.duty_error`
(non-fatal); the watermark is not advanced on failure.

Mirrors the `ThetaBasisRetrainHook` seam pattern: the protocol is pure (no GLK
import in the daemon); `EstatePerformanceHealthDuty` imports GeniusLocusKit and
pages `GeniusLocusKit.auditEvents(_:after:limit:)`.

**Swift (both protocol and adapter in NeuronKit):**

```swift
public protocol PerformanceHealthDuty: Sendable {
    /// Run the daily timing-derivation health duty.
    /// - `watermarkMs`: HLC physical-time watermark (epoch ms). 0 = start of log.
    /// - `now`: deterministic timestamp from the caller.
    /// - Returns: new watermark (physical-time ms of the last event consumed).
    func runHealthDuty(watermarkMs: Int64, now: Date) async throws -> Int64
}

public struct EstatePerformanceHealthDuty: PerformanceHealthDuty {
    public static let pageSize = 2_000
    public static let maxPages = 10
    public init(handle: EstateHandle, kit: GeniusLocusKit)
    public func runHealthDuty(watermarkMs: Int64, now: Date) async throws -> Int64
}
```

**Rust (trait in `maintenance_cycle/performance_health_duty.rs`, adapter in
`estate_performance_health_duty.rs`):** the Rust governor installs
`EstatePerformanceHealthDuty` on its `MaintenanceDaemon`
(`autonomic_governor/autonomic_governor_impl.rs:214`-`:215`), so the daily
health duty runs in both ports.
The adapter holds a GLK coordinator and estate handle, and pages through
`EstateCoordinator::audit_events`. `run_cycle_scoped` reports `health_duty_due`
instead of executing the duty inline. The governor's maintenance-category
closure detaches due work, drops both coordinator and maintenance guards,
runs the duty, then restores it under the maintenance mutex. It never takes
the coordinator lock while holding that mutex. Swift runs the duty inside
its cycle: the values and metric contract are identical despite this ordering.
Rust `run_cycle` executes due work for standalone callers; those callers must
hold no locks that their duty needs. Success advances watermark and last-run;
failure retains both for retry and emits `duty_error` with the originating
cycle tag. Coordinator poison and GLK VerbDispatchError are mapped locally to
boxed errors. Its metrics carry
the single tag `estate` (uppercase hyphenated uuid, Swift's `UUID.uuidString`
form) and `ts` = the caller's `now_epoch_secs`. An empty log emits nothing and
returns the input watermark.

```rust
pub trait PerformanceHealthDuty: Send {
    fn run_health_duty(
        &mut self,
        watermark_ms: i64,
        now_epoch_secs: f64,
    ) -> Result<i64, Box<dyn std::error::Error>>;
}

// neuron_kit::estate_performance_health_duty (re-exported at the crate root)
pub struct EstatePerformanceHealthDuty { /* coordinator, handle, estate tag */ }
impl EstatePerformanceHealthDuty {
    pub const PAGE_SIZE: usize = 2_000;
    pub const MAX_PAGES: usize = 10;
    pub fn new(coordinator: Arc<Mutex<EstateCoordinator>>, handle: EstateHandle) -> Self
}
impl PerformanceHealthDuty for EstatePerformanceHealthDuty { /* run_health_duty */ }
```

**`MaintenanceDaemon` wiring (Swift): new parameter:**

```swift
public init(reader: MaintenanceSubstrateReader, sink: MaintenanceProposalSink,
            policyStore: MaintenancePolicyStore, policy: MaintenancePolicy = .default,
            performanceHealthDuty: (any PerformanceHealthDuty)? = nil)
```

**`MaintenanceDaemon` wiring (Rust): builder method:**

```rust
impl MaintenanceDaemon {
    pub fn with_duty(mut self, duty: Box<dyn PerformanceHealthDuty>) -> Self
}
```

`performanceHealthDuty` / `with_duty` defaults to nil/None so all existing call
sites are unaffected. `AutonomicGovernor` passes
`EstatePerformanceHealthDuty(handle:kit:)` (Swift) and
`EstatePerformanceHealthDuty::new(coordinator, handle)` (Rust) at production
construction time.

**`MaintenanceDaemonState` additions:**

```swift
public var lastPerformanceHealthAt: Date?             // decodeIfPresent: nil
public var performanceHealthWatermarkMs: Int64         // decodeIfPresent: 0
```

```rust
#[serde(default)]
pub last_performance_health_epoch_secs: Option<f64>,  // absent → None
#[serde(default)]
pub performance_health_watermark_ms: i64,             // absent → 0
```

Both fields use backward-compat decode so states persisted before A7 load
cleanly without migration.

### `ThetaBasisRetrainHook` / `EstateThetaBasisRetrainHook` (v1.11.0)

Seam for the THETA-gate daily corpus basis retrain (NEURONKIT_SPEC § 12.6.1).
Injected into `DreamingDaemon` as a nil-defaulted optional parameter. The
daemon calls `retrain(now:)` once per THETA gate invocation: on BOTH the
consolidation path AND the early-return / no-data path. Failures are caught
and reported by the daemon as `theta_retrain_error` (non-fatal). A nil hook silently disables the duty
(correct for LocusOnly estates and tests that don't wire a Corpus).

Mirrors the `CorpusGrowthProbe` seam idiom: the protocol is pure (no GLK
import in the daemon); `EstateThetaBasisRetrainHook` imports GeniusLocusKit and
makes one `enqueueDuty` and one `drainDuty` of the `retrainBasis` duty, whose
drain runs `reindexCorpus` under the duty's claim lease. `retrain(now:)`
returns `true` on a completed retrain, and `false` on a DEGRADED one
(v1.27.0) or when no retrain job ran here (normally because another
process holds the claim lease; no wait); the daemon advances `lastReindexVocab` only when it
returns `true`. `retrain(now:)` throws when the retrain-basis enqueue or claim fails
(GeniusLocusKit `counterExhausted` for a refused stamp, `estateNotOpen` for a stale handle, or a failed claim; nothing runs), or when
the retrain itself throws (its claimed job is completed with concerns); the
daemon reports `theta_retrain_error` and keeps the baseline, and Rust's
governor reports the same.

**Swift (both protocol and adapter in NeuronKit):**

```swift
public protocol ThetaBasisRetrainHook: Sendable {
    /// Trigger a full corpus basis retrain. Called once per THETA cycle.
    /// Failures are caught by the daemon (non-fatal).
    /// `now` is the injected cycle timestamp — the hook MUST NOT read Date() internally.
    /// - Returns: `true` if the retrain fully completed; `false` if it was
    ///   DEGRADED (a provider skipped at its retraining backstop) or no
    ///   retrain job ran here (normally because another process holds the
    ///   claim lease). The daemon advances the vocabulary baseline only on `true`.
    /// - Throws: when the retrain-basis enqueue or claim fails (GeniusLocusKit
    ///   `counterExhausted` for a refused stamp, `estateNotOpen` for a stale
    ///   handle, or a failed claim; nothing runs), or when the
    ///   retrain itself throws (its claimed job is completed with concerns);
    ///   the daemon reports `theta_retrain_error` and keeps the baseline.
    @discardableResult
    func retrain(now: Date) async throws -> Bool
}

public struct EstateThetaBasisRetrainHook: ThetaBasisRetrainHook {
    public init(handle: EstateHandle, kit: GeniusLocusKit)
    @discardableResult
    public func retrain(now: Date) async throws -> Bool
}
```

**Rust (trait + in-memory fake in `dreaming_cycle.rs`):** this trait is a
test-only seam for exercising `run_theta_cycle_with_hook`'s gate logic in
isolation, it is NOT the production retrain path. The production Rust
THETA path in `AutonomicGovernor` calls
`genius_locus_kit::brain::bounded_retraining::reindex_with_budget_reporting`
directly under GLK's `retraining_budget()`, inside a claim of the `RetrainBasis`
duty (`claim_duty_jobs`, `complete_duty_job`) and without running when the
claim is empty, bracketed by `basis_retrain_began` / `basis_retrain_ended`,
with the outcome recorded through `record_retrain_outcome` (a handle no longer
open records no outcome and changes no census; see
NEURONKIT_SPEC § 12.6.1); its `Result<bool, CorpusKitError>`
carries the same completed/degraded/error distinction as the Swift throwing
return value and this trait's Result.

```rust
pub trait ThetaBasisRetrainHook {
    fn retrain(&mut self, now_epoch_secs: f64) -> Result<bool, DreamingError>;
}
pub struct InMemoryThetaBasisRetrainHook {
    pub retrain_calls: Vec<f64>, pub error_on_retrain: bool,
    pub degraded_on_retrain: bool,
}
impl InMemoryThetaBasisRetrainHook {
    pub fn new() -> Self;
    pub fn failing() -> Self;  // Err
    pub fn degraded() -> Self; // Ok(false)
}
```

The Rust governor wires the retrain inline after releasing its coordinator
guard rather than through the trait, so there is no
estate `ThetaBasisRetrainHook` implementation (`EstateThetaBasisRetrainHook`)
in Rust; the inline retrain is the Rust contract (R-228), recorded in § 7. The `run_theta_cycle_with_hook` method
accepts any `ThetaBasisRetrainHook` impl; `InMemoryThetaBasisRetrainHook` is
the test fake.

**`DreamingDaemon` init (Swift): new parameter** (the full initializer is in § 3):

```swift
public init(reader: DreamingSubstrateReader, sink: DreamingProposalSink,
            rewardSource: RewardSource = RecallTraceRewardSource(),
            policyStore: DreamingPolicyStore,
            triggerMode: DreamingTriggerMode = .default,
            bandit: SolverBandit = SolverBandit(),
            policy: DreamingPolicy = .default,
            growthProbe: (any CorpusGrowthProbe)? = nil,
            reindexVocabGrowthFraction: Double = autoReindexVocabGrowthFraction,
            reindexVocabGrowthFloor: Int = autoReindexVocabGrowthFloor,
            thetaRetrainHook: (any ThetaBasisRetrainHook)? = nil,
            hnswMaintenance: (any HNSWGraphMaintenance)? = nil)
```

`thetaRetrainHook` defaults to nil so all existing call sites are unaffected.
`AutonomicGovernor` passes `EstateThetaBasisRetrainHook(handle:kit:)` at
production construction time.

### Node-motion / diffusion types (SPEC § 11 diffusion)

The diffusion node-layer lens. `NodeMotion` and `NodeAnomaly` are pure data,
identical across ports. `NodeMotionLens` owns the fold + classify algorithms
(both ports) plus the estate-reading entry points `run` / `anomaly` (Swift
only: GLK-bound).

**Swift:**

```swift
public struct NodeMotion: Sendable, Equatable {
    public let rowID: UUID
    public let volatility: Double          // decay-weighted mutation mass; high → churning
    public let eventCount: Int             // distinct HLC mutation moments
    public let lastEventPhysicalMs: Int64? // most-recent event physical ms, or nil
    public let anchorTrajectory: [UInt64]  // ordered UDC anchors the node has held
    public var currentAnchor: UInt64?      // anchorTrajectory.last
    public var reanchored: Bool            // Set(anchorTrajectory).count > 1
    public init(rowID:volatility:eventCount:lastEventPhysicalMs:anchorTrajectory:)
}

public struct NodeAnomaly: Sendable, Equatable {
    public let rowID: UUID
    public let volatility: Double
    public let isChurning: Bool    // volatility ≥ churnThreshold (default 3.0)
    public let reanchored: Bool
    public let currentAnchor: UInt64?
    public var isAnomalous: Bool   // isChurning || reanchored
    public init(rowID:volatility:isChurning:reanchored:currentAnchor:)
}

public enum NodeMotionLens {
    public static let defaultNodeLambda: Double       // 0.5 — per-day decay constant
    public static let defaultChurnThreshold: Double   // 3.0 — volatility churn gate
    // Pure folds (both ports):
    public static func fold(entries: [UnifiedAuditEntry], rowID: UUID,
                            now: Date, lambdaPerDay: Double) -> NodeMotion
    public static func classify(motion: NodeMotion,
                                churnThreshold: Double = defaultChurnThreshold) -> NodeAnomaly
    // Estate-reading entry points (Swift-only, GLK-bound):
    public static func run(kit: GeniusLocusKit, handle: EstateHandle, rowID: String,
                           now: Date,
                           lambdaPerDay: Double = defaultNodeLambda) async throws -> NodeMotion
    public static func anomaly(kit: GeniusLocusKit, handle: EstateHandle, rowID: String,
                               now: Date,
                               lambdaPerDay: Double = defaultNodeLambda,
                               churnThreshold: Double = defaultChurnThreshold) async throws -> NodeAnomaly
}
```

`run` and `anomaly` require the caller's `now`. Both throw
`MOOTx01Error.invalidRowID(rowID:)` for an unparseable UUID string before
`kit.nodeAuditEntries` is called; valid uppercase and lowercase UUID strings
retain the parsed `NodeMotion.rowID`. Upstream estate-read errors propagate.

**Rust:** (pure folds only; no GLK-bound entry points)

```rust
pub struct NodeMotion {
    pub row_id: EntryUUID, pub volatility: f64, pub event_count: usize,
    pub last_event_physical_ms: Option<i64>, pub anchor_trajectory: Vec<u64>,
}
// current_anchor() -> Option<u64> ; reanchored() -> bool
pub const DEFAULT_NODE_LAMBDA: f64;     // 0.5
pub fn fold(entries: &[UnifiedAuditEntry], row_id: EntryUUID, now_ms: i64,
            lambda_per_day: f64) -> NodeMotion;

pub struct NodeAnomaly {
    pub row_id: EntryUUID, pub volatility: f64,
    pub is_churning: bool, pub reanchored: bool, pub current_anchor: Option<u64>,
}
// is_anomalous() -> bool
pub const DEFAULT_CHURN_THRESHOLD: f64; // 3.0
pub fn classify(motion: &NodeMotion, churn_threshold: f64) -> NodeAnomaly;
```

### Reduction pipeline types

The precise-reduction pipeline: pure, deterministic re-rank of a coarse
hybrid-recall pool into an exact-answer-first bounded set. All types live
in NeuronKit on both ports; CognitionKit's `PreciseRecall` recipe orchestrates.

**Swift:**

```swift
// One candidate in the reduction pool.
public struct ReductionCandidate: Sendable {
    public let id: String
    public let content: String
    public let room: String
    public let score: RecallScoreVector      // dense recall signal from GLK Step 2
    public let udcCode: String
    public let qid: String                   // Wikidata Q-ID, "" when absent
    public let udcFacets: String?
    public let coarseRank: Int               // 0-based position in coarse-grab pool
    public let eventTime: Date?
    public let filedAt: Date?
    public let isCurrentlyBelieved: Bool     // drawer state Cluster A
    public let precisionScore: Double        // stamped by reduce fold; 0 before scoring
    public init(id: String, content: String, room: String, score: RecallScoreVector,
                udcCode: String, qid: String = "", udcFacets: String?, coarseRank: Int,
                eventTime: Date? = nil, filedAt: Date? = nil,
                isCurrentlyBelieved: Bool = true, precisionScore: Double = 0)
    // `room` is the display name looked up by the drawer's parentNodeId in `nodeNames`
    // (node id -> wing and room names, as GeniusLocusKit.resolveNodeNames returns).
    // A missing id and an unhydrated hit both give "".
    public static func from(hit: RecallHit, coarseRank: Int,
                            nodeNames: [String: (wing: String, room: String)]) -> ReductionCandidate
}

// Query side: text + optional lattice anchor (UDC code and Wikidata Q-ID).
public struct ReductionQuery: Sendable, Equatable {
    public let text: String
    public let udcCode: String    // "" when unanchored
    public let qid: String        // "" when the query carries no Q-ID
    public init(text: String, udcCode: String = "", qid: String = "")
}

// Named per-candidate signal component.
public enum ReductionSignal: String, Sendable, CaseIterable, Codable {
    case text, hamming, matrix, lattice, bm25, vector, dense
    case tokenExact, temporalState, temporalText, assembly, mmr
    public var isSetLevel: Bool   // mmr, assembly — handled by compose fold, not score
    public var needsContent: Bool // text, tokenExact, mmr, temporalText, assembly need body
}

// One weighted term in a composition.
public struct WeightedSignal: Sendable, Equatable, Codable {
    public let signal: ReductionSignal
    public let weight: Double
    public init(_ signal: ReductionSignal, weight: Double = 1.0)
}

// Named, declarative reduction composition.
public struct ReductionComposition: Sendable, Equatable, Codable {
    public let name: String
    public let terms: [WeightedSignal]
    public let mmrLambda: Double    // default 0.7; used only when mmr term present
    public init(name: String, terms: [WeightedSignal], mmrLambda: Double = 0.7)
}
```

**Rust:** (identical shapes; `WeightedSignal` is also a named struct on the Rust side)

```rust
pub struct ReductionCandidate { /* same fields */ }
impl ReductionCandidate {
    // node_names maps a drawer's parent node id to its (wing, room) names.
    pub fn from_hit(hit: &RecallHit, coarse_rank: usize,
                    node_names: &HashMap<String, (String, String)>) -> Self;
}
pub struct ReductionQuery { pub text: String, pub udc_code: String, pub qid: String }
impl ReductionQuery { pub fn new(text: impl Into<String>) -> Self; }
pub enum ReductionSignal { Text, Hamming, Matrix, Lattice, Bm25, Vector, Dense,
                           TokenExact, TemporalState, TemporalText, Assembly, Mmr }
impl ReductionSignal { pub fn is_set_level(self) -> bool; pub fn needs_content(self) -> bool; }
pub struct WeightedSignal { pub signal: ReductionSignal, pub weight: f64 }
impl WeightedSignal { pub fn new(signal: ReductionSignal) -> Self;
                      pub fn weighted(signal: ReductionSignal, weight: f64) -> Self; }
pub struct ReductionComposition { pub name: String, pub terms: Vec<WeightedSignal>,
                                  pub mmr_lambda: f64 }
impl ReductionComposition { pub fn new(…) -> Self; pub fn with_lambda(…) -> Self;
                             pub fn has_mmr(&self) -> bool; pub fn has_assembly(&self) -> bool;
                             pub fn dense_per_candidate_terms(&self) -> Vec<WeightedSignal>;
                             pub fn needs_content(&self) -> bool; }
pub const DEFAULT_SURVIVOR_MULTIPLE: usize;  // 8
```

### `CompositionGrid`

The named ablation grid of all shipped `ReductionComposition` values. Adding
a composition is one entry here; the optimizer enumerates the grid against the
recall gauntlet. Both ports expose the grid; Rust uses free functions in the
`composition_grid` module rather than a namespace enum.

**Swift:**

```swift
public enum CompositionGrid {
    public static let defaultName: String       // "text"
    public static let all: [ReductionComposition]
    public static func named(_ name: String?) -> ReductionComposition
    /// W4: apply optimizer-owned recall tuning. Overrides mmrLambda on MMR
    /// compositions; non-MMR compositions returned unchanged. Pass .default
    /// to preserve spec-constant behavior (identical to named(_:)).
    public static func named(
        _ name: String?,
        applyingTuning tuning: RecallTuningManifest
    ) -> ReductionComposition
    public static var names: [String]
}
```

**Rust:**

```rust
pub const DEFAULT_NAME: &str;                         // "text"
pub fn all() -> Vec<ReductionComposition>;
pub fn named(name: Option<&str>) -> ReductionComposition;
/// W4: apply optimizer-owned recall tuning. Mirrors Swift named(_:applyingTuning:).
pub fn named_with_tuning(
    name: Option<&str>,
    tuning: &genius_locus_kit::RecallTuningManifest,
) -> ReductionComposition;
pub fn names() -> Vec<String>;
pub fn is_known(name: &str) -> bool;                  // Rust-only convenience predicate
```

### Governor types

The `AutonomicGovernor` is the production wiring that sequences all
background autonomic duties: dreaming, graph analytics, graph-centrality
cache updates, preference score updates, topology snapshots, GC sweeps, and
the bounded pool-reduce pass. It constructs the estate's `MaintenanceDaemon`
(`governor.maintenance`) but its tick does not pump it: the GeniusLocusKit
maintenance-family standing signals call
`triggerMaintenanceCycle(now:categories:)` / `run_cycle_scoped` on that
daemon, one category each, on their own cadences. Both ports have an `AutonomicGovernor`; the Rust
governor is a struct (sync; no async actor isolation). `TopologyInputsToken`
(both ports) and the producer cache types (`GraphCentralityCache`,
`PreferenceCache`) are part of the governor surface. The topology snapshot
leaves the governor through an injected closure in Swift (`topologyHandler`)
and through the `GovernorTopologySink` trait in Rust. The `estate_id` passed
by Rust to `write_topology_snapshot`, `load_topology_fingerprint` and
`load_topology_snapshot` is the uppercase hyphenated estate UUID, the same
text as Swift's `uuidString`, the Swift handler's key and the telemetry
`estate` tag. Both ports read and write that one storage key; SPEC § 11
defines the key and how existing lowercase rows are treated (S-68 as amended
2026-10-25, K-580). Lowercase rows are neither re-keyed nor read: the
`mootx01 upgrade` re-keying requirement is retired (3.0.1).

**Swift:**

```swift
public func autonomicGovernorDefaultTopologyCadenceMs() -> Int   // 300_000
public func autonomicGovernorDefaultPoolReduceCadenceMs() -> Int // 300_000

public actor AutonomicGovernor {
    public init(kit: GeniusLocusKit, handle: EstateHandle,
                baseTickMs: Int = 5000,
                graphAnalyticsIntervalMs: Int = 21_600_000,
                graphCentralityIntervalMs: Int = 21_600_000,
                preferenceIntervalMs: Int = 600_000,
                topologyCadenceMs: Int = autonomicGovernorDefaultTopologyCadenceMs(),
                poolReduceCadenceMs: Int = autonomicGovernorDefaultPoolReduceCadenceMs(),
                topologyHandler: (@Sendable (String, Date, Data, String) async -> Void)? = nil,
                topologyFingerprintLoader: (@Sendable () async -> String?)? = nil,
                topologySnapshotLoader: (@Sendable () async -> Data?)? = nil,
                topologyGate: (@Sendable () async -> Bool)? = nil,
                graphAnalyticsHandler: (@Sendable (GeniusLocusKit, EstateHandle, Date) async throws -> Void)? = nil,
                hnswMaintenance: (any HNSWGraphMaintenance)? = nil,
                poolDirectory: URL? = NovelPoolSubmitter.poolDirectory(),
                poolTableArtifactURL: URL? = NovelPoolSubmitter.tableArtifactURL(),
                gcSweepIntervalMs: Int = 30_000,
                clock: @escaping @Sendable () -> Date = { Date() },
                sessionIDSource: @escaping @Sendable () -> String = { UUID().uuidString.lowercased() })
    // One governor per estate (single `handle`). The clock is injected; the
    // `{ Date() }` default is the sanctioned outermost production wall clock.
    // sessionIDSource is the sanctioned outermost real-identity default; each
    // dreaming entry-point invocation calls it once (timer/event ids are separate).
    // graphAnalyticsHandler runs as a tracked duty Task; graphAnalyticsIntervalMs
    // is its cadence (0 fires every tick). A due run calls the handler only when
    // the estate's change signature differs from the one its last run recorded
    // (Swift: GLK topologyChangeSignature; Rust: GLK topology_change_signature).
    // A run records the signature whatever the handler's outcome, so a failing
    // handler waits for the next estate change.
    // Rust carries the same cadence and handler as
    // set_graph_analytics_cadence_ms / set_graph_analytics_handler.
    public struct GovernorReport: Sendable {
        public let dreamingFired: Bool
        public let signalsTicked: Bool
        public let graphAnalyticsFired: Bool
        public let graphCentralityFired: Bool
        public let preferenceFired: Bool
        public let topologySnapshotFired: Bool
        public let poolReduceFired: Bool
        public let tableSwapped: Bool
        public let tableVersion: UInt64
        public let gcSweepFired: Bool
        public let hnswReclaimFired: Bool
    }
    public func run() async
    // Stop contract (both ports; see "Stop and join" below). run() keeps its
    // signature: it exits once requestStop() is called and awaits in-flight duty Tasks.
    // After a stop request, no new duty Task starts. Duties already running are awaited, never cancelled.
    nonisolated public func requestStop()          // latches the stop; idempotent, non-blocking
    nonisolated public var isStopRequested: Bool
    public func stop() async                       // requestStop(), then awaits run() and every duty Task; idempotent
    public var inFlightDutyCount: Int              // duty Tasks started and not yet finished
    public func tick(now: Date) async -> GovernorReport
    public func dreamingTriggerMode() async -> DreamingTriggerMode
    public static func graphCentralityScan(…) async throws -> GraphCentralityCache
    public static func preferenceScan(…) async throws -> PreferenceCache
    public static func topologySnapshotDuty(…) async throws
}

// Stable token representing topology inputs: digest changes when any drawer,
// tunnel, active-fact or estate-tree-node field the snapshot carries changes;
// avoids redundant recomputes. Built internally from (drawers:tunnels:facts:tree:).
public struct TopologyInputsToken: Sendable, Equatable {
    public let drawerCount: Int
    public let tunnelCount: Int
    public let factCount: Int
    public let deadDrawerCount: Int
    public let deadTunnelCount: Int
    public let maxFiledAt: Date?
    public let maxEventTime: Date?
    public let inputsDigest: UInt64
    public var fingerprint: String
}

// Read-only centrality-score cache produced by graphCentralityScan.
public final class GraphCentralityCache: GraphCache, Sendable {
    public init(scores: [String: Float])
    public func graphScore(for drawerID: String) -> Float
    public var count: Int
}

// Adjacency builder helper used by graphCentralityScan (Swift public for testing).
public enum GraphCentralityAdjacency {
    public static let kgFactGroupCap: Int   // 50
    public struct Graph: Sendable {
        public let nodeIDs: [String]
        public let edges: [(String, String)]
    }
    public static func build(drawers: [Drawer], tunnels: [Tunnel], facts: [KGFact]) -> Graph
}

// Read-only preference-score cache produced by preferenceScan.
public final class PreferenceCache: PreferenceStore, Sendable {
    public init(scores: [String: Float])
    public func preferenceScore(for drawerID: String) -> Float
    public var count: Int
}

public enum PreferenceOutcomes {
    public struct Record: Sendable, Equatable {
        public let label: String
        public let endorsements: Int
        public let dismissals: Int
        public init(label: String, endorsements: Int, dismissals: Int)
    }
    public static func build(traces: [RecallTraceItem]) -> [Record]
    public static func fitterRecords(traces: [RecallTraceItem]) -> [Record]
    public static func cappedRecords(_ records: [Record]) -> [Record]
}
```

**Rust:**

```rust
pub const GRAPH_CENTRALITY_SCAN_NODE_CAP: usize;   // 10_000
// neuron_kit::graph_centrality: per-subject KG-fact group cap, twin of Swift kgFactGroupCap.
pub const KG_FACT_GROUP_CAP: usize;                // 50
pub const POOL_REDUCE_FILE_CAP: usize;             // 500
pub const PREFERENCE_TRACES_WINDOW_LIMIT: usize;
pub struct AutonomicGovernor {
    // Private time source; initialized by build_inner to Arc::new(SystemTime::now).
    clock: Arc<dyn Fn() -> SystemTime + Send + Sync>,
    // Sanctioned outermost real-identity default in build_inner:
    // Arc::new(|| Uuid::new_v4().hyphenated().to_string()).
    session_id_source: Arc<dyn Fn() -> String + Send + Sync>,
    /* other private fields */
}
// Stop signal shared by clones: one latched flag plus a wake-up channel.
// Default = unstopped, with its own flag.
#[derive(Clone, Default)]
pub struct GovernorStop { /* … */ }
impl GovernorStop {
    pub fn new() -> Self;
    pub fn from_flag(flag: Arc<AtomicBool>) -> Self;  // adopts an existing flag; a direct store is seen within 50 ms
    pub fn stop(&self);                               // latches; idempotent; wakes every waiter
    pub fn is_stopped(&self) -> bool;
    pub fn wait_timeout(&self, timeout: Duration) -> bool;  // interruptible sleep; true once stopped
}
// Handle to a governor loop on its own thread. Dropping it signals stop without joining.
pub struct GovernorThread { /* … */ }
impl GovernorThread {
    pub fn stop_signal(&self) -> GovernorStop;
    pub fn stop(&self);                               // request only
    pub fn is_finished(&self) -> bool;                // true once the thread exited or join ran
    pub fn join(&mut self) -> Result<(), String>;     // waits; Err carries a panic message; first result cached
    pub fn stop_and_join(&mut self) -> Result<(), String>;
}
pub struct GovernorReport {
    pub dreaming_fired: bool, pub signals_ticked: bool,
    pub graph_analytics_fired: bool, pub graph_centrality_fired: bool,
    pub preference_fired: bool,
    pub topology_snapshot_fired: bool, pub pool_reduce_fired: bool,
    pub table_swapped: bool, pub table_version: u64,
    pub gc_sweep_fired: bool, pub hnsw_reclaim_fired: bool,
}
// Host-injected graph-analytics handler (Swift twin: the graphAnalyticsHandler
// initializer closure). Called on the governor thread with no coordinator lock
// held; the handler locks the coordinator itself. Err is logged, never reported.
pub type GraphAnalyticsHandler = Box<
    dyn FnMut(&Arc<Mutex<EstateCoordinator>>, &EstateHandle, SystemTime) -> Result<(), String> + Send,
>;
impl AutonomicGovernor {
    // Configure before building maintenance closures or spawning; constructors stay unchanged.
    pub fn with_clock(self, clock: Arc<dyn Fn() -> SystemTime + Send + Sync>) -> Self;
    // Each dreaming entry-point invocation calls this source once.
    pub fn with_session_id_source(mut self, source: Arc<dyn Fn() -> String + Send + Sync>) -> Self;
    pub fn new(coord: Arc<Mutex<EstateCoordinator>>, handle: EstateHandle) -> Self;
    pub fn new_with_topology_sink(coord: Arc<Mutex<EstateCoordinator>>, handle: EstateHandle,
               topology_sink: Option<Box<dyn GovernorTopologySink>>) -> Self;
    // also: with_stop_flag_tick_and_pool, new_for_testing_with_pool
    pub fn stop(&self);                               // latches stop; wakes the inter-tick sleep
    pub fn stop_signal(&self) -> GovernorStop;        // take before spawn, which consumes self
    pub fn loop_tick_counter(&self) -> Arc<AtomicU64>; // ticks the run loop completed; take before spawn
    pub fn spawn(self) -> io::Result<GovernorThread>;
    pub fn spawn_with_before_tick<F>(self, before_tick: F) -> io::Result<GovernorThread>
        where F: FnMut(&mut Self, SystemTime) -> Result<(), String> + Send + 'static;
    pub fn tick(&mut self, now: SystemTime) -> GovernorReport;
    // Install the graph-analytics handler (default: none; the duty still reports its cadence).
    pub fn set_graph_analytics_handler(&mut self, handler: GraphAnalyticsHandler);
    // Override the graph-analytics cadence in ms (default 21_600_000); 0 fires every tick.
    pub fn set_graph_analytics_cadence_ms(&mut self, cadence_ms: u64);
    pub fn run_loop(&mut self);
    pub fn register_standing_signal(&mut self, spec: SchedulerSignalSpec,
                                    now: SystemTime) -> SchedulerSignalID;
    pub fn unregister_standing_signal(&mut self, id: &SchedulerSignalID) -> bool;
    pub fn register_default_standing_signals(…);   // cycle closures: Arc<dyn Fn() -> Result<_, String>>
    pub fn maintenance_tombstone_cycle(&self) -> Arc<dyn Fn() -> Result<i64, String> + Send + Sync>;
    pub fn maintenance_decay_cycle(&self) -> Arc<dyn Fn() -> Result<i64, String> + Send + Sync>;
    pub fn maintenance_by_reference_cycle(&self) -> Arc<dyn Fn() -> Result<i64, String> + Send + Sync>;
    pub fn signal_status(&self) -> Vec<SchedulerSignalReport>;
    pub fn open_signal_count(&self) -> usize;
    pub fn dreaming_trigger_mode(&self) -> DreamingTriggerMode;
    // also: set_hnsw_maintenance, set_gc_sweep_cadence_ms,
    // set_graph_centrality_cadence_ms (default 21_600_000), set_preference_cadence_ms,
    // signal_request_fire, run_loop_with_before_tick (see Security repair contract)
}
// Change-detection token; fields are private, `fingerprint()` is the surface.
// Built internally by new(drawers, tunnels, facts, tree).
pub struct TopologyInputsToken { /* drawer/tunnel/fact/dead counts, max_filed_at,
                                    max_event_time: Option<i64>, inputs_digest: u64 */ }
impl TopologyInputsToken { pub fn fingerprint(&self) -> String; }

// Topology-snapshot output seam (governor_topology_sink.rs). The Swift twin
// is the `topologyHandler` closure on the AutonomicGovernor initializer.
pub trait GovernorTopologySink: Send + Sync {
    fn write_topology_snapshot(&self, estate_id: &str, now_epoch_secs: f64,
                               payload: &str, fingerprint: &str) -> Result<(), String>;
    // Missing fingerprints and read failures return None, allowing a recompute.
    fn load_topology_fingerprint(&self, estate_id: &str) -> Option<String>;
    // Optional payload read for overlap matching and coordinate continuity.
    fn load_topology_snapshot(&self, _estate_id: &str) -> Option<String> { None }
    // Checked before estate I/O or compute; read failures return true (fail-open).
    fn is_monitoring_enabled(&self) -> bool;
}

pub struct GraphCentralityCache { /* … */ }
impl GraphCentralityCache { pub fn new(scores: HashMap<String, f32>) -> Self;
    pub fn count(&self) -> usize; }
pub struct CentralityGraph { /* node_ids, edges */ }
pub fn build_centrality_graph(drawers: &[Drawer], tunnels: &[Tunnel],
                              facts: &[KGFact]) -> CentralityGraph;
// Runs keystones over the graph; the caller wraps the map in a GraphCentralityCache.
pub fn compute_centrality_scores(graph: &CentralityGraph, estate_id: &str,
                                 now_epoch_secs: f64) -> HashMap<String, f32>;

pub struct PreferenceCache { /* … */ }
impl PreferenceCache { pub fn new(scores: HashMap<String, f32>) -> Self;
    pub fn count(&self) -> usize; }
pub struct PreferenceRecord { pub label: String, pub endorsements: i64, pub dismissals: i64 }
pub fn preference_outcomes(traces: &[RecallTraceItem]) -> Vec<PreferenceRecord>;
// neuron_kit::preference_fitter_records
pub fn preference_fitter_records(traces: &[RecallTraceItem]) -> Vec<PreferenceRecord>;
// neuron_kit::preference_cap_records
pub fn preference_cap_records(records: Vec<PreferenceRecord>) -> Vec<PreferenceRecord>;
pub fn compute_preference_scores(records: &[PreferenceRecord], now_epoch_secs: f64)
    -> Result<HashMap<String, f32>, TournamentError>;
```

### Maintenance daemon surface

```swift
public actor MaintenanceDaemon { /* see § 3 for methods */ }

public struct MaintenancePolicy: Sendable, Equatable, Codable {
    public var tickIntervalMs: Int                  // 300_000
    public var auditCheckIntervalMs: Int            // 300_000
    public var decayWindowSeconds: Double           // 2_592_000 (30d)
    public var tombstoneGraceSeconds: Double        // 604_800 (7d)
    public var byReferenceDriftThreshold: Float     // 0.25
    public init(...)
    public static let `default`: MaintenancePolicy
}
public protocol MaintenancePolicyStore: Sendable {
    func loadPolicy() async throws -> MaintenancePolicy?
    func savePolicy(_ policy: MaintenancePolicy) async throws
    func loadDaemonState() async throws -> MaintenanceDaemonState?     // default: nil   (F6)
    func saveDaemonState(_ state: MaintenanceDaemonState) async throws // default: no-op (F6)
}
public actor InMemoryMaintenancePolicyStore: MaintenancePolicyStore { public init(_ initial: MaintenancePolicy? = nil) }
// Manifest-backed store (F6 / the daemon-state persistence contract): persists policy + daemon cycle state to
// the estate manifest through kit.meta(in:key:) and
// kit.setMeta(in:key:value:).
public struct EstateManifestMaintenancePolicyStore: MaintenancePolicyStore {
    public init(handle: EstateHandle, kit: GeniusLocusKit)
}
// Daemon cycle state carried across restarts (F6): lastTickAt, lastAuditCheckAt,
// proposedKeys, cycleCount, lastPerformanceHealthAt, performanceHealthWatermarkMs.
// Codable.
public struct MaintenanceDaemonState: Sendable, Equatable, Codable { /* … */ }

public protocol MaintenanceSubstrateReader: Sendable {
    func activeDrawers() async throws -> [Drawer]      // decay and Step 5.9 (bounded, 512)
    func allActiveDrawers() async throws -> [Drawer]   // every live Cluster-A drawer, unbounded: the I-3 scan (SPEC § 5 B-4a)
    func tombstonedDrawers() async throws -> [Drawer]
    func learnedReferences() async throws -> [LearnedReferenceObservation]
    func currentAuditLog() async throws -> UnifiedAuditLog
    func qidPendingDrawers(limit: Int) async throws -> [Drawer]   // the Q-ID-pending retry batch
}
public protocol MaintenanceProposalSink: Sendable {
    // Drawer targets go to GLK `propose`; audit-integrity and by-reference-drift
    // frames to GLK `proposeSystemState` at `now` (SPEC § 5.1). No remediation method (B-2).
    func propose(_ frame: ProposeFrame, now: Date) async throws
    func recordCycleDiary(_ entry: DiaryEntry, now: Date) async throws  // caller's cycle instant
    // Q-ID retry write: applies the new provenance (enrichment-status bits)
    // through Estate.mutateProvenance with an audit row. The status is
    // `qidCompleted` on a resolved retry and `qidProposed` on an unresolved one
    // (SPEC § 5.1 row B). `now` is caller-supplied.
    func updateEnrichmentStatus(rowID: RowID, newProvenance: Int64, now: Date) async throws
}
public struct LearnedReferenceObservation: Sendable, Equatable {
    public let referenceRowID: RowID, sourceDriftFraction: Float
    public init(...)
}
public struct MaintenanceCycleReport: Sendable, Equatable {
    public let tickedAt: Date
    public let auditChecked: Bool
    public let auditReport: AuditChainReport?
    public let proposalsEmitted: [ProposeFrame]
    public let decayCandidates: Int
    public let tombstoneCandidates: Int
    public let byReferenceDrifts: Int
    public let suppressedDuplicates: Int
    public let diaryEntry: DiaryEntry
    public let qidRetried: Int
    public let qidResolved: Int
    public let qidProposed: Int
    public let qidStillPending: Int
    public let nodeInvariantViolations: Int
}
```

**Rust (`maintenance_cycle.rs`):** the reader returns one gathered scan; the
sink writes through `ProposeFrameOut` / `MaintenanceDiaryEntry`. `scan` returns
a failed GLK coordinator read's `VerbDispatchError` unchanged, and the cycle
returns that error before any step runs.

```rust
pub struct MaintenancePolicy {
    pub tick_interval_ms: i64, pub audit_check_interval_ms: i64,
    pub decay_window_seconds: f64, pub tombstone_grace_seconds: f64,
    pub by_reference_drift_threshold: f32,
}
pub struct MaintenanceDaemonState {
    pub last_fire_epoch_secs: Option<f64>, pub last_audit_check_epoch_secs: Option<f64>,
    pub proposed_keys: Vec<String>, pub cycle_count: i64,
    pub last_performance_health_epoch_secs: Option<f64>, pub performance_health_watermark_ms: i64,
}
pub struct MaintenanceScan {
    pub audit: Option<AuditVerdict>, pub forbidden_drawer_ids: Vec<String>,
    pub aged_active: Vec<AgedRow>,
    pub aged_tombstoned: Vec<AgedRow>, pub reference_drift: Vec<DriftRow>,
    pub qid_pending_drawers: Vec<QidPendingRow>, pub node_invariant_rows: Vec<NodeInvariantRow>,
}
pub trait MaintenanceSubstrateReader { fn scan(&self) -> Result<MaintenanceScan, VerbDispatchError>; }
pub trait MaintenanceProposalSink {
    // Err carries the refused or failed write (B-4: the key is not recorded).
    fn propose(&mut self, frame: ProposeFrameOut) -> Result<(), String>;
    fn record_cycle_diary(&mut self, entry: MaintenanceDiaryEntry);
    fn update_enrichment_status(&mut self, row_id: &str, new_provenance: i64,
                                now_epoch_secs: f64);
}
pub struct MaintenanceCycleReport {
    pub health_duty_due: bool, // scoped cycle reports work for post-lock execution
    pub audit_checked: bool, pub proposals_emitted: Vec<ProposeFrameOut>,
    pub decay_candidates: usize, pub tombstone_candidates: usize,
    pub by_reference_drifts: usize, pub suppressed_duplicates: usize,
    pub diary_entry: MaintenanceDiaryEntry,
    pub qid_retried: usize, pub qid_resolved: usize, pub qid_proposed: usize,
    pub qid_still_pending: usize, pub node_invariant_violations: usize,
}
```

The Rust `EstateMaintenanceSink<'a>` borrows the coordinator for one cycle and
holds no store. It writes drawer-target proposals (decay, tombstone,
enrichment) through GLK `propose`, which assigns the id and stamps GLK's default
axes; audit-integrity and by-reference-drift proposals through GLK
`propose_system_state`, which stores them under the id
`maintenance-<now>-<target>` (SPEC § 5.1 port-parity note, C-4; Orc #45169);
the cycle diary through GLK `add_whole_diary_entry`, under the deterministic
`maintenance-<now>-<n>` id; and the enrichment flip through GLK
`update_enrichment_status`. A failed `propose` returns its error and also
pushes it to `write_errors`, where the other write failures collect. The Rust
governor mints its signals lane through GLK `SerialLaneScheduler::for_estate`
(K-326 closed).

```rust
// neuron_kit::EstateMaintenanceSink (also neuron_kit::estate_maintenance_sink)
pub struct EstateMaintenanceSink<'a> {
    pub write_errors: Vec<String>, /* coord, handle, now, id counter */
}
impl<'a> EstateMaintenanceSink<'a> {
    // `now` is epoch milliseconds, the timestamp of every proposal and diary row.
    pub fn new(coord: &'a EstateCoordinator, handle: EstateHandle, now: i64) -> Self;
}
// neuron_kit::estate_manifest_policy_store
pub struct EstateManifestMaintenancePolicyStore<C: CoordinatorAccess> { /* coord, handle */ }
impl<C: CoordinatorAccess> EstateManifestMaintenancePolicyStore<C> {
    pub fn new(coord: C, handle: EstateHandle) -> Self;
}
impl<C: CoordinatorAccess> MaintenancePolicyStore for EstateManifestMaintenancePolicyStore<C> {}
```

### Supporting value types

```swift
// NeuronKitLogging.swift: the OSLog subsystem every NeuronKit Logger binds.
// Set once at host startup, before any NeuronKit work; default "com.mootx01.kit".
public enum NeuronKitLogging {
    public nonisolated(unsafe) static var subsystem: String
}

// ScoredLane.swift: the scored recall lane passed to hybridRecall(scoredLane:).
public struct ScoredLane: Sendable {
    public let frame: RecallFrame
    public let queryText: String
    public let traceLimit: Int
    public let scoring: GLKRecallScoring
    public let door: String?
    public init(frame: RecallFrame, queryText: String, traceLimit: Int,
                scoring: GLKRecallScoring = .raw, door: String? = nil)
}

// Reduction/QueryDateWindow.swift (Rust: query_date_window.rs, same names in snake_case).
public struct QueryDateWindow: Sendable, Equatable {
    public init(start: String, end: String, matchedText: String)
}
public enum QueryDateParse: Sendable, Equatable { /* … */ }
public func parseQueryDateExpression(_ query: String) -> QueryDateParse
public func expandMonthOnly(month: Int, matchedText: String,
                            years: ClosedRange<Int>) -> [QueryDateWindow]
public func windowContains(_ window: QueryDateWindow, eventTime: String) -> Bool
public func paddedWindow(_ window: QueryDateWindow, days: Int) -> QueryDateWindow
public func isDateSeekingQuery(_ query: String) -> Bool

// Timing/TimingDerivation.swift (Rust: timing_derivation.rs).
public struct TimingAuditEvent: Sendable {
    public init(verb: String, physicalTimeMs: Int64, rowID: UUID, reason: String?)
}
public struct TimingDerivation: Sendable { /* … */ }
public func deriveTimings(events: [TimingAuditEvent], sinceExclusiveMs: Int64) -> TimingDerivation
```

## § 3: Public functions

Behavioral contracts: SPEC § 4–§ 5, § 7. Functions on the `NeuronKit`
namespace are listed first, then the daemon actor methods, then the
reasoning lenses.

### Lattice-anchor inference (SPEC § 5.1 failure-mode census, C-Det)

**Swift:**

```swift
extension NeuronKit {
    public static func inferLatticeAnchor(_ content: String) -> LatticeAnchorInference
}
```

**Rust:**

```rust
pub fn infer_lattice_anchor(content: &str) -> LatticeAnchorInference;
```

### Hybrid recall + standalone MMR (SPEC B-6, C-8; standalone MMR § 2)

**Swift:**

```swift
// RRF + MMR over the GLK recall verb; pages into a RecallStream. B-1 boundary.
// cueTerms feed the rerank's cue matching; scoredLane, when supplied, routes
// the recall through the GLK scored lane (scoring / door) instead of the frame.
// - Throws: GLK errors unchanged (SPEC § 6). The provisioned reads (recall
//   tuning; the chest_recall_diversity preference when tuning.chestDiversity
//   is false) run before the recall verb and forward their error unchanged.
//   They fail only with estateNotOpen, which the recall verb raises for the
//   same handle, so no Swift test tells a read error from recall's own.
public func hybridRecall(_ frame: RecallFrame, handle: EstateHandle,
                         on glk: GeniusLocusKit, now: Date,
                         tuning: RecallFrameTuning = .default,
                         cueTerms: [String] = [],
                         scoredLane: ScoredLane? = nil) async throws -> RecallStream

// 3-char lowercase shingle Jaccard similarity (the rerank's diversity metric).
extension NeuronKit {
    public static func shingleSimilarity(_ a: String, _ b: String) -> Float
}

// Standalone canonical Engram-distance MMR (SPEC § 2 scope). Caller supplies
// the per-row fingerprint derivation, keeping mmrRank free of estate context.
public func mmrRank(candidates: [Drawer], query: Engram, lambda: Float, k: Int,
                    fingerprint: (Drawer) -> Engram) -> [Drawer]
```

**Rust:** (GLK entry point + rerank + paging + standalone MMR)

```rust
// GLK recall: forwards now (epoch MILLISECONDS) to recall verb; RRF+MMR, paged results.
// Emits 3 telemetry samples with ts in epoch SECONDS (now / 1000.0).
// Calls the recall verb first; its Err returns before any preference read (a
// stale or quiesced handle fails here: EstateNotOpen / EstateQuiesced). Then,
// only when tuning.chest_diversity is false, reads the estate preference
// chest_recall_diversity (EstateCoordinator::provisioned_preference) and
// returns its VerbDispatchError unchanged: VerbError::UnderlyingEstateFailure
// { verb: "preferenceTable" } when the estate has no preference table. Never
// reads the provisioned recall tuning. No page from a defaulted read (SPEC § 6).
pub fn hybrid_recall(
    coordinator: &EstateCoordinator, handle: &EstateHandle,
    frame: RecallFrame, tuning: &RecallFrameTuning, now: i64,
    cue_terms: &[String],
) -> Result<Vec<RecallPage>, VerbDispatchError>;

// Pure rerank + paging engine (no estate dependency).
pub fn rerank(drawers: &[DrawerRow], tuning: &RecallFrameTuning,
              cue_terms: &[String]) -> Vec<DrawerRow>;
// Same, with per-row container ids for chest diversity (ADR-027 D3).
pub fn rerank_with_containers(drawers: &[DrawerRow], containers: &[Option<String>],
                              tuning: &RecallFrameTuning, cue_terms: &[String]) -> Vec<DrawerRow>;
pub fn page_recall(rows: &[DrawerRow], page_size: i32) -> Vec<RecallPage>;
pub fn shingles(s: &str) -> std::collections::BTreeSet<String>;     // 3-char lowercase
pub fn shingle_similarity(a: &str, b: &str) -> f32;                 // Jaccard

// Standalone canonical Engram-distance MMR (mmr_rank.rs; Rust port of
// MMRRank.swift). The caller supplies the fingerprints directly. Panics if
// lambda is outside [0, 1].
pub fn mmr_select(fingerprints: &[Engram], query: &Engram, lambda: f32, k: i64) -> Vec<usize>;
pub fn mmr_rank(fingerprints: &[Engram], query: &Engram, lambda: f32, k: i64) -> Vec<Engram>;
```

### Context synthesis (SPEC C-9)

**Swift:**

```swift
public enum ContextSynthesizer {
    // estate is reserved and untouched (C-9): present only for shape parity.
    public static func synthesize(from page: RecallStream.Page,
                                  estate: EstateHandle,
                                  maxKeyInsights: Int = 3) async throws -> ContextDocument
}
```

**Rust:**

```rust
pub fn synthesize(page: &RecallPage, meta: &[DrawerRowMeta], max_key_insights: usize) -> ContextDocument;

/// First-line excerpts from up to `max_count` provenance-admissible rows.
/// Missing meta entries (short or absent vector at index `i`) contribute
/// nothing — fail closed. `make_summary` and `currently_believed_rate`
/// continue to treat absent entries as default (via `meta_or_default`).
pub fn make_key_insights(rows: &[DrawerRow], meta: &[DrawerRowMeta], max_count: usize) -> Vec<String>;
```

### Branch operations (SPEC I-15)

Thin forwards over the GeniusLocusKit COW branch verbs; NeuronKit stores
no branch state. Both ports forward to their corresponding GLK verbs and
propagate downstream errors unchanged: Rust returns `BranchError`; Swift throws
GLK errors, including `GeniusLocusKitError` branch refusals. The Swift surface is static methods on
`NeuronKit`; the Rust surface is free functions in `neuron_kit::branch_ops`.

**Swift:**

```swift
extension NeuronKit {
    public static func deriveBranch(name: String, from estate: EstateHandle,
                                    in kit: GeniusLocusKit, now: Date) async throws -> any BranchHandle
    public static func promoteBranch(_ branch: any BranchHandle, replacing estate: EstateHandle,
                                     in kit: GeniusLocusKit, now: Date) async throws
    @discardableResult
    public static func mergeDrawers(_ drawerIDs: [DrawerID], from branch: any BranchHandle,
                                    into estate: EstateHandle, in kit: GeniusLocusKit,
                                    now: Date) async throws -> MergeReport
}
```

**Rust** (`packages/kits/NeuronKit/rust/src/branch_ops.rs`; GLK forwards at
`packages/kits/GeniusLocusKit/rust/src/branches/glk_derive_branch.rs:36`, `glk_promote_branch.rs:25`, `glk_merge_drawers.rs:13`):

```rust
pub fn derive_branch(coordinator: &mut EstateCoordinator, name: impl Into<String>,
                     handle: &EstateHandle, now: i64) -> Result<BranchId, BranchError>;   // branch_ops.rs:23
pub fn promote_branch(coordinator: &mut EstateCoordinator, branch_id: BranchId,
                      handle: &EstateHandle, now: i64) -> Result<usize, BranchError>;     // branch_ops.rs:44 (rows promoted)
pub fn merge_drawers(coordinator: &mut EstateCoordinator, drawer_ids: &[String],
                     branch_id: BranchId, handle: &EstateHandle, now: i64)
                     -> Result<MergeReport, BranchError>;                                 // branch_ops.rs:66
```

Time (5.0.0): all three Swift verbs require trailing `now: Date`, forwarded
unchanged to GLK without a default, wall-clock read, fallback or overload. Rust's
three forwards take `now: i64` in epoch milliseconds and are unchanged. GLK
15.0.0 adopts LocusKit 8.0.0 capture-now.

Derivation preserves source `eventTime` and captures snapshot rows at `now`
(`packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/Branches/EstateBranch.swift:194-209`).
Promotion and merge preserve source `eventTime` and pass `now` to mode-aware
capture (`packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/Verbs/GeniusLocusKit+glkPromoteBranch.swift:123-130`
and `Verbs/GeniusLocusKit+glkMergeDrawers.swift:134-141`), then row-only capture (`packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/Intake/GeniusLocusKit+captureWithMode.swift:92`,
`packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/Verbs/GeniusLocusKit+capture.swift:41-46`).
LocusKit stores `filedAt: now` and `eventTime: frame.eventTime ?? now`
(`packages/kits/LocusKit/Sources/LocusKit/EstateVerbs.swift:201-211`). The derive
stored-time test is twinned in Swift and Rust; Swift promote and merge stored-time
twins do not yet exist, though Rust has them. S-282 and K-811 are not declared
closed by this change.

`packages/kits/NeuronKit/rust/tests/branch_ops_tests.rs` contains only three
now-stamp tests: derive, promote and merge. Swift `BranchBenchmarkTests.swift`
contains `deriveBranchStampsSnapshotRowsWithGivenNow` and the scripted benchmark
tests. GeniusLocusKit's `GLK_COW_01_BranchTests.swift` and `rust/src/branches.rs`
tests cover derivation, lineage depth, promote-to-won and merging requested
drawers. The branch-operations concordance lists the refusal coverage and gaps.

### Migration benchmark + tournament (SPEC B-7, C-13, I-16)

**Swift:**

```swift
extension NeuronKit {
    // READ-ONLY: drives only BranchHandle.recall(_:now:), passing the now it is given (B-5).
    public static func benchmark(branch: any BranchHandle, against origin: ExternalCorpus,
                                 queries: [RecallFrame] = [], now: Date) async throws -> BenchmarkReport

    // Benchmarks each branch, applies the zero-silent-loss gate BEFORE ranking,
    // ranks survivors by recallOverlap * meanReciprocalRank. Never promotes (I-16).
    public static func runTournament(branches: [any BranchHandle], against baseline: ExternalCorpus,
                                     queries: [RecallFrame] = [], evaluatedAt: Date,
                                     interval: DateInterval) async throws -> TournamentReport
}
```

**Rust** (`benchmark_live.rs`, `tournament_live.rs`):

```rust
// READ-ONLY: drives only EstateBranch::recall_with. Re-exported at the crate
// root as `benchmark_branch`.
pub fn benchmark(branch: &EstateBranch, expected_ids: &[String],
                 query_frames: Vec<RecallFrame>, now: i64) -> BenchmarkReport;
// Benchmarks every branch, then rank_tournament.
pub fn run_tournament<F>(branches: &[EstateBranch], expected_ids: &[String],
                         make_queries: F, now: i64) -> TournamentReport
    where F: Fn() -> Vec<RecallFrame>;
// Zero-silent-loss gate BEFORE ranking (C-13), then rank survivors. Pure.
pub fn rank_tournament(scored: Vec<(String, BenchmarkReport)>, now: i64) -> TournamentReport;
```

### Bradley-Terry batch MLE (SPEC B-5, § 6, C-6, C-Det)

**Swift:**

```swift
public func bradleyTerry(outcomes: [PairwiseOutcome], now: Date) throws -> [BradleyTerryScore]
// Throws MOOTx01Error.selfPairing / .disconnectedComparisonGraph. Empty input -> [].
// (.tooManyCompetitors is raised by learnedPreference, not by the fitter itself.)
```

**Rust:**

```rust
pub fn bradley_terry(outcomes: &[PairwiseOutcome], now_epoch_secs: f64) -> Result<Vec<BradleyTerryScore>, TournamentError>;
// Err(TournamentError::SelfPairing(id)) / Err(DisconnectedComparisonGraph). Empty -> Ok(vec![]).
// (TooManyCompetitors is raised by learned_preference.)
```

### Dreaming daemon (SPEC § 3.1)

**Swift:**

```swift
extension NeuronKit {
    public static func dreamingDaemon(reader: DreamingSubstrateReader, sink: DreamingProposalSink,
                                      policyStore: DreamingPolicyStore,
                                      rewardSource: RewardSource = RecallTraceRewardSource(),
                                      triggerMode: DreamingTriggerMode = .default,
                                      bandit: SolverBandit = SolverBandit()) -> DreamingDaemon
}

public actor DreamingDaemon {
    public init(reader: DreamingSubstrateReader, sink: DreamingProposalSink,
                rewardSource: RewardSource = RecallTraceRewardSource(),
                policyStore: DreamingPolicyStore, triggerMode: DreamingTriggerMode = .default,
                bandit: SolverBandit = SolverBandit(),
                policy: DreamingPolicy = .default,
                growthProbe: (any CorpusGrowthProbe)? = nil,
                reindexVocabGrowthFraction: Double = autoReindexVocabGrowthFraction,
                reindexVocabGrowthFloor: Int = autoReindexVocabGrowthFloor,
                thetaRetrainHook: (any ThetaBasisRetrainHook)? = nil,
                hnswMaintenance: (any HNSWGraphMaintenance)? = nil)
    public func registerDreamingPolicy(minSuccessRate: Float = 0.6, minConfidence: Float = 0.7,
                                       minAttempts: Int = 3, tickIntervalMs: Int = 300_000,
                                       eventObservationThreshold: Int = 1,
                                       betaPruneWindowSeconds: Double = DreamingPolicy.defaultBetaPruneWindowSeconds) async throws
    public func loadPersistedPolicy() async throws
    public func currentPolicy() -> DreamingPolicy
    public func currentTriggerMode() -> DreamingTriggerMode
    public func currentBandit() -> SolverBandit
    public func rewardSourceKind() -> RewardSourceKind
    // ALPHA co-recall pair counter (order-insensitive key); also records the pair's last co-recall time.
    public func bumpCoRecall(_ a: String, _ b: String, at now: Date)
    public func coRecallCount(_ a: String, _ b: String) -> Int
    public func timerDue(now: Date) -> Bool                                 // would pump fire; no state change
    public func pump(now: Date, sessionID: String) async throws -> DreamingCycleReport?       // timer path; fires iff interval elapsed
    // Event path: fires when observationCount >= policy.eventObservationThreshold
    // in .event / .hybrid mode; nil in .timer mode.
    public func pumpOnEvent(observationCount: Int, now: Date, sessionID: String) async throws -> DreamingCycleReport?
    @discardableResult
    public func triggerDreamingCycle(now: Date, sessionID: String) async throws -> DreamingCycleReport   // on-demand
    // REM cycles (remCycleTable): due-checks do not mutate state.
    public func thetaDue(now: Date) -> Bool
    public func betaDue(now: Date) -> Bool
    public func omegaDue(now: Date) -> Bool
    @discardableResult public func runThetaCycle(now: Date) async throws -> DreamingCycleReport?
    // REM-BETA drops a pair from consolidated and coRecallCounts when it was last co-recalled more than
    // betaPruneWindowSeconds before now, unless consolidated >= minConfidence and count >= minAttempts;
    // betaPruneFloor and the orphan-count rule still apply.
    @discardableResult public func runBetaCycle(now: Date) async throws -> DreamingCycleReport?
    @discardableResult public func runOmegaCycle(now: Date) async throws -> DreamingCycleReport?
    // Dispatches by kind; performs no due-check (callers gate first).
    @discardableResult
    public func runCycleForKind(_ kind: RemCycleKind, now: Date, sessionID: String) async throws -> DreamingCycleReport?
    public func lastRunAt(for kind: RemCycleKind) -> Date?
    public static let betaPruneFloor: Float               // 0.01
    public static let thetaUsedDrawerCap: Int             // 200
    public static let thetaCadenceSecs: TimeInterval      // 86_400
    public static let betaCadenceSecs: TimeInterval       // 604_800
    public static let omegaCadenceSecs: TimeInterval      // 1_209_600
}
```

**Rust (`dreaming_cycle.rs`):** the seams are passed per call rather than held.

```rust
impl DreamingDaemon {
    pub fn new(policy: DreamingPolicy) -> Self;
    pub fn with_trigger_mode(policy: DreamingPolicy, trigger_mode: DreamingTriggerMode) -> Self;
    pub fn daemon_state(&self) -> DreamingDaemonState;
    pub fn restore_state(&mut self, state: DreamingDaemonState);
    pub fn current_bandit(&self) -> SolverBandit;
    pub fn set_bandit(&mut self, bandit: SolverBandit);
    pub fn set_reindex_vocab_growth_fraction(&mut self, fraction: f64);
    pub fn set_reindex_vocab_growth_floor(&mut self, floor: i64);
    pub fn bump_co_recall(&mut self, a: &str, b: &str, now_epoch_secs: f64);
    pub fn co_recall_count(&self, a: &str, b: &str) -> u64;
    pub fn timer_due(&self, now_epoch_secs: f64) -> bool;
    pub fn pump<R, Q, S>(&mut self, now_epoch_secs: f64, session_id: &str, reader: &R, reward_source: &Q,
                         sink: &mut S) -> Option<DreamingCycleReport>;
    pub fn pump_on_event<R, Q, S>(&mut self, observation_count: i64, now_epoch_secs: f64,
                                  session_id: &str, reader: &R, reward_source: &Q,
                                  sink: &mut S) -> Option<DreamingCycleReport>;
    pub fn run_cycle<R, Q, S>(&mut self, now_epoch_secs: f64, session_id: &str, reader: &R, reward_source: &Q,
                              sink: &mut S) -> DreamingCycleReport;
    pub fn theta_due(&self, now_epoch_secs: f64) -> bool;
    pub fn beta_due(&self, now_epoch_secs: f64) -> bool;
    pub fn omega_due(&self, now_epoch_secs: f64) -> bool;
    pub fn run_theta_cycle<R, S>(…) -> Option<DreamingCycleReport>;
    pub fn run_theta_cycle_with_hook<R, S, H>(…) -> Option<DreamingCycleReport>;
    // REM-BETA drops a pair last co-recalled more than beta_prune_window_secs before now, unless
    // consolidated >= min_confidence and count >= min_attempts; the prune floor and orphan-count rule still apply.
    pub fn run_beta_cycle(&mut self, now_epoch_secs: f64) -> Option<DreamingCycleReport>;
    pub fn run_beta_cycle_with_hnsw<M>(…) -> Option<DreamingCycleReport>;
    pub fn run_omega_cycle<R, S>(…) -> Option<DreamingCycleReport>;
    pub fn last_run_epoch_secs(&self, kind: &str) -> Option<f64>;   // "theta" | "beta" | "omega"
    pub fn run_cycle_with_probe<R, Q, S, P>(&mut self, now_epoch_secs: f64, session_id: &str,
                                            reader: &R, reward_source: &Q, sink: &mut S,
                                            probe: Option<&mut P>) -> DreamingCycleReport;
    pub fn check_corpus_growth<P: CorpusGrowthProbe>(…);
    pub fn check_corpus_growth_with_hnsw<P, M>(…);
    pub fn theta_retrain_warranted(&self, live_vocab: i64) -> bool;
    pub fn advance_reindex_vocab(&mut self, live_vocab: i64);
}
```

`run_cycle_for_kind` is the Rust twin of Swift `runCycleForKind(_:now:sessionID:)`
(`Sources/NeuronKit/Dreaming/DreamingDaemon.swift:1525`): one entry point that
dispatches a REM kind to its cycle. In both ports only ALPHA uses the session
id; THETA, BETA and OMEGA ignore it. The Rust method routes through
`run_theta_cycle` / `run_beta_cycle` / `run_omega_cycle` without hooks, so a
host that needs the retrain or HNSW seams calls the `*_with_hook` /
`*_with_hnsw` functions directly. It has no production caller in either port
(the governor sequences the kinds itself); it exists for hosts and tests that
drive one kind by name.

```rust
pub fn run_cycle_for_kind<R, Q, S>(&mut self, kind: RemCycleKind, now_epoch_secs: f64,
                                   session_id: &str, reader: &R, reward_source: &Q,
                                   sink: &mut S) -> Option<DreamingCycleReport>;
```

**Dream telemetry producers (Rust, SPEC § 10.1).** `check_corpus_growth` runs
scoped-basis maintenance and then the vocabulary-growth gate;
`check_corpus_growth_with_hnsw` runs the gate only. Beyond the seam functions,
four `pub(crate)` producers let the resident governor, which runs the THETA scoped
basis and the inline retrain itself, emit through the same code:

```rust
pub(crate) fn report_dream_error(&self, operation: &str, error: &dyn std::fmt::Display, now_epoch_secs: f64);
pub(crate) fn report_scoped_basis_degraded(&self, now_epoch_secs: f64);
pub(crate) fn report_theta_retrain(&self, completed: bool, now_epoch_secs: f64);
pub(crate) fn report_theta_retrain_skipped(&self, live_vocab: i64, now_epoch_secs: f64);
```

Dreaming `sessionID` / `session_id` is required, has no default, and is passed
verbatim to both bracket hooks. Rust `EstateDreamingSink` persists it through
`append_dream_cycle_marker` as the dream-cycle audit marker. The governor or
the direct daemon caller owns that identity; the cycle never derives one.
Swift `runCycleForKind` forwards it only for ALPHA; other kinds ignore it.
The governor calls its injected id source once per dreaming call, including
separate timer/event calls within one tick.

A session id is opaque, lowercase and hyphenated in 8-4-4-4-12 form
(R-149: “opaque, lowercase and hyphenated”). It is matched by equality
only; nothing parses it (K-79).

### Maintenance daemon (SPEC § 4 I-3, § 5 B-4a, § 9 C-4)

**Swift:**

```swift
public actor MaintenanceDaemon {
    public init(reader: MaintenanceSubstrateReader, sink: MaintenanceProposalSink,
                policyStore: MaintenancePolicyStore, policy: MaintenancePolicy = .default,
                performanceHealthDuty: (any PerformanceHealthDuty)? = nil)
    public func registerMaintenancePolicy(tickIntervalMs: Int = 300_000, auditCheckIntervalMs: Int = 300_000,
                                          decayWindowSeconds: Double = 2_592_000,
                                          tombstoneGraceSeconds: Double = 604_800,
                                          byReferenceDriftThreshold: Float = 0.25) async throws
    public func loadPersistedPolicy() async throws
    public func currentPolicy() -> MaintenancePolicy
    public func due(now: Date) -> Bool                                      // interval elapsed; no state change
    public func pump(now: Date) async throws -> MaintenanceCycleReport?       // all three categories, iff interval elapsed
    @discardableResult
    public func triggerMaintenanceCycle(now: Date) async throws -> MaintenanceCycleReport   // all three categories
    @discardableResult
    public func triggerMaintenanceCycle(now: Date, categories: MaintenanceCategories) async throws -> MaintenanceCycleReport
}

/// The three selectable maintenance categories. The standing signals pass one each
/// (`maintenance-daemon` → .tombstone, `decay-sweep` → .decay,
/// `by-reference-validity` → .byReference); an unselected category contributes
/// no candidates. The audit-chain monitor runs on its audit-check cadence
/// (SPEC § 9 C-4); the forbidden-combination scan (I-3; it reads every live
/// Cluster-A drawer on every call), the Q-ID retry and the diary entry run on
/// every call.
public struct MaintenanceCategories: OptionSet, Sendable {
    public static let tombstone: MaintenanceCategories     // tombstoned rows past the grace window
    public static let decay: MaintenanceCategories         // live Cluster-A rows past the decay window, accepted excluded (SPEC B-4a)
    public static let byReference: MaintenanceCategories   // LearnedReference rows at or above the drift threshold
    public static let all: MaintenanceCategories           // what pump(now:) and triggerMaintenanceCycle(now:) run
}
```

**Rust (`maintenance_cycle.rs`):**

```rust
pub struct MaintenanceCategories { pub tombstone: bool, pub decay: bool, pub by_reference: bool }
impl MaintenanceCategories { pub const ALL: Self; pub const TOMBSTONE: Self;
                             pub const DECAY: Self; pub const BY_REFERENCE: Self; }
impl MaintenanceDaemon {
    pub fn new(policy: MaintenancePolicy) -> Self;
    pub fn with_duty(self, duty: Box<dyn PerformanceHealthDuty>) -> Self;
    pub fn daemon_state(&self) -> MaintenanceDaemonState;
    pub fn restore_state(&mut self, state: MaintenanceDaemonState);
    pub fn due(&self, now_epoch_secs: f64) -> bool;
    pub fn pump<R, S>(&mut self, now_epoch_secs: f64, reader: &R, sink: &mut S)
        -> Result<Option<MaintenanceCycleReport>, VerbDispatchError>;
    pub fn run_cycle<R, S>(&mut self, now_epoch_secs: f64, reader: &R, sink: &mut S)
        -> Result<MaintenanceCycleReport, VerbDispatchError>
        where R: MaintenanceSubstrateReader, S: MaintenanceProposalSink;            // == run_cycle_scoped(…, ALL)
    pub fn run_cycle_scoped<R, S>(&mut self, now_epoch_secs: f64, reader: &R, sink: &mut S,
                                  categories: MaintenanceCategories)
        -> Result<MaintenanceCycleReport, VerbDispatchError>
        where R: MaintenanceSubstrateReader, S: MaintenanceProposalSink;            // twin of triggerMaintenanceCycle(now:categories:)
}
```

### Reasoning lenses (SPEC § 7, § 8)

Pure, deterministic shapes over the gated SubstrateML / matrix-tier
primitives (I-17, I-18). Each is total over edge inputs (B-8, C-16)
except `learnedPreference`, which forwards the fitter's typed error.
Authored Swift-first; the Rust leg is corrected to match (C-18). Swift
lenses hang off the `NeuronKit` namespace; Rust lenses are free functions
in `neuron_kit`.

**Swift:**

```swift
extension NeuronKit {
    // § 7.1 Structure — over the drawer/tunnel graph (undirected, weight 1).
    // estate + now tag the VizGraph telemetry row; they do not change the result.
    public static func keystones(nodeIDs: [String], edges: [(String, String)],
                                 topK: Int, estate: String, now: Date) -> [Keystone]
    // Runs full Louvain (SubstrateML detectFull) at maxLevels =
    // topologyMaxLevels and resolution = topologyResolution; maxPasses is
    // the caller-supplied per-level pass budget.
    public static func constellations(nodeIDs: [String], edges: [(String, String)],
                                       maxPasses: Int, estate: String,
                                       now: Date) -> Constellation
    public static func spreadingActivation(adjacency: [[(node: Int, weight: Double)]],
                                           seed: Int, walkLength: Int, restartProb: Double,
                                           rngSeed: UInt64, k: Int) -> [Activation]

    // § 7.2 Topics.
    public static func recencyWeight(elapsedSeconds: Double, halfLifeSeconds: Double) -> Double
    public static func themeWeather(categories: [(category: String, rawCount: Double,
                                                  weightedMass: Double)]) -> [CategoryMomentum]
    public static func latentThemes(labels: [String],
                                    cooccurrence: [(labelA: String, labelB: String, weight: Double)],
                                    k: Int, seed: UInt64) -> LatentThemes

    // § 7.3 Preference.
    public static func representationBias(estate: [(label: String, mass: Double)],
                                          reference: [(label: String, mass: Double)]) -> [CategoryBias]
    // Throws MOOTx01Error.selfPairing only if a room is named the baseline sentinel,
    // and .tooManyCompetitors(count:) when records.count > maxPreferenceRooms (200);
    // cannot raise .disconnectedComparisonGraph (anchor reduction, SPEC § 7.3). Empty -> [].
    public static let maxPreferenceRooms: Int   // 200
    public static func learnedPreference(records: [(label: String, endorsements: Int,
                                                    dismissals: Int)], now: Date) throws -> [PreferenceStrength]

    // § 7.4 Prediction.
    public static func anticipate(observations: [ActionObservation], targetOutcome: UInt8,
                                  k: Int, minObservations: UInt32) -> [ActionPrediction]

    // § 7.5 Anomaly / drift.
    public static func anomalies(values: [Float], threshold: Float) -> [Anomaly]
    public static func drift(from p: [Float], to q: [Float]) -> DriftScore
    // § 7.7 Partial-recall (SPEC § 7.7).
    public static func partialRecall(anchor: Fingerprint256,
                                     rows: [(rowID: UUID, fingerprint: Fingerprint256)],
                                     matchBlocks: Set<FingerprintBlock>,
                                     differBlocks: Set<FingerprintBlock>,
                                     k: Int) -> [PartialMatch]

    // Mind overlap — differentially-private aggregate summary + cross-estate overlap.
    public static func dpSummary(fingerprints: [Fingerprint256], epsilon: Double,
                                 delta: Double, kAnonymity: Int, seed: UInt64) -> Fingerprint256
    public static func summaryOverlap(_ a: Fingerprint256, _ b: Fingerprint256) -> Double

    // § 7.5 Substrate-signal lenses (SPEC § 7.5).
    // OR-reduces a fingerprinted time window into a signature and ranks candidates
    // by ascending Hamming distance (ties: input order / stable sort).
    public static func momentSignature(fingerprints: [RowLite],
                                       candidates: [Fingerprint256]) -> MomentSignatureResult

    // Dominant spectral periods in a boolean activity series via FFT.
    public static func rhythm(buckets: [Bool], bucketDurationSeconds: Double,
                               topK: Int) -> [DominantPeriod]

    // T-matrix antecedent ranker: filters pre-folded pairs by target, sorts by count desc.
    public static func precedence(pairs: [(TemporalCausalityKey, Int64)],
                                  target: TemporalFieldCoord, k: Int) -> [AntecedentRank]

    // Shannon entropy + (optional) mutual information over raw count distributions.
    public static func complexity(countsA: [Float32], countsB: [Float32]? = nil,
                                   joint: [[Float32]]? = nil) -> ComplexityResult

    // Maps claimed confidence values through a MatrixCalibrationCurve (GLK).
    public static func calibrate(curve: MatrixCalibrationCurve,
                                 claimed: [Float]) -> [CalibratedValue]
}
```

**Rust:**

```rust
// § 7.1 Structure
pub fn keystones(node_ids: &[String], edges: &[(String, String)], top_k: usize,
                 estate: &str, ts: f64) -> Vec<Keystone>;
// Runs full Louvain (substrate_ml detect_full) at TOPOLOGY_MAX_LEVELS and
// TOPOLOGY_RESOLUTION; max_passes is the caller-supplied per-level budget.
pub fn constellations(node_ids: &[String], edges: &[(String, String)], max_passes: usize,
                      estate: &str, ts: f64) -> Constellation;
pub fn spreading_activation(adjacency: &[Vec<(usize, f64)>], seed: usize, walk_length: usize,
                            restart_prob: f64, rng_seed: u64, k: usize) -> Vec<Activation>;

// § 7.2 Topics
pub fn recency_weight(elapsed_seconds: f64, half_life_seconds: f64) -> f64;
pub fn theme_weather(categories: &[(String, f64, f64)]) -> Vec<CategoryMomentum>;
pub fn latent_themes(labels: &[String], cooccurrence: &[(String, String, f64)],
                     k: usize, seed: u64) -> LatentThemes;

// § 7.3 Preference
pub fn representation_bias(estate: &[(String, f64)], reference: &[(String, f64)]) -> Vec<CategoryBias>;
pub const MAX_PREFERENCE_ROOMS: usize;   // 200
pub fn learned_preference(records: &[(String, i64, i64)], now_epoch_secs: f64)
    -> Result<Vec<PreferenceStrength>, TournamentError>;
    // Err(TooManyCompetitors(n)) when n > MAX_PREFERENCE_ROOMS; cannot return
    // DisconnectedComparisonGraph

// § 7.4 Prediction
pub fn anticipate(observations: &[ActionObservation], target_outcome: u8,
                  k: usize, min_observations: u32) -> Vec<ActionPrediction>;

// § 7.5 Anomaly / drift
pub fn anomalies(values: &[f32], threshold: f32) -> Vec<Anomaly>;
pub fn drift(p: &[f32], q: &[f32]) -> DriftScore;
// § 7.7 Partial-recall (SPEC § 7.7)
pub fn partial_recall(anchor: Fingerprint256, rows: &[(RowId, Fingerprint256)],
                      match_blocks: &HashSet<u8>, differ_blocks: &HashSet<u8>,
                      k: usize) -> Vec<(RowId, f64)>;   // inline tuples, no PartialMatch type

// Mind overlap
pub fn dp_summary(fingerprints: &[Fingerprint256], epsilon: f64, delta: f64,
                  k_anonymity: usize, seed: u64) -> Fingerprint256;
pub fn summary_overlap(a: Fingerprint256, b: Fingerprint256) -> f64;

// § 7.5 Substrate-signal lenses (SPEC § 7.5)
pub fn moment_signature(fingerprints: &[RowLite], candidates: &[Engram]) -> MomentSignatureResult;
pub fn rhythm(buckets: &[bool], bucket_duration_seconds: f64, top_k: usize) -> Vec<DominantPeriod>;
pub fn precedence(pairs: &[(TemporalCausalityKey, i64)], target: &TemporalFieldCoord,
                  k: usize) -> Vec<AntecedentRank>;
pub fn complexity(counts_a: &[f32], counts_b: Option<&[f32]>,
                  joint: Option<&[Vec<f32>]>) -> ComplexityResult;
pub fn calibrate(curve: &MatrixCalibrationCurve, claimed: &[f32]) -> Vec<CalibratedValue>;
```

### Query-precision scoring (SPEC pure text math, no SubstrateML gate)

Discriminative re-rank signal for the precise-recall recipe: content-word
match plus a bounded distinctive-token bonus. Pure, total, deterministic.
Both ports; identical ASCII-folded tokenisation rules.

**Swift:**

```swift
extension NeuronKit {
    // Precision of candidate as an answer to query, in [0, 1]. Returns 0 when
    // either side is empty. distinctiveBonus (default 0.25) is the max additive
    // contribution of numeric / proper-noun token matches.
    public static func queryPrecision(query: String, candidate: String,
                                      distinctiveBonus: Float = 0.25) -> Float

    // True when query contains at least one distinctive token (number or
    // capitalised word). When true, the exact-token gate in moot_recall_precise
    // applies; used by RecipeTools without re-implementing tokenisation.
    public static func hasDistinctiveTokens(_ query: String) -> Bool

    // True when any candidateContents satisfies the distinctive-token
    // containment gate for query, or when query has no distinctive tokens.
    // Returns false → recall set should be suppressed as not_found.
    public static func containmentSatisfied(query: String,
                                            candidateContents: [String]) -> Bool
}
```

**Rust:**

```rust
pub const DEFAULT_DISTINCTIVE_BONUS: f32;   // 0.25
pub fn query_precision(query: &str, candidate: &str, distinctive_bonus: f32) -> f32;
pub fn has_distinctive_tokens(query: &str) -> bool;
pub fn containment_satisfied(query: &str, candidate_contents: &[&str]) -> bool;
pub fn word_tokens(s: &str) -> Vec<String>;          // shared tokeniser
pub fn distinctive_tokens(s: &str) -> BTreeSet<String>;
```

### Reduction pipeline functions (SPEC bounded re-rank discipline)

**Swift:**

```swift
extension NeuronKit {
    // Per-candidate score for signal in [0, 1]. Set-level signals (mmr, assembly)
    // return 0.5 (neutral). Total and deterministic.
    public static func reductionScore(_ signal: ReductionSignal, query: ReductionQuery,
                                      candidate: ReductionCandidate) -> Double

    // Re-rank candidates under composition against query; return top limit in
    // precision order. Never prunes pool below limit (bounded-reduce discipline).
    // Steps: weighted-sum, stable sort, optional MMR re-rank, optional assembly
    // expansion, bounded truncate.
    public static func reduce(composition: ReductionComposition, query: ReductionQuery,
                              candidates: [ReductionCandidate], limit: Int) -> [ReductionCandidate]

    // Narrow-then-hydrate reduce: body-free dense signals score the wide pool first,
    // a bounded survivor set is hydrated via the hydrate closure, then the full
    // composition scores the survivors. Equivalent to reduce when composition has
    // no dense terms (falls back to full-pool hydration) or no content terms
    // (selects body-free, hydrates top-k for output). survivorMultiple defaults to 8.
    public static func reduceLate(
        composition: ReductionComposition, query: ReductionQuery,
        candidates: [ReductionCandidate], limit: Int, survivorMultiple: Int = 8,
        hydrate: ([String]) async throws -> [String: String]
    ) async throws -> [ReductionCandidate]
}
```

**Rust:**

```rust
pub fn reduction_score(signal: ReductionSignal, query: &ReductionQuery,
                        candidate: &ReductionCandidate) -> f64;
pub fn reduce(composition: &ReductionComposition, query: &ReductionQuery,
              candidates: &[ReductionCandidate], limit: usize) -> Vec<ReductionCandidate>;
// Sync and infallible: the hydrate closure returns the map directly (the
// Swift twin is async throws).
pub fn reduce_late<F>(composition: &ReductionComposition, query: &ReductionQuery,
                      candidates: &[ReductionCandidate], limit: usize,
                      survivor_multiple: usize, hydrate: F) -> Vec<ReductionCandidate>
where F: Fn(&[String]) -> HashMap<String, String>;
```

### Analytics capabilities (not NeuronKit surfaces)

Two analytics capabilities appear in CognitionKit's `NeuronKitCapability`
enum (`associationRuleMining` and `formalConceptAnalysis`) but are NOT
NeuronKit surfaces. They are CognitionKit gate vocabulary that points
directly to SubstrateML engines (`AssociationRuleMining` and
`BoundedConceptMiner`). NeuronKit neither owns nor wraps these engines;
a recipe that declares `.associationRuleMining` or `.formalConceptAnalysis`
calls SubstrateML directly. They are listed here so readers of the
`NeuronKitCapability` enum are not confused by names absent from this
interface document.

## § 4: Errors

NeuronKit's typed errors cover the Bradley-Terry fitter, shared by
`learnedPreference` (SPEC § 7.3), and malformed UUID row IDs passed to the
Swift node-motion estate readers. NeuronKit owns its module `MOOTx01Error`
enum (fleet convention; behavioral meaning in SPEC § 6). Other operations are total
(edge inputs return empty / neutral) or forward upstream GeniusLocusKit
verb errors unchanged, with two Rust exceptions that use untyped errors:
`PerformanceHealthDuty::run_health_duty` returns
`Result<i64, Box<dyn std::error::Error>>`, and the governor's standing-signal
cycle closures (`maintenance_*_cycle`, the closures passed to
`register_default_standing_signals`) and `GovernorTopologySink` return
`Result<_, String>`.

Hybrid recall's error order differs by port (SPEC § 6, C-8). Rust
`hybrid_recall` calls the `recall` verb first and returns its error before
any preference read, so a stale or quiesced handle fails with
`EstateNotOpen` or `EstateQuiesced`. After a successful `recall`, and only
when the caller's `chest_diversity` is false, it reads the
`chest_recall_diversity` preference and returns that read's
`VerbDispatchError` unchanged: `VerbError::UnderlyingEstateFailure { verb:
"preferenceTable" }` when the estate has no preference table. Swift
`hybridRecall` reads the recall tuning and the preference before `recall`
and throws a read's error unchanged. Those reads fail only with
`estateNotOpen`, and `recall` raises the same `estateNotOpen` for the same
handle (a quiesced handle passes both reads and fails at `recall` with
`estateQuiesced`), so no Swift test distinguishes a read error from
recall's own.

**Swift:**

```swift
public enum MOOTx01Error: Error, Sendable, Equatable {
    case selfPairing(competitor: String)        // winner == loser
    case disconnectedComparisonGraph            // win graph not strongly connected => MLE not finite
    case tooManyCompetitors(count: Int)         // learnedPreference DoS bound (> 200 rooms)
    case invalidRowID(rowID: String)            // malformed UUID; rejected before estate read
}
```

**Rust:** (crate-local name; tournament cases mirror Swift's fitter cases:
documented drift, SPEC § 6, C-6. `invalidRowID` is Swift-only because Rust
has no GLK-bound node-motion reader.)
```rust
pub enum TournamentError {
    SelfPairing(String),
    DisconnectedComparisonGraph,
    TooManyCompetitors(usize),
}
```

Both ports carry the competitor bound. Rust tests it (`rust/src/bias.rs`
`#[cfg(test)]`); no Swift suite exercises `tooManyCompetitors` (test-parity
gap, checked 2026-10-14).

## § 5: Conformance test entry points

Build and test go through `make` from the repository root.

**Swift:**

```
make test-one DIR=packages/kits/NeuronKit
```

(Target `NeuronKitTests`, `packages/kits/NeuronKit/Tests/NeuronKitTests/`.
Suites: `AnomalyScanTests`, `AnticipationTests`, `AutoReindexTests`,
`BenchmarkScoringTests`, `BiasTests`, `BradleyTerryTests`,
`CalibrationLensTests`, `ComplexityLensTests`, `CompositionGridSyncTests`,
`ConstellationTests`, `ContextSynthesizerTests`, `CoRecallCountsTests`,
`DistillationLensConformanceTests`, `DistillationLensTests`,
`DreamCycleBracketTests`, `DreamingAlphaGateTests`, `DreamingBetaTests`,
`DreamingDaemonTests`, `DreamingOmegaTests`,
`DreamingThetaTests`, `DriftTests`, `EstateDreamingReaderTests`,
`EstateDreamingSinkTests`, `EstateMaintenanceReaderTests`,
`EstateMaintenanceSinkTests`, `EstateManifestPolicyStoreTests`,
`GovernorGCSweepTests`, `GovernorGraphAnalyticsTests`,
`GovernorHNSWReclaimTests`, `GovernorTopologySignatureTests`,
`GraphCentralityCapTests`, `HMMFeatureExtractorTests`, `HNSWDreamingTests`,
`HybridRecallChestDiversityTests`, `HybridRecallTests`, `KeystonesTests`,
`LatentThemesTests`, `LatticeAnchorInferenceTests`,
`LensVectorConformanceTests` (the cross-port vector harness),
`MaintenanceDaemonTests`, `MindOverlapTests`, `MMRRankDomainTests`,
`MMRRankTests`, `MomentSignatureLensTests`, `NeuronKitTelemetryTests`,
`NeuronKitTests`, `BranchBenchmarkTests`, `NodeMotionTests`,
`PartialRecallTests`, `PrecedenceLensTests`,
`PreferenceLensTests`, `QueryDateWindowTests`, `QueryPrecisionTests`,
`RecallTuningParametricTests`, `ReductionSignalsTests`, `RewardSourceTests`,
`RhythmLensTests`, `ScenarioProfileTests`, `ShadowSwapMaintenanceTests`,
`SolverBanditTests`, `SpreadingActivationTests`,
`ThemeWeatherTests`, `ThetaBaselinePersistenceTests`,
`ThetaRetrainHookTests`, `TimingDerivationTests`,
`TopologyAnalysisTests`, `TopologyProjectionTests`, `TournamentTests`;
`IntellectusTestLock.swift` is a shared test helper and `Fixtures/` holds the
shared vectors.)

GeniusLocusKit's `DreamingQueueTests.swift` covers dreaming enqueue and drain,
`TopologyChangeSignatureTests.swift` covers the composite topology signature,
and `UnifiedAuditLogIntegrationTests.swift` covers audit-chain integrity.
NeuronKit's `PreferenceLensTests.swift` holds the preference-window conformance
vector and the 200-room cap tests (`preferenceFitterAcceptsCappedRecordsUncappedThrowsTooManyCompetitors`,
`preferenceFitterRecordsCapsToMaxPreferenceRooms`); the lens-specific tests hold the structure, topic and prediction coverage.

**Rust:**

```
make test-one DIR=packages/kits/NeuronKit/rust
```

(Crate `neuron-kit`. Integration tests in
`packages/kits/NeuronKit/rust/tests/`: `composition_grid_sync.rs`,
`distillation_lens_conformance.rs`,
`dreaming_alpha_gate_tests.rs`, `dreaming_beta_tests.rs`,
`dreaming_omega_tests.rs`,
`dreaming_theta_tests.rs`, `estate_manifest_policy_store_tests.rs`,
`governor_gc_sweep_tests.rs`, `governor_graph_analytics_tests.rs`,
`governor_hardening_tests.rs`, `governor_hnsw_reclaim_tests.rs`,
`hmm_extractor_conformance.rs`, `hnsw_maintenance_seam_tests.rs`,
`hybrid_recall_chest_diversity.rs`, `hybrid_recall_preference_read.rs`
(`hybrid_recall_surfaces_preference_read_refusal`,
`hybrid_recall_skips_preference_read_when_caller_sets_chest_diversity`),
`lens_conformance.rs` (the cross-port
vector harness), `neuronkit_telemetry_tests.rs`,
`recall_tuning_composition_tests.rs`, `reduction_conformance.rs`,
`scoped_basis_cadence_tests.rs`, `theta_alpha_baseline_ordering_tests.rs`;
plus the `#[cfg(test)]` modules inside `rust/src/`. Unit tests in
`rust/tests/`: `preference_window_conformance_tests.rs`
(`preference_window_1000_trace_conformance_vector`,
`preference_fitter_accepts_capped_records_uncapped_throws_too_many_competitors`,
`preference_fitter_records_caps_to_max_preference_rooms`,
`preference_window_limit_constant_parity`). The modules without an
inline test module are `diffusion/mod.rs`, `estate_manifest_policy_store.rs`,
`governor_topology_sink.rs`, `graph_centrality.rs`,
`hnsw_graph_maintenance.rs`, `preference_producer.rs` and
`rem_cycle_table.rs`; they are covered, where at all, by the integration
tests above.)

## § 6: Examples

```swift
import NeuronKit

// 1. Lattice-anchor inference — pure, deterministic.
let anchor = NeuronKit.inferLatticeAnchor("the migratory patterns of the arctic tern")
// anchor.enrichmentStatusBits OR'd into the provenance column by the capture path.

// 2. Hybrid recall — RRF + MMR, paged. The GLK recall verb is the only B-1 boundary.
let stream = try await hybridRecall(frame, handle: handle, on: glk, now: clock.now)
for await page in stream {
    let doc = try await ContextSynthesizer.synthesize(from: page, estate: handle) // C-9: read-only
    feed(doc)                                                                     // to a foundation model
}

// 3. Bradley-Terry ranking — typed errors, deterministic CI bounds.
let scores = try bradleyTerry(outcomes: [
    PairwiseOutcome(winner: "A", loser: "B", count: 5),
    PairwiseOutcome(winner: "B", loser: "A"),
    PairwiseOutcome(winner: "A", loser: "C"),
    PairwiseOutcome(winner: "C", loser: "B"),
], now: clock.now)  // strongest first; throws if the win graph is not strongly connected.

// 4. Dreaming daemon — ALPHA writes dreamed pairs; THETA proposes (B-5).
let daemon = NeuronKit.dreamingDaemon(reader: reader, sink: sink, policyStore: store)
try await daemon.registerDreamingPolicy()
if let report = try await daemon.pump(now: clock.now, sessionID: callerSessionID) {
    // report.dreamedTunnelPairs contains pairs sent to the sink; proposalsEmitted is empty for ALPHA.
}

// 5. Reasoning lenses — pure shapes over gated math; CognitionKit derives the inputs.
//    Structure: load-bearing memories + emergent clusters over the same graph.
let spine = NeuronKit.keystones(nodeIDs: ids, edges: tunnelPairs, topK: 10)
let groups = NeuronKit.constellations(nodeIDs: ids, edges: tunnelPairs, maxPasses: 8)
//    Structure: free association from a seed (deterministic for a fixed rngSeed).
let assoc = NeuronKit.spreadingActivation(adjacency: adj, seed: 0, walkLength: 1_000,
                                          restartProb: 0.15, rngSeed: 42, k: 5)
//    Topics: which themes are heating up.
let weather = NeuronKit.themeWeather(categories: perCategoryMasses)   // hottest first
//    Preference: learned from curation (confirmations vs withdrawals).
let prefs = try NeuronKit.learnedPreference(records: perRoomCuration, now: clock.now) // strongest first
//    Prediction: which action reliably reaches the target outcome.
let plan = NeuronKit.anticipate(observations: events, targetOutcome: 1, k: 3, minObservations: 5)
```

---

## § 7: Swift/Rust Concordance

This is the authoritative one-row-per-concept parity table; every top-level
public declaration in `Sources/NeuronKit/**` (Swift `public
struct|enum|protocol|class|actor|typealias`) and `rust/src/**` (Rust
top-level `pub struct|enum|trait|type`) is anchored to a row here. Anchors
are `file:line` of the declaration, paths relative to
`packages/kits/NeuronKit/`, checked against the code on 2026-10-14. Rows
whose Status names a port asymmetry or a BUG record a real difference
between the ports or between this document and the code.
Cross-port behavioral parity for the pure engines and every § 7 lens is
proved by the shared deterministic vector harness (Swift
`LensVectorConformanceTests` and Rust `lens_conformance`) replaying the
same JSON fixtures: plus the per-concept domain suites named below.
The sub-tables that follow the main table record specific cross-port
shape deltas.

### Concordance table

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Test/vector binding | Status |
|---|---|---|---|---|---|---|
| Module namespace | `NeuronKit` (enum) `Sources/NeuronKit/NeuronKit.swift:22` | `neuron_kit` crate free items (`VERSION` `rust/src/lib.rs:178`) | `public` / `pub` | Swift roll-up enum carries `version` + extensions; Rust has no namespace type (free `VERSION` const + free fns): sanctioned idiom | `NeuronKitTests.swift` ; `lib.rs` tests | Confirmed |
| Logging subsystem | `NeuronKitLogging` (enum) `Sources/NeuronKit/NeuronKitLogging.swift:7` | n/a | `public` / n/a | Swift-only: OSLog subsystem holder (Apple logging); Rust has no OSLog | none found | Confirmed (Swift-only, platform) |
| Linguistic pipeline mode | `LinguisticPipelineMode` `Sources/NeuronKit/NeuronKit.swift:146` | `LinguisticPipelineMode` `rust/src/lattice_anchor.rs:55` | `public` / `pub` | identical (kebab serde; Rust always `DeterministicReference`) | `LatticeAnchorInferenceTests.swift` ; `lattice_anchor.rs` tests | Confirmed |
| Lattice-anchor result | `LatticeAnchorInference` `Sources/NeuronKit/LatticeAnchorInference.swift:20` | `LatticeAnchorInference` `rust/src/lattice_anchor.rs:19` | `public` / `pub` | identical (snake/camel field idiom) | `LatticeAnchorInferenceTests.swift` ; `lattice_anchor.rs` tests | Confirmed |
| Anchor confidence band | `AnchorConfidence` `Sources/NeuronKit/LatticeAnchorInference.swift:69` | `AnchorConfidence` `rust/src/lattice_anchor.rs:74` | `public` / `pub` | identical `u8`-raw enum | `LatticeAnchorInferenceTests.swift` | Confirmed |
| Enrichment status | `EnrichmentStatus` `Sources/NeuronKit/LatticeAnchorInference.swift:79` | `EnrichmentStatus` `rust/src/lattice_anchor.rs:92` | `public` / `pub` | identical `u8`-raw enum | `LatticeAnchorInferenceTests.swift` | Confirmed |
| Hybrid recall entry | `hybridRecall` `Sources/NeuronKit/HybridRecall.swift:78` | `hybrid_recall` `rust/src/hybrid_recall.rs:68` | `public` / `pub fn` | Swift async stream over GLK with optional `scoredLane`; Rust sync paged `Vec` over `EstateCoordinator`; both take cue terms | `HybridRecallTests.swift` ; `hybrid_recall.rs` tests; `hybrid_recall_preference_read.rs` (preference-read error forwarded; read skipped when the caller sets chest diversity), no Swift twin: Swift forwards its read errors too, but they fail only with `estateNotOpen`, which its `recall` raises for the same handle, so no Swift test distinguishes the forwarded read error | Confirmed |
| Scored recall lane | `ScoredLane` `Sources/NeuronKit/ScoredLane.swift:18` | n/a | `public` / n/a | Swift-only parameter type of `hybridRecall(scoredLane:)`; the Rust `hybrid_recall` has no scored-lane parameter | none found | Port asymmetry (Swift-only parameter); **BUG K-155** (the Rust recall route does not run NeuronKit `hybrid_recall`; Rust grounded synthesis calls GLK recall directly) |
| Recall fusion tuning | `RecallFrameTuning` `Sources/NeuronKit/RecallFrameTuning.swift:21` | `RecallFrameTuning` `rust/src/hybrid_recall/recall_frame_tuning.rs:11` | `public` / `pub` | identical (Swift `Int`/`Float`, Rust `i32`/`f32` idiom) | `HybridRecallTests.swift` ; `hybrid_recall.rs` tests | Confirmed |
| Drawer row alias | `Drawer` typealias `Sources/NeuronKit/Drawer.swift:17` | `DrawerRow` `rust/src/hybrid_recall/drawer_row.rs:14` | `public` / `pub` | Swift aliases `LocusKit.Drawer` (the stored type); Rust `DrawerRow` is a flat `{id, content}` projection the rerank operates on | `HybridRecallTests.swift` ; `hybrid_recall.rs` rerank tests | Confirmed |
| Recall page / stream | `RecallStream` (+ nested `Page`) `Sources/NeuronKit/RecallStream.swift:18` | `RecallPage` `rust/src/hybrid_recall/recall_page.rs:14` | `public` / `pub` | Swift `AsyncSequence` of `Page`; Rust sync `Vec<RecallPage>` (no async runtime: sanctioned, cf. policy-store seam) | `HybridRecallTests.swift` ; `hybrid_recall.rs` paging tests | Confirmed |
| Recall row span hit | `RecallStream.Page.spanHit(for:)` `Sources/NeuronKit/RecallStream.swift:45` | n/a | `public` / n/a | Swift-only: set from the scored lane's `RecallHit.spanHit` by drawer id; Rust `hybrid_recall` has no scored lane | `HybridRecallSpanHitTests.swift` | Port asymmetry (Swift-only, follows the scored lane; K-155) |
| Shingle similarity | `NeuronKit.shingleSimilarity` `Sources/NeuronKit/NeuronKit+ShingleSimilarity.swift:16` | `shingle_similarity` `rust/src/hybrid_recall/shingle_similarity.rs:13` | `public` / `pub fn` | identical 3-char lowercase shingle Jaccard | `LensVectorConformanceTests.swift` ; `lens_conformance.rs` | Confirmed |
| Standalone MMR | `mmrRank` `Sources/NeuronKit/MMRRank.swift:58` | `mmr_rank` `rust/src/mmr_rank.rs:120` / `mmr_select` `rust/src/mmr_rank.rs:56` | `public` / `pub fn` | Swift ranks `Drawer`s through a caller fingerprint closure; Rust ranks `Engram`s directly (`mmr_select` returns indices) | `MMRRankTests.swift`/`MMRRankDomainTests.swift`/`LensVectorConformanceTests.swift` ; `lens_conformance.rs` | Confirmed |
| Context document | `ContextDocument` `Sources/NeuronKit/ContextSynthesizer.swift:21` | `ContextDocument` `rust/src/context_synthesizer.rs:14` | `public` / `pub` | identical fields | `ContextSynthesizerTests.swift` ; `context_synthesizer.rs` tests | Confirmed |
| Context synthesizer | `ContextSynthesizer` (enum) `Sources/NeuronKit/ContextSynthesizer.swift:72` | free fn `synthesize` `rust/src/context_synthesizer.rs:65` | `public` / `pub` | Swift caseless-enum namespace `async` taking `EstateHandle`; Rust free `synthesize` takes explicit `&[DrawerRowMeta]`: sanctioned | `ContextSynthesizerTests.swift` ; `context_synthesizer.rs` tests | Confirmed |
| Synthesis row metadata | (inline `Drawer` fields, Swift) | `DrawerRowMeta` `rust/src/context_synthesizer.rs:27` | n/a / `pub` | Swift reads metadata off `Drawer`; Rust needs an explicit per-row meta struct because `DrawerRow` is a flat projection | `context_synthesizer.rs` tests | Confirmed |
| Scenario profile | `ScenarioProfile` `Sources/NeuronKit/ScenarioProfile.swift:24` | `ScenarioProfile` `rust/src/scenario_profile.rs:34` | `public` / `pub` | identical (UUID→String, `[String:_]`→`BTreeMap` idiom; caller-supplied date: Swift `Date`, Rust ISO8601 `String`); profile identity is caller-supplied in both ports (Swift init requires `profileID`); `tournamentReport`/`tournament_report` is runtime-only: excluded from JSON via CodingKeys (Swift) / `#[serde(skip)]` (Rust) and from equality | `ScenarioProfileTests.swift` ; `scenario_profile.rs` tests | Confirmed |
| Pairwise outcome | `PairwiseOutcome` `Sources/NeuronKit/Tournament/PairwiseOutcome.swift:36` | `PairwiseOutcome` `rust/src/tournament.rs:38` | `public` / `pub` | identical (`Int`/`i64` count idiom) | `BradleyTerryTests.swift` ; `tournament.rs` tests | Confirmed |
| Bradley-Terry score | `BradleyTerryScore` `Sources/NeuronKit/Tournament/BradleyTerryScore.swift:45` | `BradleyTerryScore` `rust/src/tournament.rs:68` | `public` / `pub` | identical | `BradleyTerryTests.swift` ; `tournament.rs` tests | Confirmed |
| Bradley-Terry fitter | `bradleyTerry` `Sources/NeuronKit/Tournament/BradleyTerry.swift:107` | `bradley_terry` `rust/src/tournament.rs:95` | `public` / `pub fn` | identical math; Swift throws, Rust returns `Result` | `BradleyTerryTests.swift` ; `tournament.rs` tests | Confirmed |
| Module / fitter errors | `MOOTx01Error` `Sources/NeuronKit/Tournament/BradleyTerry.swift:35` | `TournamentError` `rust/src/tournament.rs:77` | `public` / `pub` | sanctioned fitter name drift (SPEC § 6, C-6): `selfPairing`, `disconnectedComparisonGraph`, `tooManyCompetitors` mirror; Swift additionally has `invalidRowID(rowID:)` for its GLK-bound node-motion readers, which Rust does not expose | `BradleyTerryTests.swift`/`NodeMotionEstateTests.swift` ; `tournament.rs` + `bias.rs` tests (no Swift test of `tooManyCompetitors`) | Fitter parity (test-parity gap); Swift-only row-ID validation |
| Benchmark report | `BenchmarkReport` `Sources/NeuronKit/BenchmarkAlgorithm.swift:19` | `BenchmarkReport` `rust/src/benchmark_live.rs:26` | `public` / `pub` | identical scored fields; Swift `branchID: BranchID` + `evaluatedAt: Date`, Rust `branch_id: String` + `evaluated_at: i64` | `BranchBenchmarkTests.swift` ; `benchmark_live.rs` tests | Confirmed |
| Benchmark run | `NeuronKit.benchmark` `Sources/NeuronKit/BenchmarkAlgorithm.swift:100` | `benchmark` `rust/src/benchmark_live.rs:53` (crate root `benchmark_branch`) | `public` / `pub fn` | Swift async over `any BranchHandle` + `ExternalCorpus`; Rust sync over `EstateBranch` + expected ids | `BranchBenchmarkTests.swift` ; `benchmark_live.rs` tests | Confirmed |
| Benchmark scoring core | `BenchmarkScoring` `Sources/NeuronKit/BenchmarkScoring.swift:19` (enum, nested `Score`) | `BenchmarkScore` `rust/src/benchmark_scoring.rs:16` + free `score` `rust/src/benchmark_scoring.rs:43` | `public` / `pub` | Swift nested `BenchmarkScoring.Score` / Rust flat `BenchmarkScore`; pure scoring fn shared, fixture-gated | `BenchmarkScoringTests.swift` ; `benchmark_scoring.rs` tests | Confirmed |
| Disqualification reason | `DisqualificationReason` `Sources/NeuronKit/Tournament.swift:33` | `DisqualificationReason` `rust/src/tournament_live.rs:24` | `public` / `pub` | identical | `TournamentTests.swift` ; `tournament_live.rs` tests | Confirmed |
| Branch score | `BranchScore` `Sources/NeuronKit/Tournament.swift:53` | `BranchScore` `rust/src/tournament_live.rs:32` | `public` / `pub` | identical except the branch: Swift `branch: any BranchHandle`, Rust `branch_id: String` | `TournamentTests.swift` ; `tournament_live.rs` tests | Confirmed |
| Disqualified branch | `DisqualifiedBranch` `Sources/NeuronKit/Tournament.swift:92` | `DisqualifiedBranch` `rust/src/tournament_live.rs:41` | `public` / `pub` | identical (same handle / id-string note) | `TournamentTests.swift` ; `tournament_live.rs` tests | Confirmed |
| Tournament report | `TournamentReport` `Sources/NeuronKit/Tournament.swift:124` | `TournamentReport` `rust/src/tournament_live.rs:51` | `public` / `pub` | same ranking fields; Swift adds `interval: DateInterval`, Rust has `evaluated_at: i64` only | `TournamentTests.swift` ; `tournament_live.rs` tests | Confirmed |
| Tournament run | `NeuronKit.runTournament` `Sources/NeuronKit/Tournament.swift:206` | `run_tournament` `rust/src/tournament_live.rs:109` + pure `rank_tournament` `rust/src/tournament_live.rs:63` | `public` / `pub fn` | Swift async over handles; Rust sync over `EstateBranch`, with the gate-and-rank step exposed as `rank_tournament` | `TournamentTests.swift` ; `tournament_live.rs` tests | Confirmed |
| Branch operations | `deriveBranch` `Sources/NeuronKit/BranchOps.swift:25` / `promoteBranch` `Sources/NeuronKit/BranchOps.swift:37` / `mergeDrawers` `Sources/NeuronKit/BranchOps.swift:53` | `derive_branch` `rust/src/branch_ops.rs:23` / `promote_branch` `rust/src/branch_ops.rs:44` / `merge_drawers` `rust/src/branch_ops.rs:66` | `public` / `pub` | Both ports forward to the GLK COW verbs. Swift is async over `any BranchHandle`; all three take required trailing `now: Date`, forwarded unchanged. Rust is sync over `EstateCoordinator` and `BranchId` and forwards `now: i64` in epoch milliseconds. Swift `promoteBranch` returns Void (BUG K-426), Rust `promote_branch` returns the count, and `mergeDrawers` returns `MergeReport`. Both ports propagate GLK errors unchanged. GLK's `GLK_COW_01_BranchTests.swift` and `rust/src/branches.rs` tests cover derivation, lineage depth, promote-to-won and merging requested drawers. Swift's `GLK_COW_02_DisqualifyTests.swift` tests refusal to promote a `.discarded` branch; Rust's `br6_discard_and_not_tracked_guard` tests refusal to promote an untracked branch. Promotion of a `.won` branch and merging a terminal or untracked branch have no test in NeuronKit or GLK in either port. Swift untracked promotion also has no test in NeuronKit or GeniusLocusKit. NeuronKit's `BranchBenchmarkTests.swift` keeps the derive now-stamp and scripted benchmark tests; `rust/tests/branch_ops_tests.rs` keeps only the derive, promote and merge now-stamp tests. Swift `deriveBranchStampsSnapshotRowsWithGivenNow` twins Rust `derive_branch_stamps_snapshot_rows_with_given_now`; Rust promote and merge stored-time tests have no Swift twins yet. Source paths for all three stored-row clocks are in the branch section. | `BranchBenchmarkTests.swift` ; `rust/tests/branch_ops_tests.rs` | Port asymmetry (promote return value); **BUG K-426**; K-811 not declared closed; K-425 closed at the NeuronKit-to-GLK boundary; K-286 closed |
| Keystone (structure) | `Keystone` `Sources/NeuronKit/Lenses/Keystones.swift:9` | `Keystone` `rust/src/keystones.rs:14` | `public` / `pub` | identical | `KeystonesTests.swift` ; `lens_conformance.rs` + `keystones.rs` | Confirmed |
| Keystones lens | `NeuronKit.keystones` `Sources/NeuronKit/Lenses/Keystones.swift:29` | `keystones` `rust/src/keystones.rs:28` | `public` / `pub fn` | identical; both take `estate` + time (`now: Date` / `ts: f64`) for the telemetry row | `KeystonesTests.swift` ; `lens_conformance.rs` | Confirmed |
| Constellation (structure) | `Constellation` `Sources/NeuronKit/Lenses/Constellation.swift:10` | `Constellation` `rust/src/constellation.rs:19` | `public` / `pub` | identical | `ConstellationTests.swift` ; `lens_conformance.rs` + `constellation.rs` | Confirmed |
| Constellations lens | `NeuronKit.constellations` `Sources/NeuronKit/Lenses/Constellation.swift:31` | `constellations` `rust/src/constellation.rs:34` | `public` / `pub fn` | identical; both take `estate` + time | `ConstellationTests.swift` ; `lens_conformance.rs` | Confirmed |
| Activation (structure) | `Activation` `Sources/NeuronKit/Lenses/SpreadingActivation.swift:12` | `Activation` `rust/src/spreading_activation.rs:14` | `public` / `pub` | identical (`Int`/`usize` node idiom) | `SpreadingActivationTests.swift` ; `lens_conformance.rs` + `spreading_activation.rs` | Confirmed |
| Structure adjacency builder | `StructureGraph` (internal enum) `Sources/NeuronKit/Lenses/StructureGraph.swift:9` | `structure_graph::build` `rust/src/structure_graph.rs:14` | internal / `pub fn` | Swift keeps the builder internal; Rust exposes `pub fn build` in a `pub mod` | `KeystonesTests.swift`/`ConstellationTests.swift` ; `structure_graph.rs` tests | Port asymmetry (visibility; **BUG K-287**) |
| Category momentum (topic) | `CategoryMomentum` `Sources/NeuronKit/Lenses/ThemeWeather.swift:12` | `CategoryMomentum` `rust/src/theme_weather.rs:11` | `public` / `pub` | identical | `ThemeWeatherTests.swift` ; `lens_conformance.rs` + `theme_weather.rs` | Confirmed |
| Theme loading (topic) | `ThemeLoading` `Sources/NeuronKit/Lenses/LatentThemes.swift:17` | `ThemeLoading` `rust/src/latent_themes.rs:19` | `public` / `pub` | identical (`Int`/`usize` index idiom) | `LatentThemesTests.swift` ; `lens_conformance.rs` + `latent_themes.rs` | Confirmed |
| Latent themes (topic) | `LatentThemes` `Sources/NeuronKit/Lenses/LatentThemes.swift:29` | `LatentThemes` `rust/src/latent_themes.rs:27` | `public` / `pub` | identical | `LatentThemesTests.swift` ; `lens_conformance.rs` + `latent_themes.rs` | Confirmed |
| Category bias (pref) | `CategoryBias` `Sources/NeuronKit/Lenses/CategoryBias.swift:9` | `CategoryBias` `rust/src/bias/category_bias.rs:8` | `public` / `pub` | identical | `BiasTests.swift` ; `lens_conformance.rs` + `bias.rs` | Confirmed |
| Preference strength (pref) | `PreferenceStrength` `Sources/NeuronKit/Lenses/PreferenceStrength.swift:10` | `PreferenceStrength` `rust/src/bias/preference_strength.rs:8` | `public` / `pub` | identical (`Int`/`i64` count idiom) | `BiasTests.swift`/`PreferenceLensTests.swift` (window vector) ; `lens_conformance.rs` + `bias.rs` | Confirmed |
| Learned preference lens | `NeuronKit.learnedPreference` `Sources/NeuronKit/Lenses/NeuronKit+LearnedPreference.swift:32` | `learned_preference` `rust/src/bias/learned_preference.rs:26` | `public` / `pub fn` | identical, including the 200-room `tooManyCompetitors` bound | `BiasTests.swift`/`PreferenceLensTests.swift` (window vector) ; `bias.rs` tests | Confirmed |
| Action observation (pred) | `ActionObservation` `Sources/NeuronKit/Lenses/Anticipation.swift:13` | `ActionObservation` `rust/src/anticipation.rs:14` | `public` / `pub` | identical | `AnticipationTests.swift` ; `lens_conformance.rs` + `anticipation.rs` | Confirmed |
| Action prediction (pred) | `ActionPrediction` `Sources/NeuronKit/Lenses/Anticipation.swift:26` | `ActionPrediction` `rust/src/anticipation.rs:23` | `public` / `pub` | identical | `AnticipationTests.swift` ; `lens_conformance.rs` + `anticipation.rs` | Confirmed |
| Anomaly (scan lens) | `Anomaly` `Sources/NeuronKit/Lenses/AnomalyScan.swift:15` | `Anomaly` `rust/src/anomaly_scan.rs:17` | `public` / `pub` | identical | `AnomalyScanTests.swift` ; `anomaly_scan.rs` tests | Confirmed |
| Drift score (lens) | `DriftScore` `Sources/NeuronKit/Lenses/Drift.swift:15` | `DriftScore` `rust/src/drift.rs:17` | `public` / `pub` | identical (JS + KL divergence) | `DriftTests.swift` ; `drift.rs` tests | Confirmed |
| Fingerprint block | `FingerprintBlock` `Sources/NeuronKit/Lenses/PartialRecall.swift:24` | `FingerprintBlock` `rust/src/partial_recall.rs:41` | `public` / `pub` | Swift `Int`-raw enum + `Set<FingerprintBlock>`; Rust enum + `as_block_index()->u8` with `HashSet<u8>`: API shape differs, semantics identical (see FingerprintBlock sub-table) | `PartialRecallTests.swift`/`MindOverlapTests.swift` ; `lens_conformance.rs` partial_recall | Confirmed |
| Partial-recall match | `PartialMatch` `Sources/NeuronKit/Lenses/PartialRecall.swift:42` | (inline tuple return of `partial_recall`) `rust/src/partial_recall.rs:70` | `public` / `pub fn` | Swift wraps `(rowID, score)` in a `PartialMatch` struct; Rust `partial_recall` returns the ranked matches inline: sanctioned shape idiom, behavior is vector-bound | `PartialRecallTests.swift` ; `lens_conformance.rs` partial_recall cases | Confirmed |
| Mind overlap (function-only lens) | `dpSummary` `Sources/NeuronKit/Lenses/MindOverlap.swift:21` / `summaryOverlap` `Sources/NeuronKit/Lenses/MindOverlap.swift:46` | `dp_summary` `rust/src/mind_overlap.rs:24` / `summary_overlap` `rust/src/mind_overlap.rs:46` | `public` / `pub fn` | function-only lens, no result type (returns `Fingerprint256` / `Double`); identical math | `MindOverlapTests.swift` ; `lens_conformance.rs` mind_overlap cases | Confirmed |
| Moment-signature result | `MomentSignatureResult` `Sources/NeuronKit/Lenses/MomentSignature.swift:27` | `MomentSignatureResult` `rust/src/moment_signature.rs:26` | `public` / `pub` | same two fields: `signature: Fingerprint256` / `Engram` (same 256-bit type), `ranking: [WindowRank]` / `Vec<WindowRank>` | `MomentSignatureLensTests.swift` ; `moment_signature.rs` tests | Confirmed |
| Window rank | `WindowRank` `Sources/NeuronKit/Lenses/MomentSignature.swift:14` | `WindowRank` `rust/src/moment_signature.rs:17` | `public` / `pub` | same two fields: `candidate: Fingerprint256` / `Engram`, `hammingDistance: Int` / `hamming_distance: u32` | `MomentSignatureLensTests.swift` ; `moment_signature.rs` tests | Confirmed |
| Dominant period | `DominantPeriod` `Sources/NeuronKit/Lenses/Rhythm.swift:19` | `DominantPeriod` `rust/src/rhythm.rs:16` | `public` / `pub` | same two fields: `periodSeconds: Double` / `period_seconds: f64`, `relativeMagnitude: Double` / `relative_magnitude: f64` | `RhythmLensTests.swift` ; `rhythm.rs` tests | Confirmed |
| Complexity result | `ComplexityResult` `Sources/NeuronKit/Lenses/Complexity.swift:13` | `ComplexityResult` `rust/src/complexity.rs:17` | `public` / `pub` | same three fields: `entropyA: Float32` / `entropy_a: f32`, `entropyB: Float32?` / `entropy_b: Option<f32>`, `mutualInformation: Float32?` / `mutual_information: Option<f32>` | `ComplexityLensTests.swift` ; `complexity.rs` tests | Confirmed |
| Calibrated value | `CalibratedValue` `Sources/NeuronKit/Lenses/Calibration.swift:17` | `CalibratedValue` `rust/src/calibration_lens.rs:19` | `public` / `pub` | same three fields: `claimed: Float` / `f32`, `calibrated: Float` / `f32`, `isCalibrated: Bool` / `is_calibrated: bool` | `CalibrationLensTests.swift` ; `calibration_lens.rs` tests | Confirmed |
| Antecedent rank | `AntecedentRank` `Sources/NeuronKit/Lenses/Precedence.swift:14` | `AntecedentRank` `rust/src/precedence.rs:17` | `public` / `pub` | identical 3-field struct: `source: TemporalFieldCoord`, `lagBucket: Int` / `lag_bucket: i32`, `count: Int64` / `i64` | `PrecedenceLensTests.swift` ; `precedence.rs` tests | Confirmed |
| Distillation lens result | `DistillationLensResult` `Sources/NeuronKit/Lenses/Distillation.swift:21` | `DistillationLensResult` `rust/src/distillation.rs:28` | `public` / `pub` | identical (see § Distillation lens) | `DistillationLensTests.swift`/`DistillationLensConformanceTests.swift` ; `distillation_lens_conformance.rs` | Confirmed |
| Injection depth | `InjectionDepth` `Sources/NeuronKit/Lenses/Distillation.swift:48` | `InjectionDepth` `rust/src/distillation.rs:55` | `public` / `pub` | identical three cases | `DistillationLensTests.swift` ; `distillation_lens_conformance.rs` | Confirmed |
| HMM feature extractor | `NeuronKit.hmmFeatureExtractor` `Sources/NeuronKit/Lenses/HMMFeatureExtractor.swift:105` | `hmm_feature_extractor` `rust/src/hmm_feature_extractor.rs:89` | `public` / `pub fn` | byte-identical extraction; Swift static closure, Rust fn returning a fn pointer | `HMMFeatureExtractorTests.swift` ; `hmm_extractor_conformance.rs` | Confirmed |
| Topology analysis | `NeuronKit.graphTopology` `Sources/NeuronKit/Lenses/TopologyAnalysis.swift:298` | `graph_topology` `rust/src/topology_analysis.rs:230` | `public` / `pub fn` | identical assembly (§ 9); Swift `now: Date`, Rust `ts: f64` | `TopologyAnalysisTests.swift` ; `topology_analysis.rs` tests | Confirmed |
| Topology input / output descriptors | `TopologyDrawerInput` `Sources/NeuronKit/Lenses/TopologyAnalysis.swift:34`, `GraphTopology` `Sources/NeuronKit/Lenses/TopologyAnalysis.swift:225` | `TopologyDrawerInput` `rust/src/topology_analysis.rs:54`, `GraphTopology` `rust/src/topology_analysis.rs:171` | `public` / `pub` | see § 9 tables (dates as `Date` / epoch `i64`) | `TopologyAnalysisTests.swift` ; `topology_analysis.rs` tests | Confirmed |
| Topology projection | `TopologyProjector` (internal) `Sources/NeuronKit/Lenses/TopologyProjection.swift:55` | `topology_projection` (private module) `rust/src/lib.rs:83` | internal / private | not public in either port | `TopologyProjectionTests.swift` ; `topology_projection.rs` tests | Confirmed (internal) |
| Query date window | `QueryDateWindow` `Sources/NeuronKit/Reduction/QueryDateWindow.swift:22` / `parseQueryDateExpression` `Sources/NeuronKit/Reduction/QueryDateWindow.swift:106` | `QueryDateWindow` `rust/src/query_date_window.rs:9` / `parse_query_date_expression` `rust/src/query_date_window.rs:86` | `public` / `pub` | identical; Rust also exposes `shift_iso_day` (internal in Swift) | `QueryDateWindowTests.swift` ; `query_date_window.rs` tests | Confirmed |
| Timing derivation | `TimingDerivation` `Sources/NeuronKit/Timing/TimingDerivation.swift:63` / `deriveTimings` `Sources/NeuronKit/Timing/TimingDerivation.swift:105` | `TimingDerivation` `rust/src/timing_derivation.rs:56` / `derive_timings` `rust/src/timing_derivation.rs:79` | `public` / `pub` | identical pure fold over audit events | `TimingDerivationTests.swift` ; `timing_derivation.rs` tests | Confirmed |
| Timing audit event | `TimingAuditEvent` `Sources/NeuronKit/Timing/TimingDerivation.swift:43` | `TimingAuditEvent` `rust/src/timing_derivation.rs:40` | `public` / `pub` | identical | `TimingDerivationTests.swift` ; `timing_derivation.rs` tests | Confirmed |
| Dreaming policy | `DreamingPolicy` `Sources/NeuronKit/Dreaming/DreamingPolicy.swift:27` | `DreamingPolicy` `rust/src/dreaming_cycle/dreaming_policy.rs:9` | `public` / `pub` | identical, including `eventObservationThreshold` and `betaPruneWindowSeconds` (see field-completeness sub-table) | `DreamingDaemonTests.swift` ; `dreaming_cycle.rs` tests | Confirmed |
| REM-ALPHA reward window | `DreamingPolicy.remAlphaRewardWindowSince(now:)` `Sources/NeuronKit/Dreaming/DreamingPolicy+RemAlphaRewardWindow.swift` | `rem_alpha_reward_window_since` `rust/src/dreaming_cycle/rem_alpha_reward_window_since.rs` | `public` / `pub fn` | identical: the millisecond form over 1000; Swift `Date`, Rust epoch seconds `f64`; the Swift daemon and the Rust governor call it | `DreamingPolicyRemAlphaRewardWindowTests.swift` ; `rem_alpha_reward_window_tests.rs` | Owed (SPEC § 12.5 Status) |
| REM-ALPHA reward window (ms) | `DreamingPolicy.remAlphaRewardWindowSinceMs(now:)`, `remAlphaRewardWindowSinceMs(nowEpochMs:)` | `rem_alpha_reward_window_since_ms`, `rem_alpha_reward_window_since_epoch_ms` | `public` / `pub fn` | identical: epoch-ms form is `now_ms - tick`, saturating, no zero clamp; the instant form converts through SubstrateTypes `EpochMillis.from` / `epoch_millis_from_secs` (round to nearest, NaN gives 0); Swift `Date` / `Int64` in, Rust `f64` seconds / `i64` ms in, `Int64` / `i64` out; AriaMcpKit's REM-ALPHA window is the intended caller | `DreamingPolicyRemAlphaRewardWindowTests.swift` ; `rem_alpha_reward_window_tests.rs` | Owed (SPEC § 12.5 Status) |
| Dreaming daemon state | `DreamingDaemonState` `Sources/NeuronKit/Dreaming/DreamingDaemonState.swift:26` | `DreamingDaemonState` `rust/src/dreaming_cycle/dreaming_daemon_state.rs:12` | `public` / `pub` | same fields and meaning; Swift `Date` fields (`lastTickAt`, `lastThetaRunAt`…) map to Rust `*_epoch_secs`; `coRecallCounts: [String: Int]` / `co_recall_counts: BTreeMap<String, u64>`; `lastCoRecalledAt: [String: Date]` / `last_co_recalled_epoch_secs: BTreeMap<String, f64>`; each port's JSON uses its own field names and time encoding, so a state saved by one port does not load in the other | `EstateManifestPolicyStoreTests.swift`/`CoRecallCountsTests.swift` ; `estate_manifest_policy_store_tests.rs` | Confirmed |
| Dreaming policy store | `DreamingPolicyStore` `Sources/NeuronKit/Dreaming/DreamingPolicyStore.swift:17` | `DreamingPolicyStore` `rust/src/dreaming_cycle/dreaming_policy_store.rs:17` | `public` / `pub` | Swift `async` protocol / Rust sync trait (no async runtime: sanctioned, policy-store seam) | `DreamingDaemonTests.swift` ; `dreaming_cycle.rs` tests | Confirmed |
| Dreaming policy load error | none (the Swift read throws GLK's error itself) | `DreamingPolicyLoadError` `rust/src/dreaming_cycle/dreaming_policy_load_error.rs:10` | `pub` | Rust-only: Swift's `throws` carries the same split; `CoordinatorPoisoned` has no Swift twin | `estate_manifest_policy_store_tests.rs` ; `dreaming_cycle.rs` tests | Confirmed |
| In-memory dreaming store | `InMemoryDreamingPolicyStore` (actor) `Sources/NeuronKit/Dreaming/InMemoryDreamingPolicyStore.swift:16` | `InMemoryDreamingPolicyStore` (struct) `rust/src/dreaming_cycle/in_memory_dreaming_policy_store.rs:15` | `public` / `pub` | Swift actor / Rust struct (sync: sanctioned, policy-store seam) | `DreamingDaemonTests.swift` ; `dreaming_cycle.rs` tests | Confirmed |
| Manifest dreaming store | `EstateManifestDreamingPolicyStore` `Sources/NeuronKit/EstateManifestPolicyStore.swift:63` | `EstateManifestDreamingPolicyStore<C: CoordinatorAccess>` `rust/src/estate_manifest_policy_store/estate_manifest_dreaming_policy_store.rs:25` | `public` / `pub` | identical manifest keys (`neuronkit.dreaming.*`) | `EstateManifestPolicyStoreTests.swift` ; `estate_manifest_policy_store_tests.rs` | Confirmed |
| Dreaming trigger mode | `DreamingTriggerMode` `Sources/NeuronKit/Dreaming/DreamingTriggerMode.swift:54` | `DreamingTriggerMode` `rust/src/solver_bandit.rs:47` | `public` / `pub` | identical three live modes (timer, event, hybrid) | `DreamingDaemonTests.swift`/`SolverBanditTests.swift` ; `dreaming_alpha_gate_tests.rs` | Confirmed |
| Solver bandit | `SolverBandit` `Sources/NeuronKit/SolverBandit.swift:39` | `SolverBandit` `rust/src/solver_bandit.rs:64` | `public` / `pub` | `arms: [Arm]` / `Vec<Arm>` over the trigger modes; each `Arm` carries `{mode, alpha, beta}`; Thompson-Sampling `select(seed:)` / `select(seed)` and `observe` | `SolverBanditTests.swift` ; `solver_bandit.rs` tests | Confirmed |
| Bandit arm | `SolverBandit.Arm` (nested) `Sources/NeuronKit/SolverBandit.swift:45` | `Arm` `rust/src/solver_bandit/arm.rs:14` | `public` / `pub` | identical `{mode, alpha, beta}`; Swift nested X.Y / Rust flat | `SolverBanditTests.swift` ; `solver_bandit.rs` tests | Confirmed |
| REM cycle kind | `RemCycleKind` `Sources/NeuronKit/Dreaming/RemCycleTable.swift:26` | `RemCycleKind` `rust/src/rem_cycle_table.rs:19` | `public` / `pub` | identical four cases | `DreamingThetaTests.swift` ; `dreaming_theta_tests.rs`/`dreaming_beta_tests.rs` | Confirmed |
| REM cycle table | `RemCycleEntry` `Sources/NeuronKit/Dreaming/RemCycleTable.swift:51` / `remCycleTable` `Sources/NeuronKit/Dreaming/RemCycleTable.swift:70` | `RemCycleEntry` `rust/src/rem_cycle_table.rs:41` / `rem_cycle_table()` `rust/src/rem_cycle_table.rs:58` | `public` / `pub` | identical cadences; Swift global `let`, Rust fn returning an array | `DreamingThetaTests.swift` ; `dreaming_theta_tests.rs` | Confirmed |
| Reward source kind | `RewardSourceKind` `Sources/NeuronKit/Dreaming/RewardSource.swift:34` | `RewardSourceKind` `rust/src/dreaming_cycle/reward_source_kind.rs:11` | `public` / `pub` | identical (PascalCase cases; see reward-source sub-table) | `RewardSourceTests.swift` ; `dreaming_cycle.rs` tests | Confirmed |
| Reward source | `RewardSource` `Sources/NeuronKit/Dreaming/RewardSource.swift:51` | `RewardSource` `rust/src/dreaming_cycle/reward_source.rs:12` | `public` / `pub` | Swift protocol / Rust trait; both carry the `kind()` accessor | `RewardSourceTests.swift` ; `dreaming_cycle.rs` tests | Confirmed |
| Recall-trace reward source | `RecallTraceRewardSource` `Sources/NeuronKit/Dreaming/RewardSource.swift:67` | `RecallTraceRewardSource` `rust/src/dreaming_cycle/recall_trace_reward_source.rs:8` | `public` / `pub` | identical (`used→1.0` else `0.0`) | `RewardSourceTests.swift` ; `dreaming_cycle.rs` tests | Confirmed |
| Explicit diary reward source | `ExplicitDiaryRewardSource` `Sources/NeuronKit/Dreaming/RewardSource.swift:95` | `ExplicitDiaryRewardSource` `rust/src/dreaming_cycle/explicit_diary_reward_source.rs:20` | `public` / `pub` | Swift `rewardsByTarget + fallback`; Rust `rewards_by_target + fallback: Box<dyn RewardSource>`, the box bounded `Box<dyn RewardSource + Send + Sync>` (`rust/src/dreaming_cycle/explicit_diary_reward_source.rs:26`). Precedence: explicit → fallback | `RewardSourceTests.swift` ; `dreaming_cycle.rs` tests | Confirmed |
| Dreaming substrate reader | `DreamingSubstrateReader` `Sources/NeuronKit/Dreaming/DreamingSubstrateReader.swift:15` | `DreamingSubstrateReader` `rust/src/dreaming_cycle/dreaming_substrate_reader.rs:8` | `public` / `pub` | Swift four members (recent traces, drain window, existing tunnels, dreamed active tunnels); Rust the same plus defaulted `existing_tunnel_rows`, the twin of Swift `existingTunnels()`; Swift `async` / Rust sync | `DreamingDaemonTests.swift`/`EstateDreamingReaderTests.swift` ; `estate_dreaming_reader.rs` tests | Confirmed |
| Dreaming proposal sink | `DreamingProposalSink` `Sources/NeuronKit/Dreaming/DreamingProposalSink.swift:18` | `DreamingProposalSink` `rust/src/dreaming_cycle/dreaming_proposal_sink.rs:11` | `public` / `pub` | same seven members (propose, dreamed-tunnel write, diary, prune, retire, cycle start/end brackets); Swift `async` / Rust sync; Swift `propose(_:now:)` and `recordCycleDiary(_:now:)` take cycle time per call, while Rust's production sink takes `now` at construction | `DreamingDaemonTests.swift`/`DreamCycleBracketTests.swift`/`DreamingProposalNowTests.swift`/`EstateDreamingSinkTests.swift` ; `dreaming_cycle.rs` tests | Confirmed (clock-injection idiom differs) |
| Dreaming cycle report | `DreamingCycleReport` `Sources/NeuronKit/Dreaming/DreamingCycleReport.swift:13` | `DreamingCycleReport` `rust/src/dreaming_cycle/dreaming_cycle_report.rs:11` | `public` / `pub` | same fields including dreamed pairs except Swift `tickedAt: Date` (Rust has no timestamp field) | `DreamingDaemonTests.swift` ; `dreaming_cycle.rs` tests | Confirmed |
| Dreaming daemon | `DreamingDaemon` (actor) `Sources/NeuronKit/Dreaming/DreamingDaemon.swift:43` | `DreamingDaemon` (struct) `rust/src/dreaming_cycle/dreaming_daemon.rs:14` | `public` / `pub` | Swift actor holding its seams / Rust struct taking seams per call; `runCycleForKind` / `run_cycle_for_kind` in both ports (§ 3) | `DreamingDaemonTests.swift` ; `dreaming_cycle.rs` tests ; `run_cycle_for_kind_tests.rs` | Confirmed |
| Estate dreaming reader | `EstateDreamingReader` `Sources/NeuronKit/Dreaming/EstateDreamingReader.swift:31` | `EstateDreamingReader<'a>` `rust/src/estate_dreaming_reader.rs:45` | `public` / `pub` | Swift binds GLK verbs / Rust snapshots through the GLK coordinator | `EstateDreamingReaderTests.swift` ; `estate_dreaming_reader.rs` tests | Confirmed |
| Estate dreaming sink | `EstateDreamingSink` `Sources/NeuronKit/Dreaming/EstateDreamingSink.swift:57` | `EstateDreamingSink<'a>` `rust/src/estate_dreaming_sink.rs:64` | `public` / `pub` | Both production sinks emit one `think` per stored proposal, including THETA; ALPHA files no proposal and emits no Think event; row id = stored proposal id; `ts` = epoch seconds (Swift cycle `now.timeIntervalSince1970`; Rust sink `self.now as f64 / 1000.0`). Emitters: Swift `Sources/NeuronKit/Dreaming/EstateDreamingSink.swift:145`; Rust `rust/src/estate_dreaming_sink.rs:122` (`report!`). Swift passes the cycle `now` to GLK `propose(_:_:now:)`, which stamps the stored row's `filedAt` | `EstateDreamingSinkTests.swift` ; `dreaming_think_emit_tests.rs` ; `estate_dreaming_sink.rs` tests | Confirmed |
| Dreaming decision core | `DreamingDecision` (enum) `Sources/NeuronKit/Dreaming/DreamingDecision.swift:26` | `decide` `rust/src/dreaming_decision/decide.rs:20` + flat sub-types | `public` / `pub` | Swift nests the decision sub-shapes under `DreamingDecision`; Rust declares them flat | `DreamingDaemonTests.swift` ; `dreaming_decision.rs` tests | Confirmed |
| Dreaming-decision observation | `DreamingDecision.Observation` `Sources/NeuronKit/Dreaming/DreamingDecision+Observation.swift:10` | `Observation` `rust/src/dreaming_decision/observation.rs:9` | `public` / `pub` | four fields (§ 2): String endpoints, `attempts: Int` / `i64`, String evidence targets; Swift nested, `Sendable, Equatable`, explicit public init taking all four fields at :44; Rust flat, `Clone, Debug, PartialEq`, no constructor, crate-root re-export at `rust/src/lib.rs:105-108` | `dreaming_decision.rs` tests | Confirmed |
| Dreaming-decision emitted candidate | `DreamingDecision.EmittedCandidate` `Sources/NeuronKit/Dreaming/DreamingDecision+EmittedCandidate.swift:10` | `EmittedCandidate` `rust/src/dreaming_decision/emitted_candidate.rs:8` | `public` / `pub` | Swift nested / Rust flat | `dreaming_decision.rs` tests | Confirmed |
| Dreaming-decision outcome | `DreamingDecision.Outcome` `Sources/NeuronKit/Dreaming/DreamingDecision+Outcome.swift:11` | `Outcome` `rust/src/dreaming_decision/outcome.rs:12` | `public` / `pub` | Swift nested / Rust flat | `dreaming_decision.rs` tests | Confirmed |
| Dreaming state save gate | `DreamingDaemonStateWriter` (actor) `Sources/NeuronKit/Dreaming/DreamingDaemonStateWriter.swift:9` | `DreamingStateSaveGate` `rust/src/dreaming_state_save_gate.rs:21` | internal / `pub` | Swift internal, no public surface; Rust public, re-exported at the crate root, for hosts that save the dreaming state themselves; the ports count a save differently: Swift when `saveDaemonState` does not throw, with no read-back (its store throws on a failed write), Rust by reading the state back (the manifest store drops write errors); in both a failed save leaves the last-saved state unchanged, so the same state is written again; `load_seeded` is Rust only, with no Swift twin: Swift's `DreamingDaemon.loadPersistedPolicy` loads the state and seeds its writer with `restored` itself | `dreaming_state_save_gate.rs` tests ; `dreaming_state_save_gate_public_tests.rs` | Confirmed (Swift internal) |
| HNSW maintenance seam | `HNSWGraphMaintenance` `Sources/NeuronKit/Dreaming/HNSWGraphMaintenance.swift:69` | `HNSWGraphMaintenance` `rust/src/hnsw_graph_maintenance.rs:73` + `InMemoryHNSWGraphMaintenance` `rust/src/hnsw_graph_maintenance/in_memory_hnsw_graph_maintenance.rs:13` | `public` / `pub` | Swift `async throws` protocol; Rust sync trait returning `bool`, with an in-memory fake | `HNSWDreamingTests.swift` ; `hnsw_maintenance_seam_tests.rs` | Confirmed |
| Corpus growth probe | `CorpusGrowthProbe` `Sources/NeuronKit/Dreaming/CorpusGrowthProbe.swift:54` / `EstateCorpusGrowthProbe` `Sources/NeuronKit/Dreaming/EstateCorpusGrowthProbe.swift:16` | `CorpusGrowthProbe` `rust/src/dreaming_cycle/corpus_growth_probe.rs:16` / `InMemoryCorpusGrowthProbe` `rust/src/dreaming_cycle/in_memory_corpus_growth_probe.rs:8`; private `EstateCorpusGrowthProbe` `rust/src/autonomic_governor/estate_corpus_growth_probe.rs:10` | `public` / `pub` (Rust adapter private) | both ports carry the throwing/Result seam (`maintainScopedBasis`, `vocabAnchor`, `reindex`), distinguishing degraded from error; Swift's GLK adapter is public, Rust's is private to the governor. Thresholds `autoReindexVocabGrowthFraction = 0.10` / `autoReindexVocabGrowthFloor = 25` (Swift `Sources/NeuronKit/Dreaming/AutoReindexVocabGrowth.swift:26,33`; Rust mirrors the values in `rust/src/dreaming_cycle/auto_reindex_vocab_growth_fraction.rs:9` and `rust/src/dreaming_cycle/auto_reindex_vocab_growth_floor.rs:8`) | `AutoReindexTests.swift` ; `scoped_basis_cadence_tests.rs` | Confirmed |
| THETA basis-retrain hook | `ThetaBasisRetrainHook` `Sources/NeuronKit/Dreaming/ThetaBasisRetrainHook.swift:62` / `EstateThetaBasisRetrainHook` `Sources/NeuronKit/Dreaming/ThetaBasisRetrainHook.swift:97` | `ThetaBasisRetrainHook` `rust/src/dreaming_cycle/theta_basis_retrain_hook.rs:12` / `InMemoryThetaBasisRetrainHook` `rust/src/dreaming_cycle/in_memory_theta_basis_retrain_hook.rs:8` | `public` / `pub` | Rust has no estate `ThetaBasisRetrainHook` implementation: the Rust governor retrains inline through `reindex_with_budget_reporting` | `ThetaRetrainHookTests.swift` ; `dreaming_cycle.rs` tests | Confirmed (R-228) |
| Maintenance policy | `MaintenancePolicy` `Sources/NeuronKit/Maintenance/MaintenancePolicy.swift:25` | `MaintenancePolicy` `rust/src/maintenance_cycle/maintenance_policy.rs:9` | `public` / `pub` | same five fields: `tickIntervalMs` / `tick_interval_ms`, `auditCheckIntervalMs` / `audit_check_interval_ms`, `decayWindowSeconds` / `decay_window_seconds`, `tombstoneGraceSeconds` / `tombstone_grace_seconds`, `byReferenceDriftThreshold` / `by_reference_drift_threshold` | `MaintenanceDaemonTests.swift` ; `maintenance_cycle.rs` tests | Confirmed |
| Maintenance daemon state | `MaintenanceDaemonState` `Sources/NeuronKit/Maintenance/MaintenanceDaemonState.swift:25` | `MaintenanceDaemonState` `rust/src/maintenance_cycle/maintenance_daemon_state.rs:14` | `public` / `pub` | same content; Swift `Date?` / Rust `*_epoch_secs: Option<f64>` | `EstateManifestPolicyStoreTests.swift` ; `estate_manifest_policy_store_tests.rs` | Confirmed |
| Maintenance policy store | `MaintenancePolicyStore` `Sources/NeuronKit/Maintenance/MaintenancePolicyStore.swift:13` | `MaintenancePolicyStore` `rust/src/maintenance_cycle/maintenance_policy_store.rs:12` | `public` / `pub` | Swift `async` protocol / Rust sync trait (sanctioned seam) | `MaintenanceDaemonTests.swift` ; `maintenance_cycle.rs` tests | Confirmed |
| In-memory maintenance store | `InMemoryMaintenancePolicyStore` (actor) `Sources/NeuronKit/Maintenance/InMemoryMaintenancePolicyStore.swift:10` | `InMemoryMaintenancePolicyStore` (struct) `rust/src/maintenance_cycle/in_memory_maintenance_policy_store.rs:10` | `public` / `pub` | Swift actor / Rust struct (sync: sanctioned seam) | `MaintenanceDaemonTests.swift` ; `maintenance_cycle.rs` tests | Confirmed |
| Manifest maintenance store | `EstateManifestMaintenancePolicyStore` `Sources/NeuronKit/EstateManifestPolicyStore.swift:120` | `EstateManifestMaintenancePolicyStore<C: CoordinatorAccess>` `rust/src/estate_manifest_policy_store/estate_manifest_maintenance_policy_store.rs:21` | `public` / `pub` | identical manifest keys (`neuronkit.maintenance.*`) | `EstateManifestPolicyStoreTests.swift` ; `estate_manifest_policy_store_tests.rs` | Confirmed |
| Maintenance substrate reader | `MaintenanceSubstrateReader` `Sources/NeuronKit/Maintenance/MaintenanceSeams.swift:31` | `MaintenanceSubstrateReader` `rust/src/maintenance_cycle/maintenance_substrate_reader.rs:11` | `public` / `pub` | Swift `async` protocol returning substrate types / Rust sync `scan()` returning `Result<MaintenanceScan, VerbDispatchError>`: sanctioned | `MaintenanceDaemonTests.swift` ; `maintenance_cycle.rs` tests | Confirmed |
| Maintenance proposal sink | `MaintenanceProposalSink` `Sources/NeuronKit/Maintenance/MaintenanceProposalSink.swift:26` | `MaintenanceProposalSink` `rust/src/maintenance_cycle/maintenance_proposal_sink.rs:15` | `public` / `pub` | same three members (propose, diary, `updateEnrichmentStatus`); Swift `propose(_:now:)` `async throws` / Rust `propose` returns `Result<(), String>`, sync | `MaintenanceDaemonTests.swift` ; `maintenance_cycle.rs` tests | Confirmed |
| Performance-health duty | `PerformanceHealthDuty` `Sources/NeuronKit/Maintenance/PerformanceHealthDuty.swift:32` / `EstatePerformanceHealthDuty` `Sources/NeuronKit/Maintenance/EstatePerformanceHealthDuty.swift:68` | `PerformanceHealthDuty` `rust/src/maintenance_cycle/performance_health_duty.rs:21` / `EstatePerformanceHealthDuty` `rust/src/estate_performance_health_duty.rs:45` | `public` / `pub` | both ports have the trait and an estate adapter, and both governors install it; both adapters read through GLK and emit identical `perf_health` metrics; Rust defers execution until coordinator and maintenance guards drop | `MaintenanceDaemonTests.swift` ; `maintenance_cycle.rs` tests ; `estate_performance_health_duty_tests.rs` | Confirmed |
| Learned-reference observation | `LearnedReferenceObservation` `Sources/NeuronKit/Maintenance/LearnedReferenceObservation.swift:22` | (folded into `MaintenanceScan.reference_drift` `DriftRow`) | `public` / `pub` | Swift seam value type read async; Rust folds it into the gathered `MaintenanceScan`: sanctioned shape idiom | `MaintenanceDaemonTests.swift` ; `maintenance_cycle.rs` tests | Confirmed |
| Maintenance gathered scan | (read via `MaintenanceSubstrateReader` async methods, Swift) | `MaintenanceScan` `rust/src/maintenance_cycle/maintenance_scan.rs:14` | n/a / `pub` | Rust groups the scan inputs into one struct: sanctioned shape idiom | `maintenance_cycle.rs` tests | Confirmed |
| Q-ID pending row | (Swift `Drawer` from `qidPendingDrawers(limit:)`) | `QidPendingRow` `rust/src/maintenance_cycle/qid_pending_row.rs:15` | n/a / `pub` | Rust-only named row in `MaintenanceScan.qid_pending_drawers` | `maintenance_cycle.rs` tests | Confirmed (Rust-only named row) |
| Node-invariant row | (Swift reads drawers directly) | `NodeInvariantRow` `rust/src/maintenance_cycle/node_invariant_row.rs:10` | n/a / `pub` | Rust-only named row in `MaintenanceScan.node_invariant_rows`, holding the drawer id and parent node id only | `maintenance_cycle.rs` tests | Confirmed (Rust-only named row) |
| Maintenance cycle report | `MaintenanceCycleReport` `Sources/NeuronKit/Maintenance/MaintenanceCycleReport.swift:13` | `MaintenanceCycleReport` `rust/src/maintenance_cycle/maintenance_cycle_report.rs:9` | `public` / `pub` | same counters including the Q-ID and node-invariant fields; Rust adds `health_duty_due` for deferred execution; Swift adds `tickedAt` and `auditReport` | `MaintenanceDaemonTests.swift` ; `maintenance_cycle.rs` tests | Confirmed |
| Maintenance daemon | `MaintenanceDaemon` (actor) `Sources/NeuronKit/Maintenance/MaintenanceDaemon.swift:54` | `MaintenanceDaemon` (struct) `rust/src/maintenance_cycle/maintenance_daemon.rs:9` | `public` / `pub` | Swift actor / Rust struct (sync seam: sanctioned) | `MaintenanceDaemonTests.swift` ; `maintenance_cycle.rs` tests | Confirmed |
| Maintenance categories | `MaintenanceCategories` (OptionSet) `Sources/NeuronKit/Maintenance/MaintenanceCategories.swift:16` | `MaintenanceCategories` (struct of three bools) `rust/src/maintenance_cycle/maintenance_categories.rs:12` | `public` / `pub` | Swift OptionSet / Rust bool struct; `.all` / `ALL`, plus Rust `TOMBSTONE` / `DECAY` / `BY_REFERENCE` consts | `MaintenanceDaemonTests.swift` ; `maintenance_cycle.rs` tests | Confirmed |
| Estate maintenance reader | `EstateMaintenanceReader` `Sources/NeuronKit/Maintenance/EstateMaintenanceReader.swift:45` | `EstateMaintenanceReader<'a>` `rust/src/estate_maintenance_reader.rs:110` | `public` / `pub` | Swift binds GLK verbs / Rust gathers `MaintenanceScan` through the GLK coordinator | `EstateMaintenanceReaderTests.swift` ; `estate_maintenance_reader.rs` tests | Confirmed |
| Estate maintenance sink | `EstateMaintenanceSink` `Sources/NeuronKit/Maintenance/EstateMaintenanceSink.swift:32` | `EstateMaintenanceSink<'a>` `rust/src/estate_maintenance_sink.rs` | `public` / `pub` | both write drawer-target proposals, the cycle diary and the enrichment flip through GLK verbs, and audit-integrity and by-reference-drift proposals through GLK `proposeSystemState` / `propose_system_state` (Orc #45169) | `EstateMaintenanceSinkTests.swift` ; `rust/tests/integration/estate_maintenance_sink_tests.rs` | Confirmed parity |
| Maintenance decision core | `MaintenanceDecision` (enum) `Sources/NeuronKit/Maintenance/MaintenanceDecision.swift:28` | `decide` `rust/src/maintenance_decision/decide.rs:17` + flat sub-types | `public` / `pub` | Swift nests sub-shapes under `MaintenanceDecision`; Rust declares them flat | `MaintenanceDaemonTests.swift` ; `maintenance_decision.rs` tests | Confirmed |
| Maintenance-decision category | `MaintenanceDecision.Category` `Sources/NeuronKit/Maintenance/MaintenanceDecision+Category.swift:11` | `Category` `rust/src/maintenance_decision/category.rs:9` | `public` / `pub` | Swift nested / Rust flat | `maintenance_decision.rs` tests | Confirmed |
| Maintenance-decision decision | `MaintenanceDecision.Decision` `Sources/NeuronKit/Maintenance/MaintenanceDecision+Decision.swift:14` | `Decision` `rust/src/maintenance_decision/decision.rs:12` | `public` / `pub` | Swift nested / Rust flat | `maintenance_decision.rs` tests | Confirmed |
| Maintenance-decision audit verdict | `MaintenanceDecision.AuditVerdict` `Sources/NeuronKit/Maintenance/MaintenanceDecision+AuditVerdict.swift:12` | `AuditVerdict` `rust/src/maintenance_decision/audit_verdict.rs:9` | `public` / `pub` | Swift nested / Rust flat | `maintenance_decision.rs` tests | Confirmed |
| Maintenance-decision aged row | `MaintenanceDecision.AgedRow` `Sources/NeuronKit/Maintenance/MaintenanceDecision+AgedRow.swift:11` | `AgedRow` `rust/src/maintenance_decision/aged_row.rs:8` | `public` / `pub` | Swift nested / Rust flat | `maintenance_decision.rs` tests | Confirmed |
| Maintenance-decision drift row | `MaintenanceDecision.DriftRow` `Sources/NeuronKit/Maintenance/MaintenanceDecision+DriftRow.swift:10` | `DriftRow` `rust/src/maintenance_decision/drift_row.rs:8` | `public` / `pub` | Swift nested / Rust flat | `maintenance_decision.rs` tests | Confirmed |
| Maintenance-decision outcome | `MaintenanceDecision.Outcome` `Sources/NeuronKit/Maintenance/MaintenanceDecision+Outcome.swift:12` | `Outcome` `rust/src/maintenance_decision/outcome.rs:13` | `public` / `pub` | Swift nested / Rust flat | `maintenance_decision.rs` tests | Confirmed |
| Maintenance-decision inputs | (flat parameter list of `MaintenanceDecision.decide` `Sources/NeuronKit/Maintenance/MaintenanceDecision+Decide.swift:31`) | `Inputs<'a>` `rust/src/maintenance_decision/inputs.rs:11` | n/a / `pub` | Rust groups borrowed params in an `Inputs<'a>` struct: sanctioned Rust idiom | `maintenance_decision.rs` tests | Confirmed |
| Seam: propose-frame out | (Swift `ProposeFrame` from GLK) | `ProposeFrameOut` `rust/src/dreaming_cycle/propose_frame_out.rs:10` / `ProposeFrameOut` `rust/src/maintenance_cycle/propose_frame_out.rs:8` | n/a / `pub` | two separate Rust structs of the same shape, one per daemon module; pub because external sink implementors must name them | `dreaming_cycle.rs`/`maintenance_cycle.rs` tests | Confirmed |
| Seam: cycle diary entry | (Swift `DiaryEntry` from GLK) | `DreamingDiaryEntry` `rust/src/dreaming_cycle/dreaming_diary_entry.rs:8` / `MaintenanceDiaryEntry` `rust/src/maintenance_cycle/maintenance_diary_entry.rs:7` | n/a / `pub` | Rust-owned diary-entry params of the two sinks | `dreaming_cycle.rs`/`maintenance_cycle.rs` tests | Confirmed |
| Seam: tunnel link | n/a (Rust only; the Swift twin of `existing_tunnel_rows` returns LocusKit `Tunnel`) | `TunnelLink` `rust/src/dreaming_cycle/tunnel_link.rs:9` | n/a / `pub` | return item of `DreamingSubstrateReader::existing_tunnels`: endpoints only | `dreaming_cycle.rs` tests | Confirmed |
| Seam: dreamed tunnel item | (Swift `Tunnel` from LocusKit) | `DreamingTunnelItem` `rust/src/dreaming_cycle/dreaming_tunnel_item.rs:9` | n/a / `pub` | return item of `DreamingSubstrateReader::dreamed_active_tunnels` | `dreaming_omega_tests.rs` | Confirmed |
| Seam: recall-trace item | (Swift `RecallTraceItem` from GLK) | `RecallTraceItem` `rust/src/dreaming_cycle/recall_trace_item.rs:8` | n/a / `pub` | Rust-owned param of `RewardSource::reward` | `dreaming_cycle.rs` tests | Confirmed |
| Reduction candidate | `ReductionCandidate` `Sources/NeuronKit/Reduction/ReductionSignals.swift:42` | `ReductionCandidate` `rust/src/reduction_signals.rs:24` | `public` / `pub struct` | identical fields; `room` is the room display name in both ports: the drawer's `parentNodeId` is looked up in a node id → (wing, room) map, and a missing id or an unhydrated hit gives `""`. Factories: Swift `ReductionCandidate.from(hit:coarseRank:nodeNames:)` (`ReductionSignals.swift:131`), Rust `from_hit` (`rust/src/reduction_signals.rs:69`) | `ReductionCandidateFromHitTests.swift` ; `reduction_candidate_from_hit_tests.rs` ; `ReductionSignalsTests.swift` ; `reduction_conformance.rs` | Confirmed |
| Reduction query | `ReductionQuery` `Sources/NeuronKit/Reduction/ReductionSignals.swift:154` | `ReductionQuery` `rust/src/reduction_signals.rs:124` | `public` / `pub struct` | identical fields; Rust adds `new(text)` | `ReductionSignalsTests.swift` ; `reduction_signals.rs` tests | Confirmed |
| Reduction signal | `ReductionSignal` `Sources/NeuronKit/Reduction/ReductionSignals.swift:177` | `ReductionSignal` `rust/src/reduction_signals.rs:151` | `public` / `pub enum` | identical cases (`.text`, `.hamming`, `.matrix`, `.lattice`, `.bm25`, `.vector`, `.dense`, `.tokenExact`, `.temporalState`, `.temporalText`, `.assembly`, `.mmr`; Rust `Text` … `Mmr`, `rust/src/reduction_signals.rs:153-175`) and identical `isSetLevel`/`needsContent` predicates | `ReductionSignalsTests.swift` ; `reduction_signals.rs` tests | Confirmed |
| Reduction score | `NeuronKit.reductionScore` `Sources/NeuronKit/Reduction/ReductionSignals.swift:275` | `reduction_score` `rust/src/reduction_signals.rs:228` | `public` / `pub fn` | identical; set-level signals return 0.5 | `ReductionSignalsTests.swift` ; `reduction_conformance.rs` | Confirmed |
| Lattice signal helper | `NeuronKit.latticeAnchorSimilarity(queryUDC:queryQID:candidateUDC:candidateQID:)` `Sources/NeuronKit/Reduction/ReductionSignals.swift:353` | `reduction_signals::lattice_anchor_similarity` `rust/src/reduction_signals.rs:276` / `QIDClosureAdjacency` `rust/src/reduction_signals.rs:301` | internal / `pub` (module path only) | Swift helper is internal; Rust helper takes four `&str` arguments and returns `f64`, reachable through `pub mod reduction_signals`, not re-exported at the crate root (`rust/src/lib.rs:157-159`) | `reduction_signals.rs` tests | Confirmed (visibility differs) |
| Reduction composition | `ReductionComposition` `Sources/NeuronKit/Reduction/ReductionComposition.swift:42` | `ReductionComposition` `rust/src/reduction_composition.rs:51` | `public` / `pub struct` | identical fields | `CompositionGridSyncTests.swift` ; `reduction_composition.rs` tests | Confirmed |
| Weighted signal | `WeightedSignal` `Sources/NeuronKit/Reduction/ReductionComposition.swift:27` | `WeightedSignal` `rust/src/reduction_composition.rs:27` | `public` / `pub struct` | both ports have a named `WeightedSignal { signal, weight }` struct; Swift `init(_ signal:weight:)` (`init(_ signal: ReductionSignal, weight: Double = 1.0)`, `ReductionComposition.swift:34`); Rust `new(signal)` and `weighted(signal, weight)` (`rust/src/reduction_composition.rs:37,42`). Identical semantics | `CompositionGridSyncTests.swift` ; `reduction_composition.rs` tests | Confirmed |
| Reduction reduce | `NeuronKit.reduce` `Sources/NeuronKit/Reduction/ReductionComposition.swift:115` | `reduce` `rust/src/reduction_composition.rs:119` | `public` / `pub fn` | identical; conformance-gated | `ReductionSignalsTests.swift` ; `reduction_conformance.rs` | Confirmed |
| Reduction reduce-late | `NeuronKit.reduceLate` `Sources/NeuronKit/Reduction/ReductionComposition.swift:231`, signature `NeuronKit.reduceLate(…hydrate:)` | `reduce_late` `rust/src/reduction_composition.rs:207` | `public` / `pub fn` | same algorithm; Swift `async throws` hydrate, Rust sync infallible hydrate; `DEFAULT_SURVIVOR_MULTIPLE = 8` | `RecallTuningParametricTests.swift` ; `reduction_conformance.rs` | Confirmed |
| Composition grid | `NeuronKit.CompositionGrid` `Sources/NeuronKit/Reduction/CompositionGrid.swift:23` | `composition_grid` free fns (`all` `rust/src/composition_grid.rs:29`) | `public` / `pub` | Swift namespace enum; Rust free functions (`all`, `named`, `named_with_tuning`, `names`, `is_known`) | `CompositionGridSyncTests.swift` ; `composition_grid_sync.rs` | Confirmed |
| Query precision | `NeuronKit.queryPrecision` `Sources/NeuronKit/Lenses/QueryPrecision.swift:64` | `query_precision` `rust/src/query_precision.rs:46` | `public` / `pub fn` | identical algorithm and ASCII-folded tokenisation (`lowercased()` / `to_lowercase()`) | `QueryPrecisionTests.swift` ; `query_precision.rs` tests | Confirmed |
| Has-distinctive-tokens gate | `NeuronKit.hasDistinctiveTokens` `Sources/NeuronKit/Lenses/QueryPrecision.swift:110` | `has_distinctive_tokens` `rust/src/query_precision.rs:133` | `public` / `pub fn` | identical predicate | `QueryPrecisionTests.swift` ; `query_precision.rs` tests | Confirmed |
| Containment-satisfied gate | `NeuronKit.containmentSatisfied` `Sources/NeuronKit/Lenses/QueryPrecision.swift:126` | `containment_satisfied` `rust/src/query_precision.rs:145` | `public` / `pub fn` | identical | `QueryPrecisionTests.swift` ; `query_precision.rs` tests | Confirmed |
| Node motion (diffusion) | `NodeMotion` `Sources/NeuronKit/Lenses/NodeMotion.swift:27` | `NodeMotion` `rust/src/diffusion/node_motion.rs:31` | `public` / `pub struct` | identical data (`rowID: UUID` / `row_id: EntryUUID`) | `NodeMotionTests.swift` ; `node_motion.rs` tests | Confirmed |
| Node anomaly (diffusion) | `NodeAnomaly` `Sources/NeuronKit/Lenses/NodeMotion.swift:60` | `NodeAnomaly` `rust/src/diffusion/node_anomaly.rs:19` | `public` / `pub struct` | identical data | `NodeMotionTests.swift` ; `node_anomaly.rs` tests | Confirmed |
| Node-motion fold | `NodeMotionLens.fold` `Sources/NeuronKit/Lenses/NodeMotionLens.swift:27` | `fold` `rust/src/diffusion/node_motion/fold.rs:14` | `public` / `pub fn` | identical pure fold: HLC-ordered audit entries → `NodeMotion`; decay weight `exp(-λ·Δt_days)`; HLC dedup keys on the full `(physical, logical, node)` triple; 40-bit physical-ms mask for the age math | `NodeMotionTests.swift` ; `node_motion.rs` tests | Confirmed |
| Node-anomaly classify | `NodeMotionLens.classify` `Sources/NeuronKit/Lenses/NodeMotionLens.swift:91` | `classify` `rust/src/diffusion/node_anomaly.rs:35` | `public` / `pub fn` | identical | `NodeMotionTests.swift` ; `node_anomaly.rs` tests | Confirmed |
| Node-motion estate reader | `NodeMotionLens.run` `Sources/NeuronKit/Lenses/NodeMotion.swift:188` / `NodeMotionLens.anomaly` `Sources/NeuronKit/Lenses/NodeMotion.swift:206` | n/a | `public` / n/a | Swift-only GLK-bound entry points: caller-supplied `now` is required; `run(kit:handle:rowID:now:lambdaPerDay:)` rejects malformed UUID row IDs with `MOOTx01Error.invalidRowID(rowID:)` before `kit.nodeAuditEntries`, then calls `fold`; `anomaly(…)` adds `classify` | `NodeMotionEstateTests.swift`/`NodeMotionTests.swift` | Port asymmetry (Swift-only); I-18 estate-read divergence remains (SPEC § 4; **BUG K-97**) |
| Autonomic governor | `AutonomicGovernor` (actor) `Sources/NeuronKit/Governor/AutonomicGovernor.swift:61` | `AutonomicGovernor` (struct) `rust/src/autonomic_governor.rs:255` | `public` / `pub` | Swift actor / Rust struct; both sequence the background duties with an injected clock (Swift init `clock`, Rust `with_clock`) and a per-dreaming-call id source (Swift init `sessionIDSource`, Rust `with_session_id_source`); Rust maintenance closures retain the clock configured at closure construction. Rust mints its signals lane through GLK `SerialLaneScheduler::for_estate`. Port note (Rust only): if `for_estate` returns an error the governor logs it, mints no lane and retries on every tick while registrations are pending; an unregistered governor mints no lane. `register_standing_signal` and `register_default_standing_signals` then hold the spec pending under a governor-minted SignalID returned to the caller; pending specs are replayed in registration order when a later tick or registration mints the lane, and the caller's ID stays valid for unregister, request-fire and signal_status. While pending, unregister returns true and drops the spec, request-fire returns the not-registered error, and open_signal_count and signal_status exclude it. The Swift governor reaches the scheduler through GLK `ensureScheduler` and has no pending path. Each gc sweep also calls `SerialLaneScheduler::sweep_stale_in_flight(now_epoch_secs)` when a lane exists, returning stale in-flight signals jobs to new; it never mints a lane to sweep. | `GovernorGCSweepTests.swift`/`GovernorTopologySignatureTests.swift`/`GraphCentralityCapTests.swift` ; `governor_gc_sweep_tests.rs`/`governor_hardening_tests.rs`/`governor_injected_clock_tests.rs`. Paired by name. Swift `k327GCSweepReturnsStaleSignalsRowToNewThroughGovernor` (`GovernorGCSweepTests.swift`) is the twin of Rust `k327_gc_sweep_returns_stale_signals_row_to_new_through_governor` (`governor_gc_sweep_tests.rs`). The Swift test runs on a SQLite estate with a queue sibling, using the test-only QueueKit and PersistenceKitSQLite dependencies of `NeuronKitTests` (SPEC § 3). | Confirmed |
| Governor report | `AutonomicGovernor.GovernorReport` `Sources/NeuronKit/Governor/AutonomicGovernor+GovernorReport.swift:14` | `GovernorReport` `rust/src/autonomic_governor/governor_report.rs:7` | `public` / `pub struct` | Swift nested / Rust flat. Field parity: `graphAnalyticsFired` / `graph_analytics_fired` and `hnswReclaimFired` / `hnsw_reclaim_fired` exist in both ports | `GovernorGCSweepTests.swift` ; `governor_gc_sweep_tests.rs` ; `GovernorGraphAnalyticsTests.swift` ; `governor_graph_analytics_tests.rs` ; `GovernorHNSWReclaimTests.swift` ; `governor_hnsw_reclaim_tests.rs` | Confirmed (field parity, K-289 and K-290) |
| Topology inputs token | `TopologyInputsToken` `Sources/NeuronKit/Governor/TopologyInputsToken.swift:25` | `TopologyInputsToken` `rust/src/autonomic_governor/topology_inputs_token.rs:20` | `public` / `pub struct` | same digest inputs, including each drawer's sensitivity, parent node, trust, state and confidence, each tunnel's kind, lifecycle, strength, contested, retired, endorsed and sensitivity, and each estate tree node's id, parent, kind, count, hidden flag and name; Swift fields public, Rust fields private with `fingerprint()` | `TopologyProjectionTests.swift`/`TopologySnapshotGrowthTests.swift`/`TopologySnapshotEncodingTests.swift` ; `autonomic_governor.rs`/`topology_encoding_tests.rs` tests | Confirmed |
| Topology wire spellings | `TopologyWireSpelling` (internal enum) `Sources/NeuronKit/Governor/TopologyWireSpelling.swift:19`, its drawer `trust` `Sources/NeuronKit/Governor/TopologyWireSpelling+Trust.swift:8`, `state` `Sources/NeuronKit/Governor/TopologyWireSpelling+State.swift:8` and `confidence` `Sources/NeuronKit/Governor/TopologyWireSpelling+Confidence.swift:8` | `tunnel_kind_spelling` `rust/src/autonomic_governor/tunnel_kind_spelling.rs:8`, `tunnel_lifecycle_spelling` `rust/src/autonomic_governor/tunnel_lifecycle_spelling.rs:8`, `tunnel_strength_spelling` `rust/src/autonomic_governor/tunnel_strength_spelling.rs:8`, `sensitivity_spelling` `rust/src/autonomic_governor/sensitivity_spelling.rs:8`, `tunnel_sensitivity_read_up` `rust/src/autonomic_governor/tunnel_sensitivity_read_up.rs:11`, `drawer_trust_spelling` `rust/src/autonomic_governor/drawer_trust_spelling.rs:8`, `drawer_state_spelling` `rust/src/autonomic_governor/drawer_state_spelling.rs:8`, `drawer_confidence_spelling` `rust/src/autonomic_governor/drawer_confidence_spelling.rs:8` | internal / private | the one mapping of tunnel kind, lifecycle, strength and sensitivity and drawer trust, state and confidence to the snapshot spellings (SPEC § 11 "Snapshot attributes"), used by the snapshot and the inputs token; tunnel sensitivity is read up | `TopologySnapshotGrowthTests.swift`/`TopologySnapshotEncodingTests.swift` ; `autonomic_governor.rs`/`topology_encoding_tests.rs` tests | Confirmed (internal) |
| Topology containment | `TopologyContainment` `Sources/NeuronKit/Governor/TopologyContainment.swift:21`, `TopologySnapshotContainer` `Sources/NeuronKit/Governor/TopologySnapshotContainer.swift:10`, `TopologySnapshotChestGroup` `Sources/NeuronKit/Governor/TopologySnapshotChestGroup.swift:8`, `topologySnapshotNodes` `Sources/NeuronKit/Governor/AutonomicGovernor+TopologySnapshotNodes.swift:11` | `TopologyContainment` `rust/src/autonomic_governor/topology_containment.rs:21`, `topology_snapshot_nodes_json` `rust/src/autonomic_governor/topology_snapshot_nodes_json.rs:21`, `topology_snapshot_node_json` `rust/src/autonomic_governor/topology_snapshot_node_json.rs:19`, `topology_fact_counts` `rust/src/autonomic_governor/topology_fact_counts.rs:13` | internal / private | the snapshot's `wings`, `rooms` and `chestGroups` from GLK's estate node tree in pre-order, chests cut into groups of at most 500 drawers in drawer-id order, and each drawer node's `roomId`, `chestGroupId`, `trust`, `state`, `confidence` and `factCount`; room, wing and chest-group live counts come from the drawer rows under `Drawer.isTopologyDead` / `topology_drawer_dead` (SPEC § 11 "Snapshot attributes") | `TopologyContainmentTests.swift`/`TopologySnapshotEncodingTests.swift` ; `topology_containment_tests.rs`/`topology_encoding_tests.rs` | Confirmed (internal) |
| Topology snapshot output | `topologyHandler` closure (AutonomicGovernor init) `Sources/NeuronKit/Governor/AutonomicGovernor.swift:231` | `GovernorTopologySink` `rust/src/governor_topology_sink.rs:28` | `public` / `pub trait` | Swift injects a closure; Rust injects a trait object (`new_with_topology_sink`); both use the SPEC § 11 snapshot key | `GovernorTopologySignatureTests.swift`; `GovernorEstateTagTests.swift` (`centralityProducerTagsScoreWithUppercaseEstateUUID`, `topologyDutyTagsAndStorageKeyAreUppercaseEstateUUID`) ; `governor_estate_tag_tests.rs` (`centrality_producer_tags_score_with_uppercase_estate_uuid`, `topology_duty_tags_and_storage_key_are_uppercase_estate_uuid`) | Confirmed (idiom; key and telemetry parity pinned, S-68, K-579) |
| Governor default cadences | `autonomicGovernorDefaultTopologyCadenceMs` `Sources/NeuronKit/Governor/AutonomicGovernorDefaultTopologyCadence.swift:22` / `autonomicGovernorDefaultPoolReduceCadenceMs` `Sources/NeuronKit/Governor/AutonomicGovernorDefaultPoolReduceCadence.swift:29` | `POOL_REDUCE_FILE_CAP` `rust/src/autonomic_governor/pool_reduce_file_cap.rs:12` | `public` / `pub` | Swift exposes cadence functions; Rust exposes caps as consts | `GovernorGCSweepTests.swift` ; `autonomic_governor.rs` tests | Confirmed |
| Graph-centrality cache | `GraphCentralityCache` `Sources/NeuronKit/Governor/GraphCentralityProducer.swift:27` | `GraphCentralityCache` `rust/src/graph_centrality.rs:35` | `public` / `pub struct` | read-only `[DrawerID → Float]` centrality score cache; identical semantics | `GraphCentralityCapTests.swift` ; `graph_centrality_cap_tests.rs` | Confirmed |
| Graph-centrality adjacency builder | `GraphCentralityAdjacency` `Sources/NeuronKit/Governor/GraphCentralityProducer.swift:55` | `CentralityGraph` `rust/src/graph_centrality.rs:77` + `build_centrality_graph` `rust/src/graph_centrality.rs:105` + `compute_centrality_scores` `rust/src/graph_centrality.rs:169` | `public` / `pub` | Swift namespace enum with nested `Graph`; Rust flat struct + free fns; `compute_centrality_scores(graph, estate_id, now_epoch_secs)` returns `HashMap<String, f32>`. Both ports cap each KG-fact subject group at 50 members (the first 50 in ascending id order): Swift `GraphCentralityAdjacency.kgFactGroupCap = 50` (`GraphCentralityProducer.swift:60`), Rust `KG_FACT_GROUP_CAP` (`rust/src/graph_centrality.rs:74`). Rust's `topology_analysis.rs:46` carries a second constant with the same value, `KGFACT_CLIQUE_CAP`, for the topology bond graph; the two are independent | `GraphCentralityCapTests.swift` ; `graph_centrality_cap_tests.rs`, `graph_centrality_cap_constant_tests.rs` | Confirmed |
| Preference cache | `PreferenceCache` `Sources/NeuronKit/Governor/PreferenceProducer.swift:34` | `PreferenceCache` `rust/src/preference_producer.rs:42` | `public` / `pub struct` | read-only `[DrawerID → Float]` preference score cache | `PreferenceLensTests.swift` ; `preference_window_conformance_tests.rs` | Confirmed |
| Preference outcomes builder | `PreferenceOutcomes` `Sources/NeuronKit/Governor/PreferenceProducer.swift:62` | `PreferenceRecord` `rust/src/preference_producer.rs:71` + `preference_outcomes` `rust/src/preference_producer.rs:89` | `public` / `pub` | Swift namespace enum with `Record` + `build(traces:)`; Rust flat record + free `preference_outcomes(traces:)` | `PreferenceLensTests.swift` ; `preference_window_conformance_tests.rs` | Confirmed |
| Preference fitter records | `PreferenceOutcomes.fitterRecords` `Sources/NeuronKit/Governor/PreferenceOutcomes+FitterRecords.swift:5` | `preference_fitter_records` `rust/src/preference_fitter_records.rs:7` | `public` / `pub fn` | 1,000-trace suffix, build, then the cap: `PreferenceOutcomes.cappedRecords` `Sources/NeuronKit/Governor/PreferenceOutcomes+CappedRecords.swift:2` / `preference_cap_records` `rust/src/preference_cap_records.rs:4` (contract: SPEC § 7.3) | `PreferenceLensTests.swift` ; `preference_window_conformance_tests.rs` | Confirmed |
| Dream telemetry | `DreamingDaemon` / `EstateDreamingSink` emit sites (§ 8) | `DreamingDaemon` `report_*` producers and gate `rust/src/dreaming_cycle.rs` (§ 8) | n/a | Both ports emit the `neuronkit.dream.*` auto-reindex, retrain, HNSW and scoped-basis metrics with the same names, values and tags. `auto_reindex_error`, `scoped_basis_error` and `theta_retrain_error` are emitted by both ports; Rust reports them through `report_dream_error` with tags `cycle` and `error`, once per failure, and an `Ok(false)` outcome stays `_degraded`; a THETA retrain skipped because the duty's claim lease is held elsewhere also reports `theta_retrain_degraded`, and a failed retrain-basis enqueue or claim (`counterExhausted`, `estateNotOpen`, or another duty failure) reports `theta_retrain_error`, in both ports; likewise an ALPHA growth retrain skipped because the claim lease is held elsewhere reports `auto_reindex_degraded`, and a failed retrain-basis enqueue or claim reports `auto_reindex_error`, in both ports (§ 8) | `NeuronKitTelemetryTests.swift` ; `neuronkit_telemetry_tests.rs` ; `dream_metrics_parity_tests.rs` | Confirmed (error and degraded outcomes documented in § 8) |

### Policy-store seam

| Swift | Rust | Visibility | Notes |
|---|---|---|---|
| `DreamingPolicyStore` protocol | `DreamingPolicyStore` trait | `pub` | In `dreaming_cycle.rs` |
| `InMemoryDreamingPolicyStore` actor | `InMemoryDreamingPolicyStore` struct | `pub` | In `dreaming_cycle.rs`; not actor-isolated in Rust (sync, no async runtime) |
| `MaintenancePolicyStore` protocol | `MaintenancePolicyStore` trait | `pub` | In `maintenance_cycle.rs` |
| `InMemoryMaintenancePolicyStore` actor | `InMemoryMaintenancePolicyStore` struct | `pub` | In `maintenance_cycle.rs`; same sync/non-actor note |

### Reward-source taxonomy

| Swift | Rust | Visibility | Notes |
|---|---|---|---|
| `RewardSourceKind` enum | `RewardSourceKind` enum | `pub` | `RecallTrace` / `ExplicitDiaryReward` cases; Rust uses PascalCase case names |
| `RewardSource` protocol: `var kind: RewardSourceKind { get }` | `RewardSource` trait: `fn kind(&self) -> RewardSourceKind` | `pub` | Kind accessor present on both legs |
| `RewardSource` protocol: `func reward(for:) -> Float` | `RewardSource` trait: `fn reward(&self, item: &RecallTraceItem) -> f32` | `pub` | |
| `RecallTraceRewardSource` struct | `RecallTraceRewardSource` struct | `pub` | `kind()` returns `RecallTrace`; `used → 1.0` otherwise `0.0` |

### FingerprintBlock enum

| Swift | Rust | Visibility | Notes |
|---|---|---|---|
| `FingerprintBlock` enum: `.structure`, `.concept`, `.temporal`, `.channel` | `FingerprintBlock` enum: `Structure`, `Concept`, `Temporal`, `Channel` | `pub` | In `partial_recall.rs`; Rust raw value same index as BLOCK_* constant |
| `FingerprintBlock.rawValue: Int` | `FingerprintBlock::as_block_index() -> u8` | `pub` | Named accessor; Rust enum `as u8` conversion |
| Swift uses `Set<FingerprintBlock>` | Rust uses `HashSet<u8>` via `as_block_index()` | n/a | API shape differs; semantics identical |
| `BLOCK_STRUCTURE / CONCEPT / TEMPORAL / CHANNEL` constants | `BLOCK_STRUCTURE / BLOCK_CONCEPT / BLOCK_TEMPORAL / BLOCK_CHANNEL: u8` | `pub` | Constants retained alongside the enum for `HashSet<u8>` construction |

### Seam helper types (pub: cannot demote)

These types are parameters of the seam trait methods. Any external code implementing `DreamingProposalSink`, `MaintenanceProposalSink`, or `DreamingSubstrateReader` must be able to name them. Demotion to `pub(crate)` would break external implementors.

| Type | Module | Why pub |
|---|---|---|
| `ProposeFrameOut` | `dreaming_cycle` | Parameter of `DreamingProposalSink::propose()` |
| `DreamTunnelPair` | `dreaming_cycle` | Parameter of `DreamingProposalSink::write_dreamed_tunnels()` |
| `DreamingDiaryEntry` | `dreaming_cycle` | Parameter of `DreamingProposalSink::record_cycle_diary()` |
| `TunnelLink` | `dreaming_cycle` | Return type of `DreamingSubstrateReader::existing_tunnels()` |
| `DreamingTunnelItem` | `dreaming_cycle` | Return type of `DreamingSubstrateReader::dreamed_active_tunnels()` |
| `RecallTraceItem` | `dreaming_cycle` | Return type of `DreamingSubstrateReader::recent_recall_traces()`; parameter of `RewardSource::reward()` |
| `ProposeFrameOut` (a separate struct of the same shape; re-exported from the crate root as `MaintenanceProposeFrameOut`, `rust/src/lib.rs:137`) | `maintenance_cycle` | Parameter of `MaintenanceProposalSink::propose()` |
| `MaintenanceDiaryEntry` | `maintenance_cycle` | Parameter of `MaintenanceProposalSink::record_cycle_diary()` |

### DreamingPolicy / MaintenancePolicy field completeness

The Rust structs carry the same timer fields as Swift:

| Swift field | Rust field | Default |
|---|---|---|
| `DreamingPolicy.tickIntervalMs: Int` | `DreamingPolicy.tick_interval_ms: i64` | `300_000` |
| `DreamingPolicy.eventObservationThreshold: Int` | `DreamingPolicy.event_observation_threshold: i64` | `1` |
| `DreamingPolicy.betaPruneWindowSeconds: Double` | `DreamingPolicy.beta_prune_window_secs: f64` | `1_209_600` |
| `MaintenancePolicy.tickIntervalMs: Int` | `MaintenancePolicy.tick_interval_ms: i64` | `300_000` |
| `MaintenancePolicy.auditCheckIntervalMs: Int` | `MaintenancePolicy.audit_check_interval_ms: i64` | `300_000` |

The timer fields are held by the daemon for its tick-elapsed check, and are present on the Rust config struct for store-seam round-trip fidelity.

---

## § 8: Telemetry interface additions

### Swift: new import

```swift
import IntellectusLib
```

Imported by the emitting files: `HybridRecall.swift`, `DreamingDaemon.swift`,
`EstateDreamingSink.swift`, `MaintenanceDaemon.swift`,
`EstatePerformanceHealthDuty.swift`, and `BradleyTerry.swift`. No change to any
public function signature.

### Swift: new Package.swift dependency

```swift
// Package.swift — NeuronKit target
.product(name: "IntellectusLib", package: "IntellectusLib"),
```

### Rust: new Cargo.toml dependency

```toml
intellectus-lib = { path = "../../../libs/IntellectusLib/rust" }
```

Added to `NeuronKit/rust/Cargo.toml`.

### Emit sites

| Function | Language | Metric(s) emitted |
|---|---|---|
| `hybridRecall(...)` (`HybridRecall.swift:78`) / `hybrid_recall::hybrid_recall` (`rust/src/hybrid_recall.rs:68`); `hybrid_recall::rerank` (`rust/src/hybrid_recall/rerank.rs:15`) is pure and emits nothing | Swift + Rust | `neuronkit.recall.latency_ms`, `neuronkit.recall.candidate_count`, `neuronkit.recall.result_count` |
| `DreamingDaemon.runCycle()` / `DreamingDaemon::run_cycle`: in Swift `runCycle(now:sessionID:)` is private (`DreamingDaemon.swift:551`, emits at :563 and :675) and is reached through the public `triggerDreamingCycle(now:sessionID:)` | Swift + Rust | `neuronkit.dream.cycle` (status=start), `neuronkit.dream.cycle` (status=complete) |
| `bradleyTerry(outcomes:now:)` / `bradley_terry` | Swift + Rust | `neuronkit.tournament.bt_update`, `neuronkit.tournament.competitor_count` |
| `MaintenanceDaemon` Q-ID retry / `MaintenanceDaemon::run_cycle_scoped` | Swift + Rust | `neuronkit.enrichment.qid_retry`, `neuronkit.enrichment.qid_resolved`, `neuronkit.enrichment.qid_proposed`, `neuronkit.enrichment.qid_still_pending` |
| `MaintenanceDaemon` node-invariant check / `MaintenanceDaemon::run_cycle_scoped` | Swift + Rust | `neuronkit.node_invariant.empty_parent`, `neuronkit.node_invariant.violations` |
| `DreamingDaemon` auto-reindex, THETA retrain, HNSW maintenance, scoped basis (Rust: `check_corpus_growth*`, `report_scoped_basis_degraded`, `report_theta_retrain`, `report_theta_retrain_skipped`, `run_theta_cycle_with_hook`, `run_beta_cycle_with_hnsw`; `report_dream_error` preserves error outcomes) | Swift + Rust | `neuronkit.dream.auto_reindex`, `neuronkit.dream.auto_reindex_degraded`, `neuronkit.dream.auto_reindex_error`, `neuronkit.dream.theta_retrain`, `neuronkit.dream.theta_retrain_degraded`, `neuronkit.dream.theta_retrain_error`, `neuronkit.dream.theta_retrain_skipped`, `neuronkit.dream.hnsw_compact`, `neuronkit.dream.hnsw_compact_error`, `neuronkit.dream.hnsw_reclaim`, `neuronkit.dream.hnsw_reclaim_error`, `neuronkit.dream.scoped_basis_degraded`, `neuronkit.dream.scoped_basis_error` |
| `EstatePerformanceHealthDuty.runHealthDuty` / `EstatePerformanceHealthDuty::run_health_duty` | Swift + Rust | `neuronkit.perf_health.ingest_p50_ms`, `neuronkit.perf_health.ingest_p95_ms`, `neuronkit.perf_health.cycle_vector_p50_ms`, `neuronkit.perf_health.cycle_vector_p95_ms`, `neuronkit.perf_health.cycle_novel_p50_ms`, `neuronkit.perf_health.cycle_novel_p95_ms`, `neuronkit.perf_health.cycle_novel_unbounded`, `neuronkit.perf_health.cycle_dreamt_p50_ms`, `neuronkit.perf_health.cycle_dreamt_p95_ms`, `neuronkit.perf_health.cycle_dreamt_unbounded`, `neuronkit.perf_health.ingest_sample_count` (11 metrics, as SPEC § 12.6.2; the `{ingest,cycle_vector,cycle_novel,cycle_dreamt}` names are base names passed to the private `emitPercentiles`, which appends `_p50_ms` / `_p95_ms`, `EstatePerformanceHealthDuty.swift:235`,`:241`) |
| `MaintenanceDaemon` health-duty failure | Swift + Rust | `neuronkit.perf_health.duty_error` |

Rust emitters (SPEC § 10.1): the `neuronkit.dream.*` names above are emitted
by `dreaming_cycle/dreaming_daemon_impl.rs` (the gate and the `report_*` producers),
`neuronkit.perf_health.*` by `EstatePerformanceHealthDuty`
(`estate_performance_health_duty.rs`), and `duty_error` by
the deferred health-duty completion (`maintenance_cycle/deferred_health_duty_impl.rs:17`). Values and
tags follow Swift. For reindex, scoped basis and retrain, Rust `Ok(false)`
reports the degraded name and `Err` reports the error name once, matching
Swift false/throw. Vocabulary read errors also report `auto_reindex_error`.
The governor's inline THETA failures use the same error producer.

`HNSWGraphMaintenance` retains `bool`; `AriaMcpKit`
(`rust/src/dream_runner/vector_store_hnsw_adapter_graph_maintenance.rs:7`) implements it. HNSW `false` reports `*_error`
with fixed operation text, not degraded (Swift methods succeed or throw).
The `Intellectus` event kind
`think` is emitted by the production `EstateDreamingSink` in both ports,
once after every successfully stored proposal, including THETA proposals. ALPHA
files no proposal and emits no Think event. Its noun is proposal; its row id is
that port's stored proposal id. Emitters: Swift
`Sources/NeuronKit/Dreaming/EstateDreamingSink.swift:144`, with epoch-second `ts`
from the cycle's `now.timeIntervalSince1970`; Rust
`rust/src/estate_dreaming_sink.rs:122` (`report!`), with epoch-second
`ts = self.now as f64 / 1000.0` from the sink's millisecond `now`.

**Estate string:** uppercase hyphenated in both ports (SPEC § 10.1 estate string
rule): Swift `handle.estateUUID.uuidString`; Rust
`Uuid::from_bytes(self.handle.estate_uuid).to_string().to_uppercase()`.

`neuronkit.dreaming.policy`, `neuronkit.dreaming.bandit`,
`neuronkit.dreaming.state`, `neuronkit.maintenance.policy` and
`neuronkit.maintenance.state` are estate-manifest meta keys
(`EstateManifestPolicyStore.swift`, `estate_manifest_policy_store.rs`), not
metrics.

### Conformance invariant

BT `bt_update` / `competitor_count` and recall `latency_ms` / `candidate_count` /
`result_count` timestamps equal the caller instant in epoch seconds:
`Date.timeIntervalSince1970` in Swift and `now_epoch_secs` for Rust BT/preference.
Rust hybrid recall keeps its existing `now: i64` in epoch milliseconds for the
recall verb and stamps telemetry with `now as f64 / 1000.0`, preserving
fractional seconds. Preference wrappers and governor preference duties forward
that instant. The recall latency value remains an elapsed wall-clock stopwatch,
independent of its sample timestamp. None of the new time parameters has a default.

`Intellectus.setEnabled(false)` / `Intellectus::set_enabled(false)` is
the off-path gate. When disabled: zero metric emissions, zero
autoclosure evaluation, zero allocation. Algorithm output is
bit-identical on and off (enforced by §5 conformance tests in both
Swift and Rust suites).

---

## § 9 (Swift/Rust Concordance) topology analysis

Pure analysis over plain descriptors; the caller (aria-mcp) performs all
estate I/O. See NEURONKIT_SPEC.md § TOPOLOGY_ANALYSIS for the contract.

### Entry point

```swift
// Swift — Sources/NeuronKit/Lenses/TopologyAnalysis.swift
public static func graphTopology(drawers: [TopologyDrawerInput],
                                 tunnels: [TopologyTunnelInput],
                                 facts: [TopologyFactInput],
                                 estate: String,
                                 now: Date) -> GraphTopology
public static let topologyMaxPasses = 20      // Louvain passes per level
public static let topologyMaxLevels = 10      // phase-2 aggregation levels
public static let topologyResolution = 0.05   // Reichardt–Bornholdt γ (see SPEC § TOPOLOGY_ANALYSIS)
public static let kgFactCliqueCap = 50        // max drawers per KGFact shared-subject clique
```

```rust
// Rust — rust/src/topology_analysis.rs
pub fn graph_topology(drawers: &[TopologyDrawerInput],
                      tunnels: &[TopologyTunnelInput],
                      facts: &[TopologyFactInput],
                      estate: &str,
                      ts: f64) -> GraphTopology;
pub const TOPOLOGY_MAX_PASSES: usize = 20;    // Louvain passes per level
pub const TOPOLOGY_MAX_LEVELS: usize = 10;    // phase-2 aggregation levels
pub const TOPOLOGY_RESOLUTION: f64 = 0.05;    // Reichardt–Bornholdt gamma
pub const KGFACT_CLIQUE_CAP: usize = 50;      // max drawers per KGFact shared-subject clique
pub fn epoch_to_iso8601(epoch_ms: i64) -> String; // Rust-only formatting helper; input is epoch milliseconds
```

### Input descriptors

| Swift | Rust | Notes |
|---|---|---|
| `TopologyDrawerInput { id, udcCode, filedAt: Date, eventTime: Date, tombstoned: Bool, tombstonedAt: Date?, sensitivity: String? }` | `TopologyDrawerInput { id, udc_code, filed_at: i64, event_time: i64, tombstoned: bool, tombstoned_at: Option<i64>, sensitivity: Option<String> }` | caller resolves the dead signal + instant; `sensitivity` is a tier spelling passed to the node (Swift init parameter defaults to nil) |
| `TopologyTunnelInput { sourceDrawerId: String?, targetDrawerId: String?, filedAt, tombstonedAt, kind: String?, lifecycle: String?, strength: String?, contested: Bool?, retired: Bool?, endorsed: Bool?, sensitivity: String? }` | `TopologyTunnelInput { source_drawer_id, target_drawer_id, filed_at, tombstoned_at, kind, lifecycle, strength: Option<String>, contested, retired, endorsed: bool, sensitivity: Option<String> }` | absent endpoint ⇒ no graph contribution; the attributes are spellings passed to the tunnel edge (Swift init parameters default to nil) |
| `TopologyFactInput { subject, sourceDrawerID }` | `TopologyFactInput { subject, source_drawer_id }` | shared-subject bonding inputs |

### Output types

| Swift | Rust | Wire field names (camelCase JSON at ARIA) |
|---|---|---|
| `GraphTopologyNode { id, communityId: Int, centrality: Double, lastActiveTs: String?, createdTs: String?, tombstonedTs: String?, udcCode: String?, sensitivity: String? }` | `GraphTopologyNode { id, community_id: i64, centrality: f64, last_active_ts, created_ts, tombstoned_ts: Option<String>, udc_code: Option<String>, sensitivity: Option<String> }` | `communityId` -1 = dead sentinel; `udcCode` nil = unanchored (empty-string input normalised to nil; dead nodes retain their code); `sensitivity` from the input, live and dead (Swift init parameter defaults to nil) |
| `GraphTopologyEdge { source, target, edgeType: String, weight: Double, createdTs, tombstonedTs, kind: String?, lifecycle: String?, strength: String?, contested: Bool?, retired: Bool?, endorsed: Bool?, sensitivity: String? }` | `GraphTopologyEdge { source, target, edge_type: &'static str, weight: f64, created_ts, tombstoned_ts, kind, lifecycle, strength: Option<String>, contested, retired, endorsed: bool, sensitivity: Option<String> }` | `edgeType` ∈ tunnel, kgFact, lattice; one tunnel edge per tunnel input with both endpoints, carrying its attributes; kgFact and lattice edges hold nil (Swift) / None and false (Rust) there (Swift init parameters default to nil). The snapshot writes lattice as `nmf_bond` and omits the seven attribute keys on kgFact and nmf_bond edges (SPEC § 11 "Snapshot attributes") |
| `GraphTopologyCommunity { id: Int, size: Int, dominantUdcCode: String }` | `GraphTopologyCommunity { id: i64, size: usize, dominant_udc_code: String }` | live members only |
| `GraphTopology { nodes, edges, communityCount: Int, communities }` | `GraphTopology { nodes, edges, community_count: usize, communities }` | communities sorted size desc, id asc |

### Conformance

Both legs implement identical assembly (live/dead partition, weighted
adjacency 1.0/0.3/0.2, dominant-code tie-breaks, sort orders, lattice star
bonding, adjacency split before EigenvalueCentrality) over the same
SubstrateML primitives. Test suites mirror: Swift
`TopologyAnalysisTests` and Rust `topology_analysis::tests`, including the
`epoch_to_iso8601` known-vector cases and the L-series lattice cases. Both
legs ship; the aria-mcp handler computes real Louvain/centrality.

---

## § Distillation lens

NeuronKit retains a feature extractor and a thin lens projection over
`DistillationPipeline` for mathematical callers. Inline recall hydration
uses ContextDistillLib. These lens APIs do not run a stored-text sweep.

### `hmmFeatureExtractor`

The canonical production `DistillationPipeline.FeatureExtractor`, backed by
the LatticeLib HMM/Viterbi tagger. Byte-identical Swift↔Rust (integer Viterbi,
no float rounding; UAX#29 tokenizer on both sides).

**Swift:**

```swift
// Static closure on NeuronKit — pass as the extractFeatures argument.
NeuronKit.hmmFeatureExtractor: DistillationPipeline.FeatureExtractor
// FeatureExtractor == @Sendable (String, DistillationFeatureType) -> [ExtractedFeature]
```

Extraction rules (same both ports):

- `.entity` (ENT): tokens tagged `.noun` by the HMM tagger (lowercased).
- `.relation` (REL): tokens tagged `.verb` by the HMM tagger (lowercased).
- `.numerical` (NUM): tokens where every byte is an ASCII decimal digit
  (0x30–0x39); pure byte-class scan, no regex.
- `.temporal` (TMP): 4-digit year tokens (YYYY, all ASCII digits, length 4);
  pure byte-class scan. ISO dates are split by the UAX#29 tokenizer into
  year/month/day tokens; only the year component satisfies the 4-digit check.

`docFrequency` is 0.0 on every emitted feature: the pipeline sets the real
value from the incidence matrix (Stage 2). Callers must not read `docFrequency`
before the pipeline has set it.

**Rust:**

```rust
pub fn hmm_feature_extractor() -> FeatureExtractor
// FeatureExtractor == fn(&str, DistillationFeatureType) -> Vec<ExtractedFeature>
```

### `distillCluster`

Lens projection of `DistillationPipeline.run` into a `DistillationLensResult`.
The caller supplies the render limits. The lens holds no settings or limits of
its own, so `renderLimits` has no default in either port.

- `renderLimits` (Swift `ReferenceExpansionLimits?`, Rust
  `render_limits: Option<ReferenceExpansionLimits>`): the limits type is
  ContextDistillLib's. `nil` (Swift) or `None` (Rust) skips rendering and the
  result's `distilledText` is empty. A value returns the complete source-ordered
  text rendered under those limits. If the reducer cannot render under the
  limits, the pipeline passes the memory contents, joined with newlines,
  through unchanged in both ports.
- `extractFeatures` (Swift) / `extract_features` (Rust) is optional. `nil` or
  `None` selects `hmmFeatureExtractor`. An explicit extractor overrides it, for
  test injection.

**Swift:**

```swift
extension NeuronKit {
    public static func distillCluster(
        input: DistillationInput,
        extractFeatures: DistillationPipeline.FeatureExtractor? = nil,
        renderLimits: ReferenceExpansionLimits?
    ) -> DistillationLensResult
}
```

**Rust** (in `distillation.rs`):

```rust
pub fn distill_cluster(
    input: &DistillationInput,
    extract_features: Option<FeatureExtractor>,
    render_limits: Option<ReferenceExpansionLimits>,
) -> DistillationLensResult
// extract_features: None → hmm_feature_extractor() is used.
// render_limits: None → no rendering; distilled_text is empty.
```

### `DistillationLensResult`

| Field | Swift type | Rust type | Note |
|---|---|---|---|
| `distilledText` | `String` | `String` | Pipeline output, passed through. Rust field `distilled_text`. Empty when `renderLimits` is `nil` / `None` |
| `confidence` | `Float32` | `f32` | 0…1; pass-through from pipeline |
| `uncertain` | `Bool` | `bool` | pipeline output, passed through; true iff `0.4 <= confidence < 0.7` |
| `snr` | `Float32` | `f32` | structuralSignal / episodicNoise |
| `deltaType` | `DeltaType?` | `Option<DeltaType>` | pipeline-supplied or nil. Rust field `delta_type` |
| `succeeded` | `Bool` | `bool` | `true` iff pipeline reached the factoid stage |
| `failureReason` | `String?` | `Option<String>` | set when `succeeded == false` |
| `injectionDepth` | `InjectionDepth` | `InjectionDepth` | see enum below |

### `InjectionDepth`

Three cases keyed on `confidence`:

| Case | Swift | Rust | Threshold |
|---|---|---|---|
| Full factoid only | `.factoidOnly` | `FactoidOnly` | `confidence ≥ 0.7` |
| Factoid + meta | `.factoidWithMeta` | `FactoidWithMeta` | `0.4 ≤ confidence < 0.7` |
| Factoid + provenance | `.factoidWithProvenance` | `FactoidWithProvenance` | `confidence < 0.4` |

---

*End of NeuronKit Interface.*

## Security repair contract

### Before-tick signal reconciliation

Rust `AutonomicGovernor::run_loop_with_before_tick` accepts a host callback
`FnMut(&mut Self, SystemTime) -> Result<(), String>`. It runs before each tick
using the same injected time. A failed reconciliation logs its error and skips
the tick. `unregister_standing_signal(&SchedulerSignalID) -> bool` is
idempotent and does not allocate a scheduler.

### Stop and join

**Rust.** `AutonomicGovernor::stop()` latches the stop and wakes the sleep
between ticks. The run loop checks the stop at the top of each iteration, so
a stop never interrupts a tick. The loop sleeps through `GovernorStop::wait_timeout`,
so a stop returns the loop in well under one base tick.

`GovernorStop` is `Clone` and `Default`. Clones share one flag and one
wake-up channel. `stop()` is idempotent and does not block on the loop.
`is_stopped()` reports the latched state.

`AutonomicGovernor::spawn(self)` and `spawn_with_before_tick(self, F)` move
the governor onto a new thread and return a `GovernorThread`. The thread is
named `autonomic-governor`. `GovernorThread::stop_and_join()` requests the
stop and waits for the thread to exit. After an `Ok` return, no thread for
that loop is running. `join()` is idempotent: the first result is cached and
returned by every later call. An `Err` carries the panic message. Dropping the
handle signals stop without joining.

Host worker threads that need an interruptible sleep between claims can use
`GovernorStop::wait_timeout` on a clone of the signal. AriaMcpKit's own worker
threads are the intended consumer.

**Swift.** `requestStop()` is `nonisolated`, so a host can call it from any
context without awaiting. It is idempotent. `isStopRequested` is `nonisolated`
and reads the latched state. `stop() async` calls `requestStop()`, then awaits
`run()` returning and every in-flight duty `Task`. `run()` keeps its
signature. It exits when a stop is requested, after awaiting the in-flight
duty `Task`s. `inFlightDutyCount` reports duty `Task`s started and not yet
finished. It is `0` after `stop()` returns.

After a stop request, no new duty Task starts. Duties already running are
awaited, never cancelled.

The two ports share the contract in NEURONKIT_SPEC "Governor stop and join".
Every Rust constructor takes the coordinator and handle first and no store
parameter: `new`, `new_with_topology_sink`, and the test constructors
`with_stop_flag_tick_and_pool` and `new_for_testing_with_pool`.

### Governor change watermarks

The graph-centrality duty in both ports and the Swift topology duty read the
change watermark before they load their inputs and store that pre-load value
(NEURONKIT_SPEC "Governor change watermarks"). Swift
`graphCentralityScan(kit:handle:now:)` and `topologySnapshotDuty(...)` keep
their public signatures; the read-before-load order and its test seams live in
internal `graphCentralityScanImpl` and `topologySnapshotDutyImpl`. The Rust
tick captures GLK's change signature before `graph_centrality_duty` runs and
stores it after a successful run (`last_centrality_signature`; Status: in
NeuronKit's governor-gate change, not yet on develop, where the tick still
stores change counts);
`topology_snapshot_duty` compares a fingerprint of the rows and node tree it loaded. Tests:
Swift `GovernorWatermarkOrderTests` (`centralityRecomputesWriteLandingAfterLoad`,
`topologyRecomputesWriteLandingAfterLoad`) and
`GraphCentralityScanCapGateTests`.

Rust `AutonomicGovernor::set_topology_window_ms(&mut self, window_ms: u64)` is a test knob for the topology window
(NEURONKIT_SPEC § 11): default 21 600 000 (6 hours); 0 reads on every moved signature; it also clears the last read
instant. The Swift `topologySnapshotDuty` overloads keep their signatures.
