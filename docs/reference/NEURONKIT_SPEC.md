---
title: NeuronKit Specification
version: 12.6.2
status: active
date: 2026-12-28
description: "5.1.0: GLK 16.1.0 implements the R-284 dreamed-tunnel sink in both ports; REM-ALPHA candidates that pass § 12.5 write dreamed tunnels through that GeniusLocusKit sink instead of proposals; code and tests changed; MINOR. 5.0.1: test cleanup and new coverage in both ports; GLK branch coverage and remaining gaps clarified; drift comments corrected to base-2 (bits); no requirement or public surface change (PATCH). 5.0.0: Swift `deriveBranch` takes a required trailing `now: Date`, forwarded unchanged to GLK with no default, wall-clock read or overload; Rust is unchanged; I-15 records the source-verified stored-row clocks and derive test twins, while Swift promote and merge stored-time twins remain absent; K-811 is not declared closed; MAJOR, a required public parameter (VERSIONING.md § 1.1). 4.0.0: Swift `promoteBranch` and `mergeDrawers` take a required trailing `now: Date`, forwarded unchanged to GLK `glkPromoteBranch` / `glkMergeDrawers` with no default, wall-clock read or fallback (§ 4, I-15); the Rust forwards already carry `now` in epoch milliseconds, unchanged; BUG K-425 is closed at the NeuronKit-to-GLK boundary; the stored-row time downstream of that forward is not yet honoured on the current base (S-282, K-811, owned by LocusKit and GLK, still open); `deriveBranch` is unchanged; MAJOR, a required public parameter (VERSIONING.md § 1.1). 3.1.6: Swift `hybridRecall` forwards an error from its recall-tuning and chest-diversity preference reads unchanged, as Rust forwards its preference read's error (§ 6, C-8); those reads fail only with `estateNotOpen`, which `recall` raises for the same handle, so no Swift test distinguishes them; the § 10 Swift telemetry anchors follow the current lines; no signature change. 3.1.5: § 6 states the hybrid recall call order per port: Rust runs the `recall` verb first, so a stale or quiesced handle fails there, then reads the chest-diversity preference only when the caller has not set the flag and forwards that read's error (`UnderlyingEstateFailure` under the verb `preferenceTable` when the estate has no preference table); Swift reads the recall tuning and the preference before `recall` through `try?`, and the call fails with recall's same `estateNotOpen` while the handle's open state does not change concurrently; no deterministic Swift input tells a defaulted read from a forwarded one; the § 10 Rust telemetry anchors follow the current lines; no contract, code or signature change. 3.1.4: hybrid recall never builds a result from a defaulted provisioned read: the Rust port forwards an error from the chest-diversity preference read, which runs only when the caller has not set the flag; in Swift those reads fail only with `estateNotOpen`, which recall raises for the same handle (§ 6, C-8); C-8 states that hybrid recall itself resolves the estate preference; no signature change. 3.1.3: the Swift `NeuronKitTests` target has a twin of the K-327 gc-sweep test (K-594), paired by name with the Rust test, and both twins assert one signals row pending and none in flight after the sweep; QueueKit and PersistenceKitSQLite are test-only dependencies of that target; the library target is unchanged (B-1); no contract, behavior or signature change. 3.1.2: classification note only. The Rust `GovernorReport` field `graph_analytics_fired` added at 2.2.0 is a breaking change (MAJOR under VERSIONING.md §1.1, S-174), booked MINOR in error; 2.2.0 is not renumbered and the field is carried by 3.0.0 (S-175). No contract, behavior, code, test or signature change. 3.1.1: wording only. Internal attribution names, report filenames and working-label prefixes are removed from the prose; the session-id rule keeps its R-149 and K-79 citations. No contract, behavior, version or ruling change. 3.1.0: R-284 records the dreamed-tunnel write contract as intended, not yet implemented in either port: a REM-ALPHA candidate that passes § 12.5 creates one dreamed tunnel through the GeniusLocusKit dream sink instead of being proposed; an active tunnel for the pair (declared or dreamed) suppresses it; a retired dreamed pair is audited-unretired under the same tunnel id with no new row; a declared tunnel is never touched; no associate step (I-1, B-2, § 12.1, § 12.5, § 12.6, § 12.8). The current code still emits REM-ALPHA candidates as proposals. No code or test changed. 3.0.2: the partial-recall lens is documented as § 7.7 (both ports and the SubstrateML primitive it delegates to); the surface and its behavior are unchanged. 3.0.1: the `mootx01 upgrade` re-key of topology snapshot rows named in 2.5.2 is retired (S-68 amended 2026-10-25, K-580). Rows written under a lowercase estate key are neither re-keyed nor read, and nothing migrates them; the next snapshot finds no previous snapshot under the uppercase key and re-folds (lays out) the map once. No code or test changed. 3.0.0: the 2.6.0 change makes the render limits a required parameter of `distillCluster` / `distill_cluster` in both ports (no default; calls that omit it no longer compile), booked MAJOR per VERSIONING.md §1.1 (K-648); the contract text is unchanged from 2.6.0. 2.6.0 (booked MINOR in error; rebooked 3.0.0, K-648): the distillation lens takes its render limits from the caller (`ReferenceExpansionLimits`, ContextDistillLib) and holds none; nil or None renders no text; ContextDistillLib is a direct dependency of both ports. 2.5.2: topology snapshot reads and writes share the uppercase hyphenated estate UUID with telemetry (K-580, S-68); lowercase rows are re-keyed by `mootx01 upgrade`, without dual-case reads (the re-key was retired in 3.0.1; S-68 amended); twin coverage (K-579), the K-594 gc-sweep test exception and governor anchors are recorded. 2.5.1: governor source anchors re-verified against the current Rust and Swift content; no contract change. 2.5.0: the Rust governor mints its signals lane through GLK `SerialLaneScheduler::for_estate`, so the Rust port has no production PersistenceKit or QueueKit dependency (K-326 closed); registrations are held pending while the lane cannot be minted (R-271); the gc sweep returns stale in-flight signals jobs to new (K-327); K-97 narrowed to the DrawerStore half and open. 2.4.0: production dreaming sinks emit one think event per stored proposal in both ports across ALPHA, event-pump and THETA paths; stored row ids, epoch-second timestamps and the estate UUID case parity note are explicit; sink and governor source anchors verified. 2.3.3: reasoning-surface citations point to the existing SPEC contract ids and scope; no contract change. 2.3.2: the Rust branch forwards' `now` is epoch milliseconds, the unit of LocusKit `Drawer.filed_at`; the 2.3.0 seconds statement was wrong (R-265, K-433). 2.3.1: the Swift GLK verbs' missing time parameter is labelled BUG K-425 (I-15); the Swift promoteBranch Void return is labelled BUG K-426 in INTERFACE; the four Swift refusal tests (terminal and untracked branches) are twinned. 2.3.0: the Rust port forwards branch operations to GeniusLocusKit (`derive_branch` / `promote_branch` / `merge_drawers` in `neuron_kit::branch_ops`); I-15 names both ports' forwards and the epoch-seconds `now` (K-286 closed). 2.2.1: governor source anchors re-pointed after the graph-analytics and HNSW reclaim insertions; no contract change. 2.2.0: both governors run the graph-analytics duty and report the HNSW reclaim (`graphAnalyticsFired` / `graph_analytics_fired`, `hnswReclaimFired` / `hnsw_reclaim_fired`; K-289, K-290). 2.1.0: the Rust estate sinks hold `now` in epoch milliseconds, callers convert once (R-221, K-277); the upstream GLK proposal-row clock note carries K-284; the B-1 divergence notes cite K-97. 2.0.5: the I-2, I-18 and B-1 known-divergence notes cite open defect K-97; source anchors verified. 2.0.4: the Rust THETA drift read retrains without a baseline when the vocabulary read fails, as Swift does (K-96). 2.0.3: INTERFACE-only rewrite to the code's names; SPEC unchanged. 2.0.2: the governor THETA drift gate narrows the vocabulary anchor with a checked conversion; the six Swift error-metric tests and their Rust twins are named in §10.1. 2.0.1: the two unused Swift LocusKit imports are removed; the I-2 import list names the nine that remain. 2.0.0: Rust growth and retrain seams carry errors; the performance-health duty reads through GLK after maintenance releases its locks; session identity is opaque and equality-only. 1.41.0: autonomic writes include bounded housekeeping seams, and the read-only LocusKit exception covers substrate value types; Rust storage-boundary divergences remain open. 1.40.1: Rust recall telemetry converts the caller's epoch milliseconds to epoch seconds at the stamp, matching Swift; no signature change. 1.40.0: reduction candidates use caller-resolved room display names in both ports; Swift requires the parent-node name map. 1.39.0: Rust port parity: a production performance-health duty wired into the governor, the dream and perf_health metrics emitted by both ports, run_cycle_for_kind and the KG fact group cap in Rust, maintenance ages in seconds, and a lowercase hyphenated default session id. 1.38.1: the GeniusLocusKit VerbSurface citation names its Verbs/ folder. 1.38.0: dreaming session ids and telemetry timestamps come from the caller in both ports; the governor injects its session-id source alongside its clock. Behavioral specification for NeuronKit: invariants, conformance requirements, and the contract it guarantees. 1.36.0: the governor centrality and topology duties read their change watermark before loading inputs, in both ports. 1.35.0: the governor gains a stop-and-join contract in both ports (Rust GovernorStop, GovernorThread and spawn; Swift requestStop, isStopRequested and stop()); a stop ends the loop between ticks and never interrupts a tick. 1.22.1: wording only, hedging vocabulary removed from the prose; no contract change. 1.22.2: separated the surviving mathematical distillation lens from inline hydration. 1.25.0: DenseFamilies and WholeRecordDense feature references removed; float lane and dense-fused composition are always-active. 1.26.0: the maintenance engine is three category-scoped checks driven by the GeniusLocusKit maintenance-family standing signals; the governor tick no longer pumps it. 1.29.0 (F11 security-hardening fix): CorpusGrowthProbe.reindex / ThetaBasisRetrainHook.retrain now return a completion Bool; ALPHA/THETA callers advance the vocabulary baseline only on a completed (non-DEGRADED) retrain. 1.34.0: synced to the code in both ports: B-1 text no longer claims the Brain verb surface is not live; consumers list adds AriaMcpKit and the mootx01 app; § 10 lists every emitted metric per port; § 12 status, THETA and performance-health adapters corrected; guarantees the code breaks keep their text with a Known divergence (BUG) note. Earlier, 2.4.1: the estate string in Think events, the VizGraph centrality.score and topology `estate` tags, and the neuronkit.recall.* `estate` tag is uppercase hyphenated in both ports (K-566, S-57); the parity note is removed. The Rust sink, hybrid-recall and governor source anchors point to the current lines. 2.4.0: production dreaming sinks emit one think event per stored proposal in both ports across ALPHA, event-pump and THETA paths; stored row ids, epoch-second timestamps and the estate UUID case parity note are explicit; sink and governor source anchors verified. 2.3.3: reasoning-surface citations point to the existing SPEC contract ids and scope; no contract change. 2.3.2: the Rust branch forwards' `now` is epoch milliseconds, the unit of LocusKit `Drawer.filed_at`; the 2.3.0 seconds statement was wrong (R-265, K-433). 2.3.1: the Swift GLK verbs' missing time parameter is labelled BUG K-425 (I-15); the Swift promoteBranch Void return is labelled BUG K-426 in INTERFACE; the four Swift refusal tests (terminal and untracked branches) are twinned. 2.3.0: the Rust port forwards branch operations to GeniusLocusKit (`derive_branch` / `promote_branch` / `merge_drawers` in `neuron_kit::branch_ops`); I-15 names both ports' forwards and the epoch-seconds `now` (K-286 closed). 2.2.1: governor source anchors re-pointed after the graph-analytics and HNSW reclaim insertions; no contract change. 2.2.0: both governors run the graph-analytics duty and report the HNSW reclaim (`graphAnalyticsFired` / `graph_analytics_fired`, `hnswReclaimFired` / `hnsw_reclaim_fired`; K-289, K-290). 2.1.0: the Rust estate sinks hold `now` in epoch milliseconds, callers convert once (R-221, K-277); the upstream GLK proposal-row clock note carries K-284; the B-1 divergence notes cite K-97. 2.0.5: the I-2, I-18 and B-1 known-divergence notes cite open defect K-97; source anchors verified. 2.0.4: the Rust THETA drift read retrains without a baseline when the vocabulary read fails, as Swift does (K-96). 2.0.3: INTERFACE-only rewrite to the code's names; SPEC unchanged. 2.0.2: the governor THETA drift gate narrows the vocabulary anchor with a checked conversion; the six Swift error-metric tests and their Rust twins are named in §10.1. 2.0.1: the two unused Swift LocusKit imports are removed; the I-2 import list names the nine that remain. 2.0.0: Rust growth and retrain seams carry errors; the performance-health duty reads through GLK after maintenance releases its locks; session identity is opaque and equality-only. 1.41.0: autonomic writes include bounded housekeeping seams, and the read-only LocusKit exception covers substrate value types; Rust storage-boundary divergences remain open. 1.40.1: Rust recall telemetry converts the caller's epoch milliseconds to epoch seconds at the stamp, matching Swift; no signature change. 1.40.0: reduction candidates use caller-resolved room display names in both ports; Swift requires the parent-node name map. 1.39.0: Rust port parity: a production performance-health duty wired into the governor, the dream and perf_health metrics emitted by both ports, run_cycle_for_kind and the KG fact group cap in Rust, maintenance ages in seconds, and a lowercase hyphenated default session id. 1.38.1: the GeniusLocusKit VerbSurface citation names its Verbs/ folder. 1.38.0: dreaming session ids and telemetry timestamps come from the caller in both ports; the governor injects its session-id source alongside its clock. Behavioral specification for NeuronKit: invariants, conformance requirements, and the contract it guarantees. 1.36.0: the governor centrality and topology duties read their change watermark before loading inputs, in both ports. 1.35.0: the governor gains a stop-and-join contract in both ports (Rust GovernorStop, GovernorThread and spawn; Swift requestStop, isStopRequested and stop()); a stop ends the loop between ticks and never interrupts a tick. 1.22.1: wording only, hedging vocabulary removed from the prose; no contract change. 1.22.2: separated the surviving mathematical distillation lens from inline hydration. 1.25.0: DenseFamilies and WholeRecordDense feature references removed; float lane and dense-fused composition are always-active. 1.26.0: the maintenance engine is three category-scoped checks driven by the GeniusLocusKit maintenance-family standing signals; the governor tick no longer pumps it. 1.29.0 (F11 security-hardening fix): CorpusGrowthProbe.reindex / ThetaBasisRetrainHook.retrain now return a completion Bool; ALPHA/THETA callers advance the vocabulary baseline only on a completed (non-DEGRADED) retrain. 1.34.0: synced to the code in both ports: B-1 text no longer claims the Brain verb surface is not live; consumers list adds AriaMcpKit and the mootx01 app; § 10 lists every emitted metric per port; § 12 status, THETA and performance-health adapters corrected; guarantees the code breaks keep their text with a Known divergence (BUG) note."
spec_type: kit
authors: MOOTx01 maintainers
package: NeuronKit
kind: Kit
relates_to:
  - docs/reference/NEURONKIT_INTERFACE.md
  - docs/reference/GENIUSLOCUSKIT_SPEC.md
  - docs/reference/GENIUSLOCUS_ARCHITECTURE_SPEC.md
  - docs/reference/SUBSTRATEML_SPEC.md
  - docs/reference/EIDETICLIB_SPEC.md
  - docs/reference/ENGRAMLIB_SPEC.md
  - docs/reference/LOCUSKIT_SPEC.md
  - docs/reference/COGNITIONKIT_SPEC.md
  - docs/engineering/SYSTEM_ENGINEERING_REFERENCE.md#55-brain-layer-ownership-and-dreaming
  - docs/reference/QUEUEKIT_SPEC.md
purpose: |
  NeuronKit is the subconscious mind of the MOOTx01 substrate: the
  algorithms layer that hosts the autonomic daemons (dreaming,
  maintenance, the audit-chain monitor), the reasoning functions
  (lattice-anchor inference, hybrid recall, MMR diversification,
  context synthesis, branch operations, the migration benchmark,
  tournament ranking, Bradley-Terry strength estimation), and the
  reasoning-lens surface: a taxonomy of substrate-shaped reasoning
  results built on the gated SubstrateML / GeniusLocusKit math
  primitives (structure, topics, preference, prediction). It owns no
  substrate state. Every substrate touch flows through the
  GeniusLocusKit estate verb surface; the one acknowledged exception is
  read-only LocusKit value-type access used to shape reasoning value
  types. The companion INTERFACE document carries the signatures.
---

# NeuronKit Specification

## GLK duty admission boundary (ADR-035)

The existing governor remains the scheduling owner. GLK's fact-extraction and
learned filing duties now consume qualified worker selection, feature/device
preferences and local resource admission before provider invocation. QueueKit
leases/checkpoints remain local. Deferred or resource-denied work retains debt;
a waiting result is not completion. This composition adds no NeuronKit scheduler,
GLK-to-NeuronKit import, platform dependency or duplicate model manager.

`LocalExecutionInput`, `DutyEligibility`, `LocalExecutionReport` and
`PreferredWorkerContext` are implemented GLK contracts, described in the current
[GLK specification](GENIUSLOCUSKIT_SPEC.md) and [interface](GENIUSLOCUSKIT_INTERFACE.md).
Selection stays in GLK with its trusted catalog and source/access policy. The
Apple app supplies actual power/thermal/lifecycle input; Rust supplies matching
pure rules and injectable telemetry. Provider inputs clear on estate close.
Mobile ordinary work requires foreground plus known external power. Explicit
foreground single-source work requires local mode and live admission, remains
bounded, and cannot bypass disable/defer. Background model inference is closed.



The reasoning-lens surface is a first-class settled design: the lens
cluster (keystones, constellation, spreading activation, theme weather,
latent themes, bias, learned preference, anticipation) is specified as a
deliberate taxonomy with a shared construction archetype
(§ 8, "surface-then-sequence"), and both ports realise the full lens
surface (I-2 design law: every surface has both legs).

## § 1: What this package is

NeuronKit is the algorithms layer of the MOOTx01 substrate: the
"subconscious mind." It sits above GeniusLocusKit and offers three
families of function:

- **Autonomic functions.** Background daemons that mine substrate state
  and *propose* changes for human confirmation: the dreaming daemon
  (latent-association discovery, § 3.1), the maintenance daemon
  (four health checks (tombstone grace, quiet-row decay, by-reference
  drift, and the I-3 forbidden-combination scan) plus the audit-chain integrity monitor, § 3.2 / § 3.5).
  Each is a Swift `actor` (a Rust struct in the Rust port) that ticks on
  a schedule and on demand. Their writes are proposals, one cycle diary
  entry and the bounded housekeeping methods enumerated in I-1: recall-trace
  pruning, dreamed-tunnel retirement, cycle markers and enrichment status.
  REM-ALPHA routes gated pairs through the GeniusLocusKit dream sink for
  R-284 dreamed-tunnel create or audited unretire (§ 12.5, § 12.8).
  All writes go through the seam protocols and their production adapters
  (B-1).
- **Reasoning functions.** Pure, on-demand computations: lattice-anchor
  inference (§ 5.1 failure-mode census, C-Det), hybrid recall (RRF + MMR,
  B-6), standalone MMR diversification (§ 2 scope), context synthesis
  (C-9), copy-on-write branch operations (I-15), the migration recall-fidelity
  benchmark (B-7), tournament ranking (I-16), and the Bradley-Terry batch MLE
  ranker (B-5, § 6).
- **Reasoning lenses (§ 7).** Pure, on-demand reasoning *results* shaped
  over the gated SubstrateML / GeniusLocusKit math primitives: the
  structural lenses (keystones, constellation, spreading activation),
  the topic lenses (theme weather, latent themes), the preference lenses
  (representation bias, learned preference), and the prediction lens
  (anticipation). Each lens is a thin NeuronKit shape over a conformance-
  gated primitive that already lived in the lower layer and that nothing
  reasoned with until the lens surfaced it (the surface-then-sequence
  archetype, § 8).

NeuronKit is consumed by CognitionKit (the named-recipe layer), which
sequences daemons, reasoning functions, and lenses into user-facing
recipes; the catalog of shipped recipes is in `COGNITIONKIT_SPEC.md`.
It is also consumed by AriaMcpKit (Swift and Rust: the ARIA surface
constructs and runs the `AutonomicGovernor`, which hosts the dreaming and
maintenance daemons, and calls the topology, preference and timing
functions) and by the Swift `mootx01` app (`mootx01 dream` and the
resident entry point drive the governor and the dreaming daemon).
NeuronKit itself ships no user-facing recipes.

This package is a **Kit**: it manages lifecycle (the daemon actors carry
actor-isolated mutable state across cycles) and composes upstream kits.
Its reasoning engines and lenses are pure and stateless; the autonomic
daemons are the stateful surface.

## § 2: Scope

This specification defines:

- The substrate-access discipline (B-1) and the one acknowledged
  read-only LocusKit value-type exception.
- The dreaming daemon: its seam architecture, the seven-step tick, the
  contrastive-confidence and EWC++ consolidation math, and the
  bounded dreamed-tunnel write and retirement guarantees.
- The maintenance daemon: the four health checks, the audit-chain monitor,
  the category-scoped cycle entry, and the never-remediate structural
  guarantee.
- The reasoning functions: lattice-anchor inference, hybrid recall
  (RRF + MMR), standalone MMR, context synthesis, branch operations,
  the migration benchmark, tournament ranking, and Bradley-Terry.
- **The reasoning-lens taxonomy (§ 7) and the surface-then-sequence
  archetype (§ 8) that governs every lens.**
- Determinism obligations (`now` and `rng_seed` passed in, never
  `Date()` or unseeded randomness in engines).

  `NodeMotionLens.run` / `.anomaly` require caller-supplied `now` and reject
  malformed UUID row IDs with `MOOTx01Error.invalidRowID(rowID:)` before
  reading the estate. `ScenarioProfile.init` requires a caller-supplied
  `profileID`. In both ports the production `EstateDreamingSink` emits one
  `think` event for every stored proposal, including THETA proposals. ALPHA
  writes dreamed pairs rather than proposals and emits no Think event. The event row id is the stored
  proposal id; `ts` is epoch seconds from Swift's cycle `now` or Rust's sink
  millisecond `now` divided by 1000. See § 10.1 for emitter anchors and the
  uppercase hyphenated estate-string rule.
  The Rust governor uses an injectable clock for its run-loop tick and
  maintenance-category closures.

  Dreaming entry points require a caller-owned `sessionID` / `session_id`,
  forwarded verbatim to both cycle-bracket hooks: start before step 1 and end
  after the last write. Rust `EstateDreamingSink` persists that exact id through
  `append_dream_cycle_marker`, and Swift `EstateDreamingSink` persists it through
  `appendDreamCycleMarker`, as the dream-cycle audit marker. An aborted cycle
  has no end marker. Swift `runCycleForKind` and Rust `run_cycle_for_kind`
  use the id only for ALPHA; THETA, BETA and OMEGA ignore it. No default,
  bridge or identity derivation exists in these cycle entry points.

  Swift `bradleyTerry`, `learnedPreference` and `hybridRecall` require `now`.
  Rust `bradley_terry`, `learned_preference` and `compute_preference_scores`
  require `now_epoch_secs`; Rust `hybrid_recall` takes `now: i64` in epoch
  milliseconds for the recall verb and converts it to epoch seconds at the
  telemetry stamp. Every emitted BT update/competitor metric and recall
  latency/candidate/result metric uses that caller instant as `ts` in epoch
  seconds, preserving fractional seconds. Preference wrappers and governor
  preference duties forward the same instant to the fitter.

  The Rust estate sinks hold `now` in epoch milliseconds. `EstateDreamingSink`
  and `EstateMaintenanceSink` take the instant in ms, and each caller converts
  its seconds instant once with `epoch_millis_from_secs`. The dreaming sink's
  `retire_tunnel` keeps taking seconds. The dream write, bracket hooks and
  `update_enrichment_status` convert their own seconds parameter with
  `epoch_millis_from_secs`.

  The Swift and Rust production sinks pass the cycle `now` to GLK `propose(_:_:now:)`
  (`Verbs/GeniusLocusKit+propose.swift:34`), which stamps the stored proposal row's `filedAt` with it. The row and
  the sink's think event carry the same cycle instant.

  Kept clock reads measure elapsed recall latency (Swift and Rust), log
  topology latency, or drive real-time governor sleep deadlines. They do not
  supply computation timestamps. The Swift governor's `clock` default and
  Rust `build_inner` clock default are the sanctioned outermost real-clock
  seams; engines and maintenance closures use the injected source. Beside
  `clock`, Swift `AutonomicGovernor.init` accepts `sessionIDSource`, defaulting
  to `{ UUID().uuidString.lowercased() }`. Rust `with_session_id_source` injects
  an `Arc<dyn Fn() -> String + Send + Sync>`, whose `build_inner` default is
  `Arc::new(|| Uuid::new_v4().hyphenated().to_string())`, the same lowercase
  hyphenated form Swift produces. These are the sanctioned outermost
  real-identity defaults. Each dreaming call in a tick invokes its
  source once; timer and event calls in the same tick receive separate ids.

  A session id is opaque, lowercase and hyphenated in 8-4-4-4-12 form
  (R-149: “opaque, lowercase and hyphenated”). It is matched by equality
  only; nothing parses it (K-79).
- The conceptual error model.
- Cross-port (Swift / Rust) conformance obligations, including the
  obligation that **both ports realise the full lens surface**.

This specification does NOT define:

- API signatures: those live in `NEURONKIT_INTERFACE.md`.
- The estate verb surface, branch COW mechanics, or the Brain-layer
  adapter that binds the daemon seams to live verbs: those are
  GeniusLocusKit's (`GENIUSLOCUSKIT_SPEC.md`).
- **The gated math primitives the lenses surface (eigenvalue
  centrality, Louvain community detection, random-walk-with-restart,
  NMF, exponential decay, the action-outcome matrix + Wilson bound, and
  the Bradley-Terry MLE) those are SubstrateML's / GeniusLocusKit's**
  (`SUBSTRATEML_SPEC.md`, GLK matrix tier). NeuronKit shapes their
  inputs and outputs; it does not own the math.
- The linguistic pipeline (tokenize, normalize, stem, gazetteer-match,
  classify, resolve): that is EideticLib's (`EIDETICLIB_SPEC.md`).
- The Hamming distance primitive: that is EngramLib's
  (`ENGRAMLIB_SPEC.md`).
- Storage, SQL, and the `Drawer` schema: those are LocusKit's
  (`LOCUSKIT_SPEC.md`).
- User-facing recipes and the estate-side sequencing that derives each
  lens's input from a live estate: those are CognitionKit's
  (`COGNITIONKIT_SPEC.md`).
- The analytics capabilities (`associationRuleMining`,
  `formalConceptAnalysis`) that CognitionKit declares as gated
  `NeuronKitCapability` cases: the computation engines
  (`AssociationRuleMining`, `BoundedConceptMiner`) are SubstrateML's,
  the capability names belong to CognitionKit's gate vocabulary, and
  NeuronKit neither owns nor wraps them.

## § 3: Position in the kit family

```
EideticLib   EngramLib   SubstrateML (gated math)   LocusKit (read-only value types)
     ▲            ▲              ▲                          ▲
     │            │              │                          │
   GeniusLocusKit (estate verb surface; branch COW; Brain layer; matrix tier)
     ▲
   NeuronKit   ← composes all of the above; daemons + reasoning functions + lenses
     ▲
   CognitionKit   (named recipes — ships and sequences the lens surface)
```

**Depends on:** EideticLib (text-to-anchor `lookup`), EngramLib
(Hamming `distance` for MMR), SubstrateML (the gated reasoning-lens math
primitives, centrality, communities, random-walk, NMF, decay,
action-outcome matrix, Bradley-Terry), GeniusLocusKit (the
`EstateHandle`, the nine estate verbs, branch COW verbs,
`ExternalCorpus`, `AuditChainVerifier`, and the matrix-tier `MatrixNMF`),
and LocusKit (read-only substrate value types including `Drawer`,
`DiaryEntry`, `Tunnel`, `KGFact` and their value-state accessors, the B-1
exception, I-2). Both ports also
depend on LatticeLib (the UAX #29 tokeniser and HMM tagger used by the
distillation feature extractor), SubstrateTypes (HLC, row and
fingerprint types) and IntellectusLib (self-report telemetry, § 10). Both
ports also depend directly on ContextDistillLib, for the `ReferenceExpansionLimits`
type that the distillation lens takes from its caller and passes to the pipeline.
The Rust port has no production dependency on PersistenceKit or QueueKit:
the governor mints its signals lane through GLK `SerialLaneScheduler::for_estate`
(B-1; K-326 closed). PersistenceKit and QueueKit are Rust dev-dependencies for tests.
The Swift `NeuronKitTests` target declares QueueKit and PersistenceKitSQLite as
test-only dependencies, alongside its PersistenceKit in-memory fixture: the Swift
twin of the K-327 gc-sweep test (K-594) needs a SQLite estate with a queue sibling
to seed a stale in-flight signals row. The Swift library target declares neither,
so no production code path gains a QueueKit or PersistenceKitSQLite dependency (B-1 holds).

**Consumed by:** CognitionKit, AriaMcpKit, and the Swift `mootx01` app.
CognitionKit ships and sequences the lens surface into named recipes; the
`RecipeCatalog` enumerates the shipped recipes (`COGNITIONKIT_SPEC.md`).
AriaMcpKit (Swift and Rust) constructs and runs the `AutonomicGovernor`
and calls the topology, preference and timing functions; the `mootx01`
app drives the governor and the dreaming daemon (`mootx01 dream`). The
lenses exist to be sequenced, and the surface is contracted so the Swift
and Rust ports converge.

## § 4: Invariants

**I-1 (autonomic writes are limited to proposals, diary and housekeeping):**
an autonomic daemon emits proposals (via the estate `propose` verb in
production) and exactly one cycle diary entry through its write seam.
The only additional write methods are bounded housekeeping: the dreaming
sink prunes stale recall traces, retires unreinforced dreamed tunnels
(REM-OMEGA, § 12.8), and appends start/end cycle audit markers; the
maintenance sink updates enrichment status after a Q-ID retry (§ 5.1),
to `qidCompleted` when resolved or `qidProposed` after filing an unresolved
retry's enrichment proposal. No general substrate-write method is exposed.

R-284 permits two bounded housekeeping writes: creating one dreamed tunnel for a
gated REM-ALPHA pair, and audited unretire of that pair's retired dreamed
tunnel (§ 12.8). REM-ALPHA routes passing pairs through the dreaming seam to
the GeniusLocusKit dream sink in both ports.

The complete write seams in both ports are:

| Seam | Swift method | Rust method | Production binding |
|---|---|---|---|
| `DreamingProposalSink` (Swift `Dreaming/DreamingDaemon.swift`; Rust `rust/src/dreaming_cycle.rs`) | `propose(_:now:)` | `propose` | GLK `propose(_:_:now:)` (both ports; the cycle `now` stamps the stored row); Swift event uses cycle `now`, Rust sink takes `now` at construction |
| | `writeDreamedTunnels(_:changedBy:now:)` | `write_dreamed_tunnels` | GLK `writeDreamedTunnels` / `EstateCoordinator::write_dreamed_tunnels` (REM-ALPHA, R-284) |
| | `recordCycleDiary(_:now:)` | `record_cycle_diary` | GLK `addDiaryEntry(in:_:now:)` / `add_diary_entry`; Swift passes the cycle `now`, Rust its construction `now` |
| | `pruneRecallTraces(olderThan:)` | `prune_recall_traces` | GLK `pruneRecallTraces` / `prune_recall_traces` (post-cycle recall-trace cleanup) |
| | `retireTunnel(id:changedBy:now:)` | `retire_tunnel` | GLK `retireTunnel` / `retire_tunnel` (REM-OMEGA, § 12.8) |
| | `dreamCycleWillStart(sessionID:now:)` / `dreamCycleDidEnd(sessionID:now:)` | `dream_cycle_will_start` / `dream_cycle_did_end` | GLK `appendDreamCycleMarker` / `append_dream_cycle_marker` (audit markers bracketing a cycle) |
| `MaintenanceProposalSink` (Swift `Maintenance/MaintenanceProposalSink.swift:26`; Rust `rust/src/maintenance_cycle/maintenance_proposal_sink.rs:15`) | `propose(_:now:)` | `propose` | GLK `propose` / `EstateCoordinator::propose` for drawer targets (decay, tombstone, enrichment); GLK `proposeSystemState` / `EstateCoordinator::propose_system_state` for audit-integrity and by-reference-drift proposals (§ 5.1 port-parity note; Orc #45169) |
| | `recordCycleDiary(_:now:)` | `record_cycle_diary` | Swift GLK `addDiaryEntry(in:_:now:)`; Rust GLK `add_whole_diary_entry` |
| | `updateEnrichmentStatus(...)` (`Maintenance/MaintenanceProposalSink.swift:51`) | `update_enrichment_status` (`rust/src/maintenance_cycle/maintenance_proposal_sink.rs:25`) | GLK `updateEnrichmentStatus` / `update_enrichment_status` (§ 5.1: resolved → `qidCompleted`; unresolved proposal filed → `qidProposed`) |

The housekeeping methods are part of I-1, not a general action surface.
Recall-trace pruning is retention cleanup; REM-OMEGA retirement is reversible
and limited to unreinforced dreamed tunnels, never declared tunnels (§ 12.8).
The R-284 creation and unretire are limited to dreamed tunnels for a pair that
passes the § 12.5 gate with no active tunnel for the pair, and never touch a
declared tunnel.
Cycle markers are audit bookkeeping. Enrichment-status updates preserve all
provenance bits outside the enrichment-status field (§ 5.1). Production
adapters remain subject to B-1.

Maintenance aging: both ports turn the cycle's `now` into one whole epoch
millisecond through SubstrateTypes' conversion (Swift `EpochMillis.from(now)`,
Rust the reader's `now_epoch_ms`) and age every maintenance row from that
millisecond; the reader reports ages in whole seconds. The OMEGA and
recall-trace prune cutoffs are epoch milliseconds computed from the same
millisecond, so a cycle ages and prunes by one rule in both ports.

**I-2 (read-only LocusKit value-type exception):** NeuronKit may import
LocusKit to reference read-only substrate value types, including `Drawer`,
`DiaryEntry`, `Tunnel` and `KGFact`, related recall-frame / recall-trace
values and value-state enums, when shaping reasoning inputs and results.
Read-only field and adjective-state accessors (`isCurrentlyBelieved`,
`adjectiveSensitivity`, `exportability`, for example) are permitted.
This is the single acknowledged exception to B-1. It permits no LocusKit
verb call, SQL or storage handle; substrate I/O must use the GeniusLocusKit
surface. (See B-1.)

The nine Swift LocusKit imports reach only value types and their read-only
fields/accessors: `BenchmarkAlgorithm.swift:12`,
`ContextSynthesizer.swift:16`, `Dreaming/RewardSource.swift:27`,
`Governor/AutonomicGovernor.swift:4`,
`Governor/GraphCentralityProducer.swift:3`,
`Governor/PreferenceProducer.swift:3`, `HybridRecall.swift:47`,
`Maintenance/EstateMaintenanceReader.swift:3`,
`Reduction/ReductionSignals.swift:29` (all under `Sources/NeuronKit/`).
Calls through GeniusLocusKit's public surface are governed by B-1, not by
this value-type exception.

**I-3 (forbidden-combination discipline):** a drawer may not be both
`secret` AND publicly exportable. The maintenance daemon scans every live
Cluster-A drawer for this (§ 5 B-4a) and proposes a discipline-violation
remediation; the substrate, not NeuronKit, owns the constraint (LocusKit
§ 6.1). NeuronKit's copy of the predicate differs from the substrate's I-22
check in one place: an undeclared sensitivity raw reads as `secret` (the
downward adjective decode, LocusKit `Drawer+AdjectiveAccessors.swift:38-40`),
so NeuronKit flags a row the substrate admits.

**I-15 (parent never modified by branch derivation):** deriving a COW
branch never mutates the parent estate. The guarantee lives in the
GeniusLocusKit substrate; NeuronKit's branch wrappers are thin forwards
and add no second place the guarantee could drift. (GeniusLocusKit
C-10.) Both ports carry the forwards: Swift `NeuronKit.deriveBranch` /
`promoteBranch` / `mergeDrawers` (`Sources/NeuronKit/BranchOps.swift`) and
Rust `derive_branch` / `promote_branch` / `merge_drawers` (module
`neuron_kit::branch_ops`, `rust/src/branch_ops.rs`). The Rust forwards take
`now` as an `i64` in epoch milliseconds (the unit of LocusKit `Drawer.filed_at`, `packages/kits/LocusKit/rust/src/drawer.rs:25`), and pass GLK's
`BranchError` through unchanged.

**Clock at the NeuronKit-to-GLK boundary (5.0.0):** Swift `deriveBranch`,
`promoteBranch` and `mergeDrawers` take a required trailing `now: Date`, with
no default, and forward it unchanged to their GLK verbs. NeuronKit reads no
wall clock and has no fallback or overload on these paths. Rust's three forwards
likewise pass `now: i64` unchanged. GLK 15.0.0 adopts LocusKit 8.0.0
capture-now. BUG K-425 is closed at the NeuronKit-to-GLK boundary.

**Stored-row clocks:** derivation copies each source row's `eventTime` and
captures it at `now` (`packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/Branches/EstateBranch.swift:197-209`).
Promotion and merge likewise copy `eventTime` and forward `now` to mode-aware
capture (`packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/Verbs/GeniusLocusKit+glkPromoteBranch.swift:138-145`
and `Verbs/GeniusLocusKit+glkMergeDrawers.swift:149-156`), which forwards it through row-only capture
(`packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/Intake/GeniusLocusKit+captureWithMode.swift:92`,
`packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/Verbs/GeniusLocusKit+capture.swift:41-46`).
LocusKit stores `filedAt: now` and `eventTime: frame.eventTime ?? now`
(`packages/kits/LocusKit/Sources/LocusKit/EstateVerbs.swift:201-211`). Swift
`deriveBranchStampsSnapshotRowsWithGivenNow` twins Rust
`derive_branch_stamps_snapshot_rows_with_given_now`; Swift stored-time twins
for promote and merge do not yet exist, though Rust has them. S-282 and K-811
are not declared closed by this change.

**I-16 (tournaments never auto-promote):** `runTournament` performs zero
substrate writes and never calls a branch-promotion verb. Its `winner`
is advisory only. Promotion is a separate, human-initiated GeniusLocusKit
verb (`glkPromoteBranch`).

**I-17 (lenses own no math):** every reasoning lens (§ 7) is a *shape*
over a gated primitive owned by SubstrateML or the GeniusLocusKit matrix
tier. A lens never re-implements centrality, community detection, the
random walk, NMF, decay, the Wilson bound, or the Bradley-Terry MLE: it
shapes the substrate into the primitive's input and the primitive's
output into a reasoning result. A lens that reaches into bit arithmetic
or matrix math the lower layer already owns is non-conformant. (See § 8.)

**I-18 (lenses are pure and side-effect-free):** every lens is a
deterministic function of its explicit inputs. A lens issues no estate
verb, writes nothing, and reads no substrate state beyond the arguments
it is handed (the estate-side derivation that gathers those arguments is
CognitionKit's, not the lens's). A lens that touches an estate handle is
non-conformant. (Consistent with B-3.)

Known divergence (BUG, K-97): `NodeMotionLens.run` and `NodeMotionLens.anomaly`
take a `GeniusLocusKit` and an `EstateHandle` and read the node's audit
entries through `kit.nodeAuditEntries`
(`Sources/NeuronKit/Lenses/NodeMotion.swift:188`, `:199`, `:206`). § 7.6
and C-18 carve these two Swift-only entry points out of the parity
obligation, but I-18 itself carries no such exception; the pure `fold` and
`classify` functions are the conformant lens surface.

## § 5: Behavioral contracts

**B-1 (substrate access discipline):** NeuronKit never executes SQL and
never calls LocusKit, SynapseKit, CorpusKit, PersistenceKit, or QueueKit
write APIs directly. The GeniusLocusKit estate verb surface is the only
substrate boundary. EngramLib (`distance`), EideticLib (`lookup`), and
SubstrateML (the gated lens primitives) are typed-math / lookup
dependencies with no substrate, SQL, or estate access, consistent with
B-1. The one acknowledged exception is the read-only LocusKit value-type
access in I-2. The daemons depend on NeuronKit-owned **seam protocols**
(`DreamingProposalSink`, `MaintenanceProposalSink` and their reader
counterparts; the sink methods are tabulated under I-1). The production
adapters `EstateDreamingSink` / `EstateDreamingReader` and
`EstateMaintenanceSink` / `EstateMaintenanceReader` bind those seams to
the live GeniusLocusKit verb surface: `propose`, `proposeSystemState`, `addDiaryEntry`,
`pruneRecallTraces`, `retireTunnel`, `writeDreamedTunnels`, `appendDreamCycleMarker` and
`updateEnrichmentStatus` in Swift, the matching `EstateCoordinator`
methods in Rust. The daemon cores reference substrate
*value* types and call only the seam methods. The Swift governor ticks
standing signals through GLK `signalTick`, whose scheduler and queue GLK
mints internally (`SignalAPI.ensureScheduler`).

Rust port: the governor mints its signals lane through GLK
`SerialLaneScheduler::for_estate` (K-326), and PersistenceKit and QueueKit
are not production dependencies. The Rust policy stores read and
write the manifest through GLK `meta` / `set_meta`, and the governor's
watermark counts read GLK `all_drawers` / `all_tunnels` /
`recall_kg_facts_background` (the gate-free background form of
`recall_kg_facts`).
The Rust maintenance sink writes drawer-target proposals through GLK
`propose`, audit-integrity and by-reference-drift proposals through GLK
`propose_system_state`, the cycle diary through GLK `add_whole_diary_entry`
and the enrichment flip through GLK `update_enrichment_status`
(`rust/src/estate_maintenance_sink/maintenance_proposal_sink_for_estate_maintenance_sink.rs`;
§ 5.1 port-parity note).

**B-2 (proposals are not actions):** every autonomic function that
detects something needing human attention emits a `ProposeFrame`; it
never applies the proposed change. REM-THETA proposes associations; REM-ALPHA
routes gated pairs to the GeniusLocusKit dream sink for dreamed-tunnel creation
or audited unretire under R-284 (§ 12.6, § 12.8), not as proposals. The
maintenance daemon proposes remediations but never remediates (its sink
has no expunge, withdraw or general-purpose mutate method).

The bounded housekeeping methods in I-1 are separate from applying a
proposed change: recall-trace pruning and start/end cycle audit markers,
REM-OMEGA retirement of unreinforced dreamed tunnels (§ 12.8), the
R-284 dreamed-tunnel create and unretire (§ 12.5, § 12.8), and the
maintenance Q-ID retry's enrichment-status update (§ 5.1). A resolved
retry sets `qidCompleted`; an unresolved retry files an enrichment proposal
and sets `qidProposed`. Proposal acceptance and Q-ID assignment remain
separate from that status move (§ 5.1). These housekeeping methods do not
grant Tunnel creation beyond the R-284 dreamed-tunnel write, or
remediation authority.

**B-3 (reasoning functions and lenses have no autonomic side effects):**
the reasoning functions and the lenses read their inputs, compute, and
return. The sole documented substrate touch among the reasoning
functions is the migration benchmark (B-7) and tournament ranking
(I-16), which issue ONLY the read-only `BranchHandle.recall(_:now:)`,
passing the caller's now, and no write verb. Context synthesis (C-9) reserves its `estate` parameter
and touches it not at all. The lenses (§ 7) touch no estate at all
(I-18).

**B-4 (autonomic idempotency):** re-running a daemon over unchanged
state emits no duplicate proposals. Each daemon keeps an actor-isolated
set of already-proposed candidate keys; a key already proposed in a
prior cycle is suppressed and counted. REM-THETA removes a key from the
set once its pair has an active tunnel in THETA's suppression input
(§ 12.5); the tunnel then suppresses the pair, and the pair can be
proposed again only after that tunnel retires.
A key enters the set only when its proposal is written (Kong #45142
finding 1). A refused or failed proposal (for example GLK refusing on a
quiesced or draining estate) leaves the key unrecorded and, on the
Q-ID-unresolved path, the drawer's status unflipped (it stays `qid_pending`
and counts as `qid_still_pending`); the next cycle files it again. Port
difference: a refused propose ends the Swift cycle (no diary that cycle;
later decisions wait for the next cycle), while Rust records the error in
`write_errors` and continues the cycle. Both ports satisfy B-4; a later
order should close the difference by making Swift continue like Rust.

**B-4a (category-scoped maintenance):** the maintenance engine runs four
checks, tombstone grace (tombstoned rows older than
`tombstoneGraceSeconds`), quiet-row decay (live Cluster-A rows untouched for
longer than `decayWindowSeconds`, accepted rows excluded: an accepted memory
is audit-grade, so age alone never proposes decaying it, while an explicit
decay through the verb surface stays possible),
by-reference drift (LearnedReference rows
whose source drift is at or above `byReferenceDriftThreshold`) and the
forbidden-combination scan (invariant I-3): every live Cluster-A drawer,
accepted included, that is secret AND public is proposed once as a discipline
violation (key `discipline|<id>`); the scan reads the whole estate on every
call, whatever categories are selected.
`MaintenanceDaemon.triggerMaintenanceCycle(now:categories:)` /
`MaintenanceDaemon::run_cycle_scoped(now, reader, sink, categories)` run
only the selected categories: an unselected category contributes no
candidates (two active-drawer reads run on every call: the whole-estate read
for the I-3 scan and the bounded read for decay and Step 5.9), while the
audit-chain monitor runs on its audit-check cadence (§ 9 C-4) and the
Q-ID-pending retry and the cycle diary entry run on every call. `triggerMaintenanceCycle(now:)`
/ `run_cycle` and `pump(now:)` run all three. The governor tick does not pump
the maintenance daemon: the three GeniusLocusKit maintenance-family standing
signals (`maintenance-daemon` hourly → tombstone, `decay-sweep` daily →
decay, `by-reference-validity` weekly → by-reference) are the engine's only
cadence, each registered only while the estate's `maintenance` preference is
on. `GovernorReport` carries no maintenance field.

**B-5 (deterministic engines):** NeuronKit computations must be deterministic
functions of explicit inputs. Callers supply `now` to the daemon `pump`/`trigger`
methods, benchmark, tournament and dreaming/maintenance cycles; the governor
injects its configured clock and session-id source. Dreaming callers own the
cycle-bracket identity; telemetry timestamps use the caller instant (§ 2).
Elapsed-latency measurements and real-time sleep deadlines remain clock reads.
The dreaming and maintenance sinks pass the cycle `now` to GLK `propose`, which stamps the proposal row with it,
and to GLK `addDiaryEntry` as the caller's instant, which seeds the estate clock only when that call builds the
handle's diary store; the diary row keeps the entry's `filedAt`, which the daemons set to the cycle `now`.
Any lens with a randomised primitive (spreading activation's restart
walk, latent themes' NMF seeding) takes an explicit `rng_seed`/`seed`
and is a pure function of it: never a clock-derived seed. There is no
unseeded randomness and no hash-order iteration that reaches the output:
ties break on stable keys (input index, ascending ID string, ascending
label, ascending node index, geometric-mean-normalised strength), so the
Swift and Rust ports agree bit-for-bit on shared vectors.

**B-6 (hybrid recall is bounded by the verb surface):** the `recall`
verb returns a single ordered `[Drawer]` (its internal RRF over the BM25
and vector lists is drained inside the GeniusLocusKit boundary). The
hybrid-recall wrapper therefore runs the RRF math over a degenerate
(L₁ == L₂) input and applies MMR using a deterministic, vector-free
shingle-Jaccard proxy: actual embedding similarity is not reachable
under B-1. The tuning knobs (`bm25Weight`, `vectorWeight`, `rrfK`,
`mmrLambda`) are preserved so the day the verb surface exposes separate
lexical and semantic lists, only the fan-in changes.

**B-7 (the migration benchmark is zero-tolerance for silent loss):**
`benchmark`'s `notFoundInBranch` set lists concepts present in the
origin corpus but absent from branch recall. A conforming migration
yields an empty set; any non-empty value disqualifies the branch from
tournament ranking downstream (the C-13 gate, applied before scoring).

**B-8 (lenses are total over edge inputs):** every lens returns an empty
or neutral result for a degenerate input rather than throwing, an empty
node/label/observation set, a `k`/`top_k` of zero, an out-of-range seed,
a zero-length walk. The single exception is `learnedPreference`, which
forwards the Bradley-Terry fitter's typed errors (§ 6) and otherwise
shrinks toward neutral via the anchor-baseline reduction (§ 7.3). Edge
totality is a conformance obligation, not a convenience (C-16).

### § 5.1: Q-ID-completion terminal workflow (enrichment pipeline)

**The gate:** every Q-ID that enters the maintenance daemon's
enrichment retry must reach a terminal, either resolved into a concrete
Q-ID by an implemented path, or moved into a real completed workflow that
obtains the missing data and then resolves it. **No durable pending state
is allowed.** Passive `qid_pending` that survives a cycle is debt; only a
real runtime substrate-write failure (after the workflow exists) may leave
a row pending, and that is retried next cycle.

**Failure-mode census** (derived from `EideticLib.lookup` →
`FDC.encodeAnchor`, mirrored in `NeuronKit.inferLatticeAnchor`):

| Mode | Inference condition | Initial status | Terminal |
|------|---------------------|----------------|----------|
| A | code resolved, Q-ID resolved | `qidCompleted` (2) | resolved: no action |
| B | code resolved, no Q-ID | `qidPending` (1) | retry resolves it if a newer canon is in effect; otherwise re-inference is deterministic, so the daemon files an enrichment proposal and moves the drawer to `qidProposed` (4); acceptance → `qidCompleted` |
| C | unresolved (code empty) | `none` (0) | capture-path concern (initial classification): never enters the daemon's `qidPending` scan; the daemon's proposal route applies if such a row is ever surfaced as pending |

**The terminal in-workflow state** is `EnrichmentStatus.qidProposed`
(raw 4, provenance bits 36-41). It is NOT re-picked by `qidPendingDrawers`
(that scan filters `== qidPending`), so a proposed row leaves the retry
backlog. The acceptance path
(`GeniusLocusKit.resolveEnrichmentProposal`) writes the human/agent-
supplied Q-ID into the drawer's anchor and flips the status to
`qidCompleted` (2): two atomic, audited writes.

**Pipeline contract** for the whole workflow:

| Field | Value |
|-------|-------|
| Owner | maintenance daemon (`MaintenanceDaemon.runCycle` step 5.5) files the proposal; the GeniusLocusKit acceptance surface (`resolveEnrichmentProposal`) completes it |
| Code path | NeuronKit `MaintenanceDaemon` (Mode-B branch) → GeniusLocusKit `propose` (kind `.enrichment`) + `updateEnrichmentStatus(→qidProposed)`; acceptance: GeniusLocusKit `resolveEnrichmentProposal` → `Estate.reanchorAnchor` (Q-ID into anchor) + `Estate.mutateProvenance` (→qidCompleted) |
| Data | `EnrichmentStatus.qidProposed` (raw 4) on all four enum mirrors; vocabulary gate legal values permit raw 4; `ProposalKind.enrichment` |
| Trigger | autonomic: the maintenance daemon's per-cycle retry batch; acceptance triggered by a human/agent confirming the proposal |
| Conformance | Both ports: unresolved drawers reach `qidProposed`, and no cycle ends with a durable-pending row. The acceptance path writes the Q-ID, flips the status, preserves other provenance bits, and throws on an absent drawer |
| Terminal state | RESOLVED → `qidCompleted`; UNRESOLVED → `qidProposed` (in-workflow) → acceptance → `qidCompleted`. Never durable `qidPending` (except a real runtime write failure, retried next cycle) |

**Port-parity note:** the daemon completion branch, the enums, the
vocabulary gate, and `ProposalKind.enrichment` are mirrored Swift+Rust.
The GLK acceptance method has a Rust twin,
`EstateCoordinator::resolve_enrichment_proposal`
(GeniusLocusKit `rust/src/brain/enrichment_resolve.rs`), whose callers are tests
only (R-227), and the status write has one in `update_enrichment_status`
(`rust/src/brain/update_enrichment_status.rs`). The Swift retry read
`qidPendingDrawers` has its Rust peer in the maintenance reader, which builds
the scan's `qid_pending_drawers`
(`rust/src/estate_maintenance_reader/build_scan.rs:139`). The Rust
maintenance adapter `EstateMaintenanceSink` writes the enrichment flip through
GLK `update_enrichment_status` and drawer-target proposals (decay, tombstone,
enrichment) through GLK `propose`, as Swift does; GLK assigns those proposals'
ids and stamps its default axes. Audit-integrity proposals (Swift kind
`.other("audit_integrity")`, Rust label `other:audit_integrity`, targets
`audit-break-<tag>` / `audit-rejected-<n>`) and by-reference-drift proposals
target the estate's own state; both ports file them through GLK's
system-state proposal, Swift `GeniusLocusKit.proposeSystemState(_:_:now:)`
and Rust `EstateCoordinator::propose_system_state` (Orc #45169). GLK stores
the row with id `maintenance-<epochMillis(now)>-<target>` (same in both
ports), anchor UDC 005, state Pending, operational kind from GLK's kind map
(NewTunnel for both `Other` and `ByReferenceDrift`), target type SystemState,
confirmation Human, generated-by DreamingDaemon, confidence High, filed at
`now`. A same-target id collision in the same millisecond is GLK's
duplicate-id error: a refused proposal, filed again next cycle (B-4). Both terminal primitives, anchor write
(`reanchor_gated`) and provenance flip (`mutate_provenance`), exist on
both ports of LocusKit, so the terminal is reachable in either port.

## § 6: Error model (conceptual)

NeuronKit's reasoning surface is mostly total: edge inputs (empty
candidate lists, `k <= 0`, empty corpora, empty lens inputs) return
empty / neutral results rather than throwing. Typed errors cover the
Bradley-Terry fitter and its preference-lens caller, plus malformed UUID
row IDs passed to the Swift node-motion estate readers. These share
NeuronKit's `MOOTx01Error` enum per the project convention (one typed error
enum per owning module, never optionals plus logging).
Daemon and branch operations, and hybrid recall, surface upstream
GeniusLocusKit verb errors unchanged.

The two ports order hybrid recall's estate calls differently. The Rust
`hybrid_recall` calls the `recall` verb first and returns its
`VerbDispatchError` before any preference read, so a stale or quiesced
handle fails there with GeniusLocusKit's `EstateNotOpen` or
`EstateQuiesced`. Only after `recall` succeeds, and only when the
caller's `chest_diversity` is false, does it read the estate preference
`chest_recall_diversity` (GeniusLocusKit `provisioned_preference`), and
it returns that read's `VerbDispatchError` unchanged, never taking it as
off. With the handle already accepted by `recall`, that read fails with
`VerbError::UnderlyingEstateFailure { verb: "preferenceTable" }` when the
estate has no preference table. The Rust port does not read the
provisioned recall tuning.

The Swift `hybridRecall` reads the provisioned recall tuning
(`provisionedRecallTuning(for:)`) and the preference
(`provisionedPreference(_:for:)`, only when the caller's `chestDiversity`
is false) before its `recall` verb, and forwards an error from either
read unchanged, as the Rust port forwards its preference read's error.
Those reads fail only with `estateNotOpen`, and the `recall` that follows
raises the same `estateNotOpen` for the same handle (a quiesced handle
passes both reads and fails at `recall` with `estateQuiesced`), so no
Swift test distinguishes a forwarded read error from recall's own; the
Rust test `hybrid_recall_preference_read.rs` covers the forwarding.

An absent or malformed stored value reads as its default inside
GeniusLocusKit; that is GeniusLocusKit's contract, not an error NeuronKit
sees.

The dreaming policy read tells a failed read from an absent policy in both ports: Swift's
`EstateManifestDreamingPolicyStore` load throws GLK's error, and Rust's `DreamingPolicyStore::try_load_policy`
returns `Err(DreamingPolicyLoadError)` for a GLK error (kept typed, unchanged) or a poisoned coordinator. An absent
value, or one that does not decode, reads as no policy (Swift nil, Rust `Ok(None)`) and the daemon uses
`DreamingPolicy::default()`.

| Category | Trigger | Recovery posture |
|---|---|---|
| Self-pairing (`selfPairing`) | A `PairwiseOutcome` has `winner == loser`: a malformed tally, not a quantity-zero record. (`learnedPreference` raises this only if a room is literally named the baseline sentinel.) | Abort the fit; surface so the caller corrects tally construction. Never silently dropped. |
| Disconnected comparison graph (`disconnectedComparisonGraph`) | The directed win graph is not strongly connected, so the BT MLE is not finite (a competitor never wins, or never loses, or a group is uncompared). | Abort the fit; finite confidence intervals cannot be represented for a non-finite estimate. **Note:** `learnedPreference`'s anchor-baseline reduction (§ 7.3) makes the graph strongly connected by construction, so the preference lens cannot raise this case. |
| Verb error (forwarded) | A branch op, benchmark, daemon proposal, maintenance scan read, or hybrid recall (its `recall` verb, its preference read (in Rust after a successful `recall`), or in Swift its recall-tuning read) hits a stale handle or a verb the estate's backing does not serve (GeniusLocusKit's `estateNotOpen`, `VerbError.notSupportedByEstate`, `VerbError.underlyingEstateFailure`). NeuronKit defines none of these cases. | Forwarded unchanged from GeniusLocusKit; the caller retries or aborts per the verb's contract. Neither port's hybrid recall returns a result built from a defaulted read (see above). The Rust maintenance scan reads once before the first step, so a failed GLK read's error returns before any step runs; Swift reads step by step and throws it from the `try await` read that failed, after the steps before that read. Either way no step runs after the failed read. An estate closed or quiesced before the cycle fails the first read in both ports, so neither files anything. The Swift dreaming and maintenance sinks rethrow; the Rust sinks record the error in `write_errors` and the cycle continues. |
| Too many competitors (`tooManyCompetitors`) | `learnedPreference` exceeds its 200-room bound. | Abort before the fit. The governor's preference duty caps its candidate rooms before calling (§ 7.3); `learnedPreference` keeps the throw for direct callers. |
| Invalid row ID (`invalidRowID(rowID:)`) | Swift `NodeMotionLens.run` or `anomaly` receives a row ID that cannot be parsed as a UUID. | Reject before `kit.nodeAuditEntries`; the caller supplies a valid UUID string. No random identity fallback. |

Rust version note: the Rust version models the three fitter errors as a
crate-local `TournamentError` enum (`SelfPairing`,
`DisconnectedComparisonGraph`, `TooManyCompetitors`) rather than a shared
`MOOTx01Error` name. The fitter cases and their triggers match;
`invalidRowID` is Swift-only because Rust has no GLK-bound node-motion
reader. The fitter *type name* differs across ports (documented drift:
see § 9 C-6 and INTERFACE § 4). This is the
**only** sanctioned cross-port type-name divergence; everything else,
including the entire lens surface, must agree in both name and value.

## § 7: The reasoning-lens taxonomy

A reasoning lens turns one gated lower-layer math primitive into one
substrate-shaped reasoning result. Lenses are grouped by the cognitive
question they answer. Every lens obeys I-17 (owns no math), I-18 (pure,
no estate touch), B-5 (deterministic, explicit seed where randomised),
and B-8 (total over edge inputs). The estate-side derivation that builds
each lens's input from a live estate is CognitionKit's, not NeuronKit's.

### § 7.1: Structure lenses (over the drawer/tunnel graph)

**Keystones: load-bearing memory.** Surfaces SubstrateML's gated
`EigenvalueCentrality` over the undirected graph formed by drawer-id
edge pairs (weight 1 each; self-loops and edges with an absent endpoint
ignored). Ranks the top `top_k` nodes by centrality, descending, ties by
ascending id. "The spine of your thinking": the memories the rest hangs
off. Result: `[Keystone { id, centrality }]`.

**Constellation: emergent communities.** Surfaces SubstrateML's full
Louvain `CommunityDetection.detectFull` (phase 1 + phase-2 aggregation,
`maxLevels = topologyMaxLevels = 10`, `resolution = topologyResolution
= 0.05`) over the same undirected drawer-id graph (weight 1;
absent-endpoint edges ignored). Where Keystones finds the load-bearing
nodes, Constellation finds the *clusters*: emergent themes the user
never named. Result: `Constellation { communities: [[id]] }`.

**Spreading activation: free association.** Surfaces SubstrateML's
random-walk-with-restart (`RandomWalks`) from one `seed` node over a
weighted adjacency (`adjacency[i]` = the weighted out-edges
`(neighbor, weight)` of node `i`). At each step the walk either follows a
weighted edge or teleports home with probability `restart_prob`
(SubstrateML default 0.15); visit frequency over `walk_length` steps IS
the activation. Returns the top `k` most-activated nodes, strongest
first, ties by ascending node index; the **seed is excluded** (association
is what the seed reaches, not the seed). Deterministic for a fixed
`rng_seed`; an out-of-range seed, a zero-length walk, `k <= 0` or a
`restart_prob` outside [0, 1) yields no activations. An input edge whose
neighbour is out of range, or whose weight is NaN, infinite or negative,
is dropped; the walk runs over the valid edges, in their order. Result:
`[Activation { node, activation }]`.

**StructureGraph: shared adjacency builder for § 7.1.** Both Keystones
and Constellation read "the undirected graph formed by drawer-id edge
pairs (weight 1; self-loops and absent-endpoint edges ignored)." That
shaping step lives in `StructureGraph` so both surfaces receive the same
graph construction from their gated primitive. `StructureGraph` owns no
math (I-17); it is pure shaping: a static helper that maps a
`(nodeIDs, edges)` pair into the adjacency form the SubstrateML
primitives consume. Both ports ship the helper:
`Lenses/StructureGraph.swift` (Swift) and `src/structure_graph.rs`
(Rust).

### § 7.2: Topic lenses (over categories / co-occurrence)

**Theme weather: recency momentum.** Surfaces SubstrateML's exponential
`decay`. Given per-category `(category, raw_count, weighted_mass)` where
`weighted_mass` is the sum of `recencyWeight` over the category's
memories, momentum = (weighted_mass / Σweighted) − (raw_count / Σraw): a
category whose recent attention share exceeds its historical share is
heating. Returned sorted by momentum descending (hottest first), ties by
category name. The thin `recencyWeight(elapsedSeconds, halfLifeSeconds)`
helper (1.0 at "now", halving each half-life) is the only piece NeuronKit
exposes directly over `decay_factor`. Result:
`[CategoryMomentum { category, momentum }]`.

**Latent themes: soft topic factors.** Surfaces the GeniusLocusKit
matrix-tier `MatrixNMF` (deterministic SplitMix64 seeding). Given a
sparse symmetric co-occurrence `(label_a, label_b, weight)` over `labels`
(pairs with an absent endpoint ignored), NMF factors it into `k` latent
themes (`k` clamped to the label count); each label gets a soft loading
vector → mixed-membership reasoning ("60% theme A, 30% theme C"), not a
hard bucket. Deterministic for a fixed `seed`. Result:
`LatentThemes { k, loadings: [ThemeLoading { label, loadings, dominantTheme }], reconstructionError }`.

### § 7.3: Preference lenses (what the estate leans toward / away from)

**Representation bias: distributional.** The signed difference between
the estate's share and a reference share, per category over the union of
both label sets (a category present only in the reference gets
estate_share 0 ⇒ strongly negative = avoided). Sorted by bias descending:
most over-represented first, most avoided last, ties by label. The
result is a plain share difference with no additional weighting. Result:
`[CategoryBias { label, estateShare, referenceShare, bias }]`.

**Learned preference: Bradley-Terry from curation.** The deeper, learned
half of the preference lens. Fits a Bradley-Terry utility over rooms from
per-room curation records `(label, endorsements, dismissals)`: now that
the `confirm` verb makes those choices a real event source. Construction
is the **anchor reduction**: every room competes against one shared
neutral baseline competitor, beating it once per endorsement and losing
once per dismissal, with a uniform +1 pseudo-win added in each direction
between every room and the baseline. That minimal symmetric prior (a)
makes the directed win graph strongly connected, so the MLE is finite
even for an only-confirmed or only-withdrawn room and the lens cannot
raise `disconnectedComparisonGraph` (§ 6), and (b) shrinks rooms with
little curation signal toward the baseline (strength ≈ 0 = "no learned
preference yet"). The fitter gauge-fixes strengths to sum to zero over
{rooms, baseline}; re-centering subtracts the baseline's fitted strength
so the baseline reads exactly 0 and each room's sign is its preference
relative to neutral. Labels must be unique; empty input ⇒ empty output;
`selfPairing` propagates only if a room is literally named the baseline
sentinel. Returned strongest first, ties by ascending label. Result:
`[PreferenceStrength { label, strength, confidenceLow, confidenceHigh, endorsements, dismissals }]`.

**Preference governor window (both ports).** On the autonomic-governor
cadence the preference fit runs over the most-recent 1,000 recall traces
by ascending `recalledAt`/`recalled_at`, not the full retained history.
The window (named `preferenceTracesWindowLimit` in Swift,
`PREFERENCE_TRACES_WINDOW_LIMIT` in Rust) is applied as a suffix of the
ascending-ordered result from `recentRecallTraces`/`recent_recall_traces`.
After the window, candidate rooms are capped at `maxPreferenceRooms` /
`MAX_PREFERENCE_ROOMS` (200), the dense fitter's denial-of-service bound.
`PreferenceOutcomes.fitterRecords(traces:)` (Swift) and
`preference_fitter_records(traces)` (Rust) keep the 200 rooms with the most
endorsements plus dismissals, ties by ascending label, returned in ascending
label order.
`PreferenceOutcomes.cappedRecords(_:)` (Swift) and
`preference_cap_records(records)` (Rust) are that cap on its own. Input:
records in ascending label order with unique labels. Output: the input
unchanged when it holds at most 200 records; otherwise the 200 records with
the most endorsements plus dismissals, ties by ascending label, in ascending
label order. The sum saturates at Int.max or Int.min (i64::MAX or i64::MIN in
Rust) in both ports and never traps. `fitterRecords(traces:)` and
`preference_fitter_records(traces)` are the window, then the build, then this
cap. Both duties fit only those records. A drawer outside the cap
gets no score and reads 0.0.
Older traces are excluded on each cadence tick; their influence is the
decay. A full refit over all retained traces is triggered only on an
explicit `reindex` or `dream` call. The prune cycle bounds total trace
retention independently. Both ports must agree exactly: parity is
absolute.

### § 7.4: Prediction lens (action → outcome)

**Anticipation: the learned action→outcome model.** Surfaces
SubstrateML's `ActionOutcomeMatrix` + Wilson lower bound. Given observed
`ActionObservation { action, outcome, success }` events, learn which
actions reliably reach a desired `target_outcome`: ranked by the Wilson
lower bound so a few lucky successes don't outrank a well-evidenced
action. Returns the top `k` actions seen at least `min_observations`
times. "To reach Y, you tend to do X." This is the genuine
action-outcome lens (distinct from the explicit-tunnel successor signal).
Events are category-keyed, so HLC ordering is irrelevant: `HLC::zero()`
is used for every observation (recency/decay is a separate concern,
handled by theme weather). Result:
`[ActionPrediction { action, successRate, count }]`.

### § 7.5: Substrate-signal lenses (MomentSignature, Rhythm, Precedence, Complexity, Calibration)

Each lens gates a SubstrateML or GeniusLocusKit primitive that
was already conformance-tested but surfaced to no reasoning result until this section.

**MomentSignature (Topics + Time).** Surfaces `MomentSummary.orReduce` and
`EngramLib.distance`. Given a time-windowed slice of fingerprinted rows (`[RowLite]`) and
a candidate set (`[Fingerprint256]`), OR-reduces the window into one signature fingerprint
and ranks candidates by ascending Hamming distance. Ranking ties (equal Hamming distance)
resolve by input order (stable sort). Empty `fingerprints` or empty `candidates` returns
a zero signature and empty ranking. Result: `MomentSignatureResult { signature, ranking }`.

**Rhythm (Prediction + Time).** Surfaces `FFT.forward`. Given a boolean activity
series and a bucket duration, converts to float, zero-pads to the next power of two (as
required by `FFT.forward`), extracts positive-frequency bins 1..N/2, normalises magnitudes
by total AC energy, and returns top-K dominant periods sorted by relative magnitude
descending. All-constant series, series shorter than 4 elements, non-positive duration,
and `topK == 0` return empty (B-8). Result: `[DominantPeriod { periodSeconds, relativeMagnitude }]`.

**Precedence (Prediction).** Surfaces the T-matrix via pre-folded pairs. Given pre-folded
`[(TemporalCausalityKey, Int64)]` pairs already produced by `TemporalCausalityFold.fold`
and handed to the lens by CognitionKit, filters by target coordinate, sorts by count
descending (ties resolved by input order), and caps to k. Takes pre-folded inputs
(I-18: no estate touch). Empty pairs, `k == 0`, or no matching target returns empty (B-8).
Result: `[AntecedentRank { source, lagBucket, count }]`.

**Complexity (Topics).** Surfaces `InformationTheory.entropy` and
`InformationTheory.mutualInformation`. Normalises raw count distributions into probability
distributions before calling (input shaping, I-17). All-zero or empty counts yield
entropy 0.0 (zero distribution carries no information). Returns `entropyB` and
`mutualInformation` only when their inputs are provided. Result:
`ComplexityResult { entropyA, entropyB?, mutualInformation? }`.

**Calibration (Grounding + Trust).** Surfaces `MatrixCalibrationCurve.calibrate` (GLK
matrix tier). Given a calibration curve and a batch of claimed confidence values, maps
each through the curve's empirical success rate. `isCalibrated` is derived by replicating
the curve's bucket-index formula to test observation count: necessary because `calibrate`
returns the claimed value unchanged for empty bins, making calibrated results coincidentally
equal to the claim undetectable from the return value alone. Empty claimed returns empty (B-8).
Result: `[CalibratedValue { claimed, calibrated, isCalibrated }]`.

### § 7.6: Diffusion lenses (node-layer motion)

The diffusion family tracks changes to node content and classification
over time. The distillation lens extracts content features for mathematical
callers and renders the cluster text only when the caller supplies
`ReferenceExpansionLimits` (ContextDistillLib). The lens holds no render
settings or limits of its own. Inline text hydration uses ContextDistillLib.
The node-layer lens
is the first shipped diffusion tier.

**NodeMotion: node-layer motion model.** Folds a node's HLC-ordered audit
entries (via `UnifiedAuditLog`) into a decay-weighted motion model. The decay
weight is `exp(-λ·Δt_days)` where `λ` is the per-layer noise schedule constant
(`defaultNodeLambda = 0.5` per day: the node layer is high-frequency, so λ is
large). Dedup key is the FULL HLC identity `(physical, logical, node)` so two
mutations in the same millisecond (bursty writes, bulk import) are counted as
distinct volatility events. Physical-time age math uses a 40-bit mask to align
with the packed-HLC layout, avoiding a millennia-aged read when wall clock
exceeds the truncated physical field (security fix). Result:
`NodeMotion { rowID, volatility, eventCount, lastEventPhysicalMs, anchorTrajectory }`.

**NodeAnomaly, write-time verdict.** Classifies a `NodeMotion` as churning
(`volatility ≥ churnThreshold`, default 3.0) and/or reanchored
(`Set(anchorTrajectory).count > 1`, the node's topic has crossed at least two
distinct UDC codes). Reads hot at write time; the pure `fold`+`classify` pipeline
is deterministic over `(entries, now, λ, threshold)` and conforms to I-17, I-18.
GLK-bound estate-reading entry points (`run`, `anomaly`) are Swift-only per I-2.
Result: `NodeAnomaly { rowID, volatility, isChurning, reanchored, currentAnchor }`.

The pure `fold` and `classify` functions are both-port (C-18); `NodeMotionLens.run`
and `.anomaly` are Swift-only (GLK estate access: I-2 exception applies). Both
conformance obligations hold: the pure math is port-symmetric, and the estate
accessor is appropriately asymmetric.

### § 7.7: Partial-recall lens (per-block fingerprint match)

The partial-recall lens answers "rows that feel like this anchor in these
facets and unlike it in those." It is the NeuronKit reasoning surface over
the SubstrateML `PartialStateRecall` primitive (SUBSTRATEML_SPEC § 5.12;
cookbook § 8.8). The 256-bit drawer fingerprint is four 64-bit blocks
(cookbook § 3.1): block 0 Bitmap-LSH (the code names it `structure`), block 1
Lattice-LSH (`concept`), block 2 lineage and temporal (`temporal`), block 3
channel and source (`channel`). The block index is 0, 1, 2 or 3 in both ports.
The bit-level construction of each block belongs to the fingerprint producer
and is not restated here.

**Surface, both ports.** Swift `NeuronKit.partialRecall(anchor:rows:matchBlocks:differBlocks:k:)`
takes `rows` as `[(rowID: UUID, fingerprint: Fingerprint256)]`, the block sets
as `Set<FingerprintBlock>`, and returns `[PartialMatch]` (`rowID`, `score`).
Rust `partial_recall(anchor, rows, match_blocks, differ_blocks, k)` takes
`&[(RowId, Fingerprint256)]` and `&HashSet<u8>` block sets (the `BLOCK_*`
constants or `FingerprintBlock::as_block_index()`), and returns
`Vec<(RowId, f64)>`. Rust has no wrapper type: the ranked tuples are the
return value. The struct and tuple shapes differ on purpose. The same input
gives the same ranking and scores in both ports; the shared vectors below are
the conformance evidence.

**Score.** For one row, `matchD` is the XOR popcount between the row and the
anchor summed over the match blocks, and `differD` is the same sum over the
differ blocks. For non-empty block sets:

    score = (1 - matchD / (64 * |matchBlocks|)) * (differD / (64 * |differBlocks|))

The score lies in [0, 1]. It is high when the row is near the anchor on the
match blocks and far from it on the differ blocks. A zero factor zeroes the
product: a row identical to the anchor on the differ blocks, or maximally
distant on the match blocks, scores 0. The cookbook § 8.8 formula has no
empty-set guard; the guard below is the behavior described here.

**Empty and overlapping block sets.** If either block set is empty, every row
scores 0.0, and the ranking still returns up to `k` rows in input order. The
match and differ sets may overlap. Neither port rejects overlap, and the
arithmetic stays defined.

**Ordering, ties and k.** Every candidate is scored, the list is sorted by
descending score, and the result is truncated to `k`. Ties keep input order,
not row-ID order. Both ports sort stably: Rust `sort_by` is stable, and the
Swift `sort` is guaranteed to be stable by the standard library.
Zero scores are not filtered.
`k = 0` returns an empty list after all candidates have been scored. `k` above
the row count returns every row. Empty `rows` returns an empty list.

**Anchor and duplicates.** The lens does not remove the anchor. When both
block sets are non-empty, the anchor's own row, if it is a candidate, matches
on every block and scores 0; the caller excludes it when it must not appear.
The lens does not deduplicate: a row ID supplied twice is returned twice.

**Invalid input.** Swift block sets hold `FingerprintBlock` values, so an
out-of-range block cannot be expressed. A negative `k` is a Swift precondition
failure (a trap), checked before any row is scored, even when `rows` is empty.
Rust `k` is `usize`, so a negative value cannot occur. Rust block IDs are raw
`u8`: an ID above 3 fails an `assert!` when a candidate is scored. That check
runs before the empty-set check, so the failure occurs even at `k = 0` with
non-empty `rows`. Empty `rows` scores nothing and checks no ID. Neither port
returns an error or converts a failure to a `Result`. Invalid input is outside
the totality rule that B-8 and C-16 state for degenerate inputs.

**Purity.** The lens is pure and deterministic: the same inputs, including
candidate order, give the same output. It reads no clock, random source or
I/O. The math is owned by SubstrateML (I-17). The caller owns estate reads,
fingerprint computation and candidate selection (I-18). CognitionKit
sequences the lens.

**Evidence.** The shared vectors are `Tests/NeuronKitTests/Fixtures/lens_vectors.json`,
key `partialRecall`, with two cases; the first contains a zero-score row.
Swift `LensVectorConformanceTests` and Rust `tests/lens_conformance.rs` replay
them. Wrapper tests: Swift `PartialRecallTests` (two tests) and Rust
`partial_recall.rs` tests `fb1`, `fb2`, `pr1` and `pr2`. Primitive tests: the
SubstrateML `PartialStateRecall` suites in both ports. The tie, empty-row,
k-beyond-count and invalid-ID rules above are read from the source; no named
test here pins each of them.

---

## § 8: The surface-then-sequence archetype

Every lens in § 7 is built to one archetype, and the archetype is itself
a design contract:

1. **The math is gated and idle in the lower layer.** SubstrateML and the
   GeniusLocusKit matrix tier already own the conformance-gated primitive
   (centrality, communities, the random walk, NMF, decay, the Wilson
   bound, the BT MLE). It was built, conformance-tested across ports, and
   *nothing reasoned with it* until the lens surfaced it.
2. **NeuronKit surfaces it.** A lens shapes the substrate's natural form
   (a drawer-id edge list, a sparse co-occurrence, per-category masses, a
   set of action-outcome events) into the primitive's input, calls the
   gated primitive, and shapes the primitive's output into a reasoning
   result with substrate-meaningful names. The lens adds no math (I-17).
3. **CognitionKit sequences it.** The named-recipe layer derives the
   lens's input from a live estate (build the adjacency from tunnels,
   gather per-category counts, derive a deterministic walk seed) and
   composes lenses into recipes. That derivation is not NeuronKit's
   (I-18); the lens is handed finished inputs.

This archetype is why the lens surface is thin, pure, deterministic, and
identical across ports: the hard, port-sensitive math lives once in the
gated lower layer, and the lens is a shape on either side of it. A new
lens is added by surfacing an existing gated primitive: never by
importing new math into NeuronKit.

## § 9: Conformance requirements

**C-1 (dreaming cadence: v2 model, the recall-driven dreaming contract):** dreaming runs on the
shared REM dispatch table at four cadences. REM-ALPHA (300 s) is gated on
`pending_count(stream:"dreaming") > 0`: the daemon fires only when the
dreaming queue has items, driven by the resident governor (`.timer`) or a
forked `mootx01 dream` process (`.event`). REM-THETA (24 h), REM-BETA
(7 days), and REM-OMEGA (14 days) are gated on persisted last-run
timestamps; they run whenever their cadence is due, regardless of queue
depth. § 12 is the normative v2 specification; § 9 C-1 is a summary.

**C-4 (audit-chain integrity monitor alerts on tampering, AUDIT-ALERT-
RESTORE 2026-07-09):** the maintenance daemon's audit-chain integrity
monitor (step 0 of `MaintenanceDaemon.runCycle` / `run_cycle`) proposes an
integrity remediation on EITHER of two independent conditions, checked on
every audit-check cadence: (a) the chain walk itself finds an HLC
reversal or a content-hash mismatch on an admitted entry, the
pre-existing broken-chain path, keyed `audit_integrity|<brokenTag>`; or
(b) `UnifiedAuditLog`'s ingress (`add`/`merge`/`Codable` decode) rejected
one or more content-hash-mismatched entries while building the snapshot
this cycle scanned, keyed `audit_integrity_rejected|<rejectedCount>`.
Condition (b) exists because ingress rejection (commit a477800, security fix
ce-audit-content-id 5101e112) makes a tampered entry structurally unable
to reach the chain walk, so a tampered/corrupted estate audit trail
verifies vacuously clean under condition (a) alone: this invariant is
what restores daemon-level alerting at the ingress boundary. B-4
idempotency dedup applies to each condition's key independently: a
steady, unchanged rejected count is suppressed after its first alert
(the human already knows); a NEW, larger count proposes again. This
invariant does NOT weaken the ingress defence: rejected entries are
never re-admitted, only observed. Both ports file the alert through GLK's
system-state proposal (§ 5.1 port-parity note), so filing it does not end
the Swift cycle; a refusal (quiesced or draining estate) follows B-4.

**C-6 (fitter error-name drift, sanctioned):** the Bradley-Terry fitter's
two error cases are `MOOTx01Error.selfPairing` /
`.disconnectedComparisonGraph` in Swift and `TournamentError::SelfPairing`
/ `::DisconnectedComparisonGraph` in Rust. Cases and triggers match; the
type name differs. This is the only sanctioned cross-port name divergence
(§ 6).

**C-8 (MMR on every page):** hybrid recall applies MMR reranking to the
full result before paging, so every emitted `RecallStream.Page` is drawn
from the reranked sequence. Even an empty result emits one terminal page
(`rows.isEmpty`, `isLast == true`). The pairwise similarity is the
character 3-shingle Jaccard from SubstrateML; when
`RecallFrameTuning.chestDiversity` is `true` (ADR-027 D3) two candidates
with the same `parentNodeId` score 1.0 before any shingle compare, and
every other pair uses the shingle term. `false` is byte-for-byte the
shingle term. A caller sets the flag to force it on. When the caller
leaves it `false`, hybrid recall itself (`hybridRecall` /
`hybrid_recall`) reads the estate preference `chest_recall_diversity`
through GeniusLocusKit and turns the flag on when the preference reads
on; an error from that read is forwarded per § 6 in both ports, so no
page is built.

Each Swift page carries its own rows' span hits (S-510):
`Page.spanHit(for:)` returns the scored lane's GeniusLocusKit
`RecallHit.spanHit` for that row, matched by drawer id, from the hits
that lead the union (hydrated, carrying corpusBM25, vectorHamming or
vectorDense evidence; the first hit per drawer id). It is `nil` for a
frame-lane-only row, for every row when no scored lane is passed, for a
scored hit the evidence gate dropped, for a span only a later
duplicate hit of the drawer carried, and for a hit with no span. The
recall request is unchanged: whether a hit has a span is GeniusLocusKit's
span stage's call. Rust `RecallPage` carries no span hit: Rust
`hybrid_recall` builds its rows from the frame `recall` verb only and has
no scored lane or `RecallHit` (the scored-lane asymmetry, BUG K-155).

**C-9 (synthesis is read-only):** `ContextSynthesizer.synthesize`
performs no estate write, invokes no estate verb, and consults no
substrate state beyond the materialised `page.rows`. Its `estate`
parameter is reserved and untouched.

**C-12 (audit ingress rejects, never re-admits, and is observable):**
`UnifiedAuditLog.add` (and every path that routes through it: `merge`,
`add(contentsOf:)`, `init(entries:)`, `Codable` decode) recomputes an
entry's SHA-256 content id on every ingress call; an entry whose stored
id does not match is dropped, never inserted, and never overwrites a
valid entry with the same id. This is unconditional: no configuration
re-admits a rejected entry. The rejection is also COUNTED
(`rejectedEntryCount` / `rejected_count()`) at the same choke point, so
the count is exactly as trustworthy as the rejection itself: any future
non-local audit ingress that bypasses `add`/`merge` bypasses both the
defence and the observability in the same stroke, which is why the
doc comment on `add` warns against adding alternative ingress paths.
See C-4 for how the daemon consumes this count.

**C-13 (zero silent migration loss):** the migration benchmark's
`notFoundInBranch` is empty for a conforming migration; a non-empty set
disqualifies the branch from tournament ranking (the gate is applied
BEFORE scoring, and disqualified branches are retained with a typed
reason rather than dropped). The benchmark's only substrate call is the
read-only `BranchHandle.recall(_:now:)`, to which it passes the benchmark's now.

**C-15 (reward source):** the dreaming daemon derives reward from
`RecallTraceItem.used` via the default `RecallTraceRewardSource`
(used → 1.0, unused → 0.0). Ignoring this source is non-conformant.
The two-source taxonomy is fully live: the explicit source
(`ExplicitDiaryRewardSource`, backed by `DiaryEntry.reward`) overrides the
implicit trace source when the diary entry carries a non-nil reward; absent
an explicit reward, the fallback is `RecallTraceRewardSource`. Both sources
are available since LocusKit schema v1 + NeuronKit B2-4.

**C-16 (lens edge-totality):** every lens returns empty/neutral for a
degenerate input (empty node/label/observation set, zero `k`/`top_k`,
out-of-range seed, zero-length walk) and never throws: except
`learnedPreference`, which may forward `selfPairing` per § 6. (B-8.)
`spreadingActivation` drops each invalid input edge (an out-of-range
neighbour, or a weight that is NaN, infinite or negative) and computes
over the valid edges, so such an input never aborts (Orc #46123).

**C-17 (lens primitive-fidelity):** each lens's numeric output equals the
gated lower-layer primitive's output for the shaped input, the lens adds
no math (I-17). A lens whose result diverges from a direct call to the
underlying SubstrateML / matrix-tier primitive on the same shaped input
is non-conformant.

**C-18 (full lens surface on both legs):** both the Swift and Rust ports
realise the complete lens taxonomy (§ 7), keystones, constellation,
spreading activation, theme weather, latent themes, representation bias,
learned preference, anticipation, momentSignature, rhythm, precedence,
complexity, calibration, and the diffusion node-layer lenses nodeMotion
(`fold`) / nodeAnomaly (`classify`), with matching type and member names
(the § 6 fitter-error name being the lone sanctioned exception) and
bit-for-bit-equal numeric results on shared vectors. A surface present on
one leg and absent on the other is non-conformant; this is the
design law applied to NeuronKit (I-2 / "everything has both legs").
The GLK-bound entry points `NodeMotionLens.run` / `.anomaly` are
Swift-only and are NOT part of the C-18 parity obligation: only the pure
`fold` and `classify` algorithms that the estate-reading entry points wrap.

**C-19 (key-insight excerpts respect provenance sensitivity, fail closed):**
`ContextSynthesizer.synthesize` / `synthesize` quotes first-line excerpts
only from rows whose provenance word decodes, by LocusKit's fail-closed
decode (`Sensitivity.failClosed(provenance:)`; Rust
`Sensitivity::from_provenance_fail_closed`; LOCUSKIT_SPEC.md, "The
provenance sensitivity's fail-closed decode"), to normal or elevated
(raws 0 and 16). A row that decodes to restricted or secret, including
every undeclared raw (which decodes to secret), contributes no excerpt.
In Rust a row with no metadata entry (absent or short `meta` vector)
contributes nothing: the gate fails closed, never open. The summary line and the
currently-believed rate keep counting every row, so a restricted row is
counted but never quoted. Both ports agree on the excerpt list for every
shared vector; a port that quotes a restricted or metadata-less row is
non-conformant.

**C-Det (cross-port determinism):** for every shared test vector, the
Swift and Rust ports agree bit-for-bit on the reasoning engines AND the
lenses they both implement, lattice-anchor inference, hybrid-recall
rerank / shingle similarity / paging, context synthesis, the
Bradley-Terry fit (strengths AND confidence-interval bounds), and every
§ 7 lens (centrality scores, community partitions, activation
frequencies, momentum, NMF loadings + reconstruction error, bias
differences, preference strengths + intervals, Wilson-ranked
predictions, OR-reduced window signatures + Hamming rankings,
dominant spectral periods, T-matrix antecedent rankings, Shannon
entropy + mutual information, empirical confidence calibration, and the
diffusion-lens pure folds: NodeMotion volatility + anchorTrajectory,
NodeAnomaly isChurning + reanchored). Tie-breaks resolve on stable keys
so the agreement is exact. Randomised primitives (spreading activation,
latent themes) agree because both ports take the same explicit seed into
the same gated generator (SplitMix64). The query-precision helpers
(`queryPrecision`, `hasDistinctiveTokens`, `containmentSatisfied`) and
the reduction-pipeline functions (`reductionScore`, `reduce`) also agree
bit-for-bit: they are pure ASCII-folded text math with no RNG or clock.

Reduction-candidate projection agrees across ports: Swift
`ReductionCandidate.from(hit:coarseRank:nodeNames:)` and Rust `from_hit`
accept a caller-supplied parent-node id → `(wing, room)` display-name map.
The candidate's `room` is the mapped room display name, never the raw node
id. A missing map entry or a hit with no drawer yields `""`. Swift uses
`[String: (wing: String, room: String)]`, the map returned by
`GeniusLocusKit.resolveNodeNames`. V1–V3 in `ReductionCandidateFromHitTests`
and `reduction_candidate_from_hit_tests` pin these cases; the shared
reduction conformance fixtures continue to gate the scoring pipeline.

---

## § 10 Self-Report Telemetry

NeuronKit emits substrate self-report metrics via IntellectusLib at the
hybrid-recall, Bradley-Terry, dreaming-cycle and maintenance-cycle
boundaries in both ports, and additionally at the dreaming index-upkeep
duties and the performance-health duty in Swift (§ 10.1). Monitoring is
off by default; the off-path cost is a single atomic load plus branch
(~1 ns), never evaluates the payload autoclosure, and never allocates.
Telemetry is strictly additive: algorithm results are bit-identical
regardless of monitoring state. This is enforced by the § 10.2
conformance gate in both the Swift and Rust test suites.

### 10.1 Metric namespace and tag contract

All NeuronKit metrics use the prefix `neuronkit.*`. The `estate` tag
is emitted on recall surfaces where an `EstateHandle` is in scope and on
the performance-health samples. Paths below are relative to
`packages/kits/NeuronKit/` (Swift under `Sources/NeuronKit/`, Rust under
`rust/src/`).

| Metric name | Value | Tags | Emit site |
|---|---|---|---|
| `neuronkit.recall.latency_ms` | elapsed wall-clock milliseconds | `estate` (uppercase hyphenated UUID) | After rerank in `hybridRecall()` |
| `neuronkit.recall.candidate_count` | drawer count before rerank | `estate` (uppercase hyphenated UUID) | After rerank in `hybridRecall()` |
| `neuronkit.recall.result_count` | drawer count after rerank | `estate` (uppercase hyphenated UUID) | After rerank in `hybridRecall()` |
| `neuronkit.dream.cycle` | 1.0 (start) or proposal count (complete) | `status` ("start"/"complete"), `cycle` (N), `drawers_touched` (complete only), `proposals` (complete only), `dreamed_tunnels` (complete only; pairs sent) | Start and completion of `DreamingDaemon.runCycle()` |
| `neuronkit.tournament.bt_update` | 1.0 | `competitor_count` (string) | End of `bradleyTerry(outcomes:now:)`, after sort |
| `neuronkit.tournament.competitor_count` | competitor count | none | End of `bradleyTerry(outcomes:now:)`, after sort |

The complete emitted set, per port:

| Metric | Swift emitter | Rust emitter |
|---|---|---|
| `neuronkit.recall.{latency_ms,candidate_count,result_count}` | `HybridRecallFromSource.swift:190`, `:196`, `:202` | `hybrid_recall.rs:117`, `:123`, `:129` |
| `neuronkit.tournament.{bt_update,competitor_count}` | `Tournament/BradleyTerry.swift:223`, `:229` | `tournament/bradley_terry.rs:168`, `:174` |
| `neuronkit.dream.cycle` | `Dreaming/DreamingDaemon.swift:563`, `:675` | `dreaming_cycle/dreaming_daemon_impl.rs:890`, `:1025` |
| `neuronkit.enrichment.{qid_retry,qid_resolved,qid_proposed,qid_still_pending}` (per-cycle counts of the § 5.1 retry batch; tag `cycle`) | `Maintenance/MaintenanceDaemon.swift:425`, `:498`, `:506`, `:515` | `maintenance_cycle/maintenance_daemon_impl.rs:312`, `:368`, `:376`, `:384` |
| `neuronkit.node_invariant.empty_parent` (1.0 per drawer; tag `drawer_id`) / `.violations` (per-cycle count; tag `cycle`) | `Maintenance/MaintenanceDaemon.swift:535`, `:543` | `maintenance_cycle/maintenance_daemon_impl.rs:403`, `:416` |
| `neuronkit.dream.{auto_reindex,auto_reindex_degraded,auto_reindex_error}` (ALPHA corpus-growth retrain; value = vocabulary delta, or 1.0 on error) | `Dreaming/DreamingDaemon.swift:731`, `:756`, `:779` | `dreaming_cycle/dreaming_daemon_impl.rs:1193`, `:1206`; errors at `:1174`, `:1201` through `report_dream_error` (`:1221`) |
| `neuronkit.dream.{theta_retrain,theta_retrain_degraded,theta_retrain_error,theta_retrain_skipped}` (§ 12.6.1) | `Dreaming/DreamingDaemon.swift:987` (ok / degraded share one site), `:997`, `:948` | `dreaming_cycle/dreaming_daemon_impl.rs:1253` (`report_theta_retrain`; ok / degraded share one site), `:1274` (`report_theta_retrain_skipped`); hook errors at `dreaming_cycle/dreaming_daemon_impl.rs:1228`, governor errors at `autonomic_governor/theta_retrain_basis_duty.rs:50`, `:62`, all through `report_dream_error` |
| `neuronkit.dream.{scoped_basis_degraded,scoped_basis_error}` | `Dreaming/DreamingDaemon.swift:877`, `:884` | `dreaming_cycle/dreaming_daemon_impl.rs:1239`; errors at `dreaming_cycle/dreaming_daemon_impl.rs:1143`, `autonomic_governor/autonomic_governor_impl.rs:1137`, `:1139` |
| `neuronkit.dream.{hnsw_compact,hnsw_compact_error,hnsw_reclaim,hnsw_reclaim_error}` (float-index upkeep, BETA only; 1.0, tags `status`/`cycle` or `cycle`/`error`) | `Dreaming/DreamingDaemon.swift:1314`, `:1321`, `:1338`, `:1345` | `dreaming_cycle/dreaming_daemon_impl.rs:1295` (`report_hnsw_outcome`, one producer, called at `:1426`, `:1428`) |
| `neuronkit.perf_health.{ingest,cycle_vector,cycle_novel,cycle_dreamt}` each as `_p50_ms` and `_p95_ms`, plus `.cycle_novel_unbounded`, `.cycle_dreamt_unbounded`, `.ingest_sample_count` (§ 12.6.2) | `Maintenance/EstatePerformanceHealthDuty.swift:170`, `:175`, `:180`, `:185`, `:191`, `:196`, `:203` | `estate_performance_health_duty/estate_performance_health_duty_impl.rs:47` (one producer, `emit`, called at `:39`, `:40` and at `estate_performance_health_duty/performance_health_duty_for_estate_performance_health_duty.rs:73`, `:74`, `:79`, `:80`, `:85`, `:90`, `:95`) |
| `neuronkit.perf_health.duty_error` (1.0 when the duty throws; tag `cycle`) | `Maintenance/MaintenanceDaemon.swift:601` | `maintenance_cycle/deferred_health_duty_impl.rs:17` |

The proposal `think` event is a telemetry event, not a metric. In both ports
`EstateDreamingSink` emits one event after every successfully stored proposal,
including THETA proposals. ALPHA files no proposal and emits no Think event.
Its noun is proposal and its row id is that port's stored proposal id.
Emitters: Swift `Dreaming/EstateDreamingSink.swift:145`, with `ts` from the cycle's
`now.timeIntervalSince1970`; Rust
`estate_dreaming_sink/dreaming_proposal_sink_for_estate_dreaming_sink.rs:35` (`report!`), with
`ts = self.now as f64 / 1000.0` from the sink's epoch-millisecond `now`.
Both timestamps are epoch seconds.

**Estate string rule.** Every estate id rendered as text in a NeuronKit Think
event or emission tag is uppercase hyphenated in both ports, as Swift's
`uuidString`. This covers the Think event's estate string (Swift
`handle.estateUUID.uuidString`; Rust `Uuid::from_bytes(self.handle.estate_uuid)`
rendered with `.to_string().to_uppercase()`), the `estate` tag on the VizGraph
`centrality.score` rows written by the governor's graph-centrality duty and by
the topology duty's `graph_topology`, and the `estate` tag on the
`neuronkit.recall.*` metrics above. A session id is not an estate id and keeps
its own lowercase form (§ 2). The topology snapshot storage key follows the
same estate text; see § 11 for its read/write contract and the treatment of existing lowercase rows.
The `neuronkit.dreaming.{policy,bandit,state}` and
`neuronkit.maintenance.{policy,state}` strings are estate-manifest meta
keys (`NeuronKitManifestKey.swift:11`-`:15`,
`estate_manifest_policy_store.rs:31`-`:35`), not metrics.

Both ports report the same names, values, tags and `ts` (the caller's instant
in epoch seconds) for the `neuronkit.recall.*`, `neuronkit.dream.*` and
`neuronkit.perf_health.*` metrics above. Rust recall takes `now` in epoch
milliseconds and converts it at the telemetry stamp; Swift uses
`now.timeIntervalSince1970`. The recall latency value is elapsed milliseconds,
not the sample timestamp. Placement differs where the ports run the operation
in different places:

- ALPHA: Rust reports `auto_reindex*` and `scoped_basis*` from
  `check_corpus_growth`, which the governor calls after a dreaming cycle
  (`autonomic_governor/autonomic_governor_impl.rs`, the `AUTO-REINDEX` block). Swift reports them
  inside `runCycle`.
- THETA: the Rust governor decides whether to queue an inline retrain at its
  drift gate (`autonomic_governor/autonomic_governor_impl.rs:991`-`:1011`) and
  reports `theta_retrain_skipped` through
  `DreamingDaemon::report_theta_retrain_skipped` at `:1002`. The inline retrain
  runs in `autonomic_governor/theta_retrain_basis_duty.rs`
  (`AutonomicGovernor::theta_retrain_basis_duty`, called from `tick` at
  `autonomic_governor_impl.rs:1143`); it reports `theta_retrain` or
  `theta_retrain_degraded` through `report_theta_retrain`
  (`theta_retrain_basis_duty.rs:76`, `:67`, and `:46`, `:52` for a retrain that
  did not run), and `theta_retrain_error` through `report_dream_error` (`:50`,
  `:62`).
  The THETA scoped-basis pass reports `scoped_basis_degraded` through
  `report_scoped_basis_degraded` at `autonomic_governor_impl.rs:1135`, or
  `scoped_basis_error` through `report_dream_error` (`:1137`, `:1139`). The seam
  function `run_theta_cycle_with_hook` reports `theta_retrain*` through the same
  producers; the governor does not call it, so no single run reports twice.
- HNSW: both ports report `hnsw_compact` and `hnsw_reclaim` from BETA (Rust
  `run_beta_cycle_with_hnsw`, the governor's BETA call; Swift `runBetaCycle`).
  THETA calls nothing on the HNSW seam and reports no HNSW metric in either
  port.

Growth and retrain seams distinguish `Ok(false)` (degraded or did not run,
as § 12.6.1's completion signal defines it) from `Err` (error), matching
Swift's false/throw distinction. A vocabulary-anchor read
error and a reindex error each report `auto_reindex_error` once; a scoped-basis
error reports `scoped_basis_error` once; a hook or inline retrain error reports
`theta_retrain_error` once. Errors leave the vocabulary baseline unchanged.
The governor's THETA drift gate narrows the vocabulary anchor with a checked
`i64::try_from` (`autonomic_governor/autonomic_governor_impl.rs:991`, the
THETA-RETRAIN capture). A value outside `i64` retrains
without moving the baseline, as Swift's THETA drift read does when `vocabAnchor`
throws (K-96). That arm is unreachable on 64-bit targets, so no test drives it.
The six Swift error-metric tests in `DreamingErrorMetricTests.swift` pair with
Rust tests of the snake_case name in `dream_metrics_parity_tests.rs`
(`alpha_vocab_anchor_throw_reports_auto_reindex_error_once`,
`alpha_reindex_throw_reports_auto_reindex_error_once`,
`alpha_scoped_basis_throw_reports_scoped_basis_error_once`,
`theta_retrain_throw_reports_theta_retrain_error_once`). Two have no Rust
twin: `thetaScopedBasisThrowReportsScopedBasisErrorOnce`, because the Rust
THETA scoped-basis pass runs inline in the governor and no seam takes a probe
there; and `thetaVocabAnchorThrowIsSilentAndRetrains`, because the Rust THETA
drift read has no throwing read to inject.
A poisoned coordinator lock in Rust's scoped seam is a Rust-only error, not a
degraded outcome.

`HNSWGraphMaintenance` retains its `bool` contract and its implementor
outside this kit (`AriaMcpKit/rust/src/dream_runner/vector_store_hnsw_adapter_graph_maintenance.rs:7`). A Rust `false` from an
HNSW method has no degraded form in Swift (those methods succeed or throw),
so it reports the `*_error` form with fixed `error` text naming the operation.

### 10.2 Conformance gate

Conformance requirement: for every test vector, algorithm outputs
(reranked drawer order, BradleyTerry strength scores, dreaming cycle
reports) are bit-identical with monitoring ON and monitoring OFF. The
Swift `@Suite("§5 NeuronKitTelemetry — conformance (math unaffected by
telemetry)")`, nested in `@Suite("NeuronKit Telemetry (NEURONKIT_REPORT_001)",
.serialized)` in `Tests/NeuronKitTests/NeuronKitTelemetryTests.swift`, and the
Rust `§5` tests in `rust/tests/neuronkit_telemetry_tests.rs` enforce this.
Run them with `make test-one DIR=packages/kits/NeuronKit` and
`make test-one DIR=packages/kits/NeuronKit/rust`.

### 10.3 Dependency

IntellectusLib is the zero-dependency telemetry leaf. NeuronKit declares
it as an in-repo dependency per the package-dependency rule,
for self-report coverage.
Layering is safe: IntellectusLib depends only on the Swift/Rust standard
library and does not depend on NeuronKit or any substrate kit.

---

## § 11: Estate topology snapshot

### Overview

`NeuronKit.graphTopology(drawers:tunnels:facts:)` (Swift) /
`neuron_kit::topology_analysis::graph_topology(drawers, tunnels, facts)`
(Rust) computes the estate topology snapshot behind the aria-mcp
`GET /api/graph`: Louvain community assignment and normalised eigenvalue
centrality per live drawer, tunnel and KGFact-bond edges, dissolution
metadata, and per-community summaries for constellation labelling.

**When the snapshot is taken.** The governor re-reads the estate for a new snapshot at most once per graph-analytics
window (6 hours, the graph-analytics cadence in § Governor duties: graph analytics and HNSW reclaim), and only when
GeniusLocusKit's change signature has moved since the last snapshot. Under steady writes `GET /api/graph` can therefore
be up to 6 hours stale. Both ports read GeniusLocusKit's eleven-count topology change signature before any input load.
A moved signature within 6 hours of the last completed full read is deferred without recording the signature, and a
process start clears the read instant, so the first due cadence reads once. A full read that completes stamps the window
whether or not the snapshot write succeeds. A failed write does not record the change signature or the fingerprint, so
the next read after the window retries it. A failed input read, or a failed signature read, stamps nothing and retries
at the next cadence. 'At most once per window' counts completed reads. Rust holds the signature in memory, so after a
restart it reads once even when the signature has not moved.

**Topology snapshot storage key (S-68, K-580).** Both ports write and read
snapshots under the uppercase hyphenated estate UUID (Swift `uuidString`),
identical to the telemetry `estate` tag (§ 10.1). Swift passes that key to its
handler (`Governor/AutonomicGovernor+TopologySnapshotImpl.swift:200`); Rust
derives it once for the fingerprint read and the topology duty
(`rust/src/autonomic_governor/autonomic_governor_impl.rs:1315`, `:1324`,
`:1327`), whose telemetry tag, snapshot read and write all use the same text
(`rust/src/autonomic_governor/topology_snapshot_duty.rs:80`, `:81`, `:143`). Rows a Rust host wrote with a lowercase
key are not re-keyed and are not read. The `mootx01 upgrade` re-key this
paragraph named was retired in 3.0.1 (S-68 amended 2026-10-25), and nothing
migrates those rows. The next snapshot finds no previous snapshot under the
uppercase key. The projector then reads no previous nodes and reuses no
coordinates, so it re-folds (lays out) the map once; later snapshots fold
against the new uppercase row. Neither port reads both cases.

Topology V3 then projects that structural result through
`TopologyProjector.project` / `topology_projection::project`. It overlap-matches
current communities and folds against the previous persisted snapshot, keeps
matched coordinates unchanged, partitions large communities with deterministic
farthest-seed multi-source graph distances, places new structure near connected
existing structure, and emits aggregate bridges plus balanced representatives.
Lattice/FDC edges are excluded from every key, fold, bridge, and coordinate
decision. FDC is summarized afterward as dominant code and purity metadata.

The shared golden key rule is FNV-1a 64 over sorted member ids joined by byte
`0x01`, prefixed with `c-` or `f-`. Previous overlap wins over a new hash. This
keeps raw Louvain-label renumbering from rotating the user's mental map and is
implemented identically in Swift and Rust.

The function is pure over plain descriptors: no store access, no clocks
(I-17/I-18). NeuronKit performs analysis; GeniusLocusKit handles composition.
The orchestration is arranged so the caller performs the estate reads and
hands descriptors here (the governor's topology duty does, through
GeniusLocusKit verbs; aria-mcp, which depends on both kits, for its own
reads), which keeps the NeuronKit/GeniusLocusKit package dependency acyclic.

### Caller responsibilities

The caller resolves all estate I/O before calling:

- Raw reads: drawers, tunnels, KGFacts, tombstoned rows included where the
  store surfaces them.
- The dead signal per drawer, the same in both ports: the state axis is
  tombstoned OR the row carries a stamp (Swift `Drawer.isTopologyDead`,
  `state == .tombstoned || tombstonedAt != nil`; Rust `topology_drawer_dead`,
  `Drawer::state() == State::Tombstoned || tombstoned_at.is_some()`).
- The tombstone instant: a dead row without a stamp takes the HLC physical
  milliseconds of its last `tombstone` audit event, read from the row's
  sealed audit trail in both ports (Swift `auditTrail(in:rowID:)`, Rust GLK
  `EstateCoordinator::audit_trail`). A dead drawer whose trail holds no
  `tombstone` event still carries `tombstoned: true` with a nil instant; a
  failed trail read (a non-UUID row id included) fails the cadence in both
  ports, and no snapshot is written.

### The weighted graph

Unlike the Keystones/Constellation lenses (unit-weight per § 7.1), topology
assembles a WEIGHTED graph over SubstrateML's existing weighted adjacency:

| Edge class | Weight | Meaning |
|---|---|---|
| tunnel | 1.0 | explicit drawer-to-drawer structural link |
| kgFact | 0.3 | derived shared-subject bond: weaker evidence class |
| lattice | 0.2 | derived classification bond: drawers sharing a non-empty `udcCode` |

Evidence hierarchy: tunnel (explicit) > kgFact (derived semantic) > lattice
(derived classification). Lattice bonding groups live drawers sharing a
non-empty `udcCode` in a star topology: hub = earliest `filedAt`, ties broken
by `id` ascending (deterministic across permuted input orders). SynapseKit kNN
semantic bonding over `udcCode` remains a follow-on.

KGFact bonding is a syntactic proxy: drawers that filed facts with identical
`subject` strings are weakly connected. Full semantic resolution
(subject → drawers via SynapseKit kNN) remains a follow-on.

Nothing new descends to the substrate layer: SubstrateML's
`CommunityDetection.detect` and `EigenvalueCentrality.compute` already take
weighted adjacency in both legs; the lenses simply fill 1.0. No cookbook
impact.

### Adjacency split: centrality vs. community detection

`EigenvalueCentrality` is computed on the **tunnel + kgFact** adjacency only.
Lattice edges are appended to the adjacency **after** centrality and used only
by `CommunityDetection`. Rationale: centrality means explicit structural
prominence; a lattice star hub would otherwise become the estate's top keystone
by topology artifact alone. Lattice bonds are derived classification and must
not mint keystones.

### Live-only math, dissolution sentinels

The math universe is LIVE entities only: adjacency, Louvain, centrality,
and community aggregation all derive from live drawers. Dead entities ship
on the wire but cannot shift community structure:

- Dead drawer → node with `communityId: -1` (no-community sentinel),
  `centrality: 0.0`, real `createdTs`, `tombstonedTs` when resolved.
- Dead tunnel → edge with `tombstonedTs` set, excluded from adjacency; it
  keeps its tunnel attributes (see "Snapshot attributes").
- kgFact edges derive from live facts only; `createdTs`/`tombstonedTs`
  always nil (a derived bond has no single ingest instant).
- Lattice edges derive from live drawers only; `createdTs`/`tombstonedTs`
  always nil: a derived classification bond carries no single ingest instant
  and relies on the live/dead partition applied before grouping.

### Algorithms

- Louvain: `SubstrateML.CommunityDetection.detectFull(adjacency:maxLevels:maxPasses:resolution:)`,
  FULL Louvain (phase 1 + phase-2 aggregation), with:
  - `maxPasses = 20` (`topologyMaxPasses` / `TOPOLOGY_MAX_PASSES`: passes
    per level; higher than the lens default 10 because the dashboard graph
    is read less often and benefits from extra convergence),
  - `maxLevels = 10` (`topologyMaxLevels` / `TOPOLOGY_MAX_LEVELS`:
    aggregation levels; typical convergence 2–4),
  - `resolution = 0.05` (`topologyResolution` / `TOPOLOGY_RESOLUTION`:
    Reichardt–Bornholdt γ). Phase-1-only Louvain locked tunnel-bonded
    pairs out of their lattice stars (leaving a 1.0 pair bond for a 0.2
    lattice bond is strictly negative gain: a large lattice star
    fragments into pair-communities). γ scales only the
    degree-penalty term: a supernode with degree k and edge weight w into
    a target community merges whenever γ < w/k, scale-invariantly. A
    tunnel-bonded pair (k = 2.2) with one lattice bond (w = 0.2) absorbs
    below 0.0909; 0.05 sits at ~55 % of that bound, while large
    continents joined by weak bridges (threshold ≈ w_bridge/m) stay
    separate. Small dense fixtures merge aggressively at this γ:
    bridged triangles become ONE community; test fixtures that must stay
    split use disjoint components.
- Centrality: `SubstrateML.EigenvalueCentrality.compute` with lens-default
  iterations/tolerance, normalised to [0, 1] against the estate maximum.
- Telemetry tags are empty/zero (no-op emit), same convention as the lenses.

### Community summaries

Live drawers group by Louvain label; each community reports
`{id, size, dominantUdcCode}` where `dominantUdcCode` is the most frequent
non-empty member `udcCode`, frequency ties broken lexicographically
ascending (byte-stable snapshots), `""` when every member code is empty.
Sorted by size descending, then id ascending.

### Timestamps

All wire timestamps are ISO-8601 UTC TEXT. `createdTs` = `filedAt` (ingest
clock: the alive(t) playback boundary). `lastActiveTs` = the drawer's
`eventTime` (recency signal); it is a node field only, since a tunnel has no
last-active instant. The Rust leg formats epoch seconds via
`topology_analysis::epoch_to_iso8601` (Hinnant civil-from-days, no chrono;
pre-1970 via Euclidean division; known-vector tested including 1900/2000
century behavior).

### Snapshot attributes

The governor's topology snapshot carries these display attributes, in both
ports with the same keys and spellings. `graphTopology` / `graph_topology`
passes them through unchanged; they play no part in the math.

- **Tunnel edges** (`edgeType` "tunnel", live and dead) carry `kind`
  (supersedes, references, blocks, validates, contradicts, derivesFrom,
  covers, elaborates, respondsTo, parent), `lifecycle` (active, proposed,
  superseded, withdrawn; an undeclared raw lifecycle reads as withdrawn),
  `strength` (weak, normal, strong, loadBearing), `sensitivity` (normal,
  elevated, restricted, secret) and the booleans `contested`, `retired` and
  `endorsed` (tunnel operational bits 15, 13 and 14).
- **kgFact and nmf_bond edges** carry none of these seven keys: they are
  absent, not null. The snapshot writes the `lattice` edge class as
  `nmf_bond`.
- **Drawer nodes**, live and dead, carry `sensitivity` with the same four
  spellings, and `trust`, `state` and `confidence` (LocusKit case names) and
  `factCount` (the loaded KG facts whose source is the drawer, ids compared
  case-insensitively). A drawer in a room carries `roomId`; a chest-held
  drawer carries its chest's room (S-582) and `chestGroupId`.
- **Containment.** The snapshot carries `wings` {`id`, `liveDrawerCount`,
  `hidden`, `name`?}, `rooms` {`id`, `wingId`, `liveDrawerCount`, `hidden`,
  `name`?} and `chestGroups` {`id` "`<roomId>/<n>`", `roomId`,
  `liveDrawerCount`, `hidden`}, read only through GLK's `estateNodeTree` /
  `estate_node_tree`, in its pre-order. A wing's or room's id, hidden
  flag and name, and a room's `wingId`, are GLK's verbatim: a hidden node has no name, and a chest
  group never has one (S-517, R-354, R-361). The counts come from the
  snapshot's drawer rows under the one dead rule (a drawer is dead when its
  state is tombstoned or it has a `tombstonedAt` stamp): a room's count is its
  live drawers, filed on it or in one of its chests, a wing's is the sum of
  its rooms', and a chest group's is its own live drawers. A chest group's
  hidden flag is its chest's. A chest's drawers
  form consecutive groups of at most 500 in drawer-id order (R-361), since GLK
  reports an oversize chest unsplit; a chest with no drawers is one group with
  `liveDrawerCount` 0, so an empty chest is still drawn. `n` counts the room's
  groups from 0 in tree order.
- **`topologyVersion` is 4.**
- **Sensitivity is read up** from adjective bits 6-11, for drawers and
  tunnels alike: raw 0 is normal, 16 elevated, 32 restricted, 48 secret, and
  an off-tier raw reads as the next tier up (20 → restricted, 49-63 → secret).
- **One edge per tunnel row with both endpoints:** two tunnels between one
  drawer pair give two edges, each with its own attributes; a tunnel missing
  an endpoint gives none.
- Each port spells these values in one place (Swift `TopologyWireSpelling`,
  Rust the `*_spelling` functions in `autonomic_governor/*_spelling.rs`), which both the
  snapshot and the inputs token use.
- **Change detection.** The inputs token digests these fields (per drawer its
  sensitivity, parent node, trust, state and confidence; per tunnel its kind,
  lifecycle, strength, three flags and sensitivity; per tree node its id,
  parent, kind, count, hidden flag and name), so changing any one changes the fingerprint. Both ports compare
  that fingerprint with the stored one; it reads `cf<N>:lr1:<drawerCount>:...`,
  where `lr1` marks the live rule, so a fingerprint stored under another rule
  misses and the estate's snapshot is recomputed once. Swift first compares GeniusLocusKit's
  `topologyChangeSignature` (eleven counts: audit events, tunnels, KG facts,
  tunnels retired, endorsed, contested, proposed, superseded and withdrawn, then
  node rows and tombstoned node rows) with the value
  it stored, as `s3|<signature>` (`AutonomicGovernor.topologyWatermarkShape`),
  and skips while they match. A watermark stored bare, with another prefix or
  with another count format never matches, so Swift loads the inputs once and
  stores the current `s3|<signature>`; it recomputes the snapshot only when the
  inputs fingerprint differs from the stored one. A tunnel review edit (retire,
  endorse, contest, withdraw) changes a count, so Swift recomputes for it; an
  edit to strength or sensitivity changes none. Inserting a new node row
  (`createNode` for a name with no active node, `createChest` for a chest not
  yet present) changes the node count, and tombstoning a node or reviving a
  tombstoned chest changes the tombstoned-node count, so Swift loads the
  inputs for each and recomputes when the node tree changes. Paired opposite edits leave every count equal, so Swift skips them:
  opposite edits on two tunnels, or one node tombstoned while a tombstoned chest
  is revived.
  In-place node rewrites such as `updateMerkleRoot` are not counted. Rust has no
  pre-load gate: it reads the inputs every cadence and
  recomputes when the fingerprint changes, so a node write, which changes the
  tree, shows at its next cadence.
- **Rust reads** the drawers, tunnels, KG facts and node tree through the
  GeniusLocusKit coordinator (`all_drawers`, `all_tunnels`,
  `recall_kg_facts_background`, `estate_node_tree`), holding the coordinator
  lock for the four reads only.

### Performance guard

Swift logs at INFO when the two SubstrateML calls exceed 500ms:
`graphTopology took N.NNs for K nodes, consider the scheduled-snapshot
path`. Compute-on-read at ~2.2k nodes measures ~0.5–0.9s end-to-end
(including estate reads); the scheduled-snapshot architecture (autonomic
governor pass → ObserverSink store → moot-mgr reads materialized values)
is the designated successor.

---

## § 12: Recall-driven dreaming (v2)

> **Status: implemented in both ports.** This section is the normative form
> of the recall-driven dreaming contract and the shipped behavior: the
> dreaming queue drain (`EstateDreamingReader.drainDreamingWindow` /
> `drain_dreaming_window`), the persisted co-recall counts
> (`DreamingDaemonState.coRecallCounts` / `co_recall_counts`) and the
> four-cadence REM table (`RemCycleTable.swift` / `rem_cycle_table.rs`,
> OMEGA included) replace the v1 co-location candidate model. The
> ALPHA timer cadence remains `DreamingPolicy.tickIntervalMs` (default
> 300 000 ms, § 9 C-1). The contrastive-confidence and EWC++
> *math* (§ 12.5) is unchanged from v1: only the candidate **source**,
> **trigger**, and **schedule** change. REM-ALPHA routes passing pairs to the
> GLK sink for the R-284 dreamed-tunnel write and same-id unretire (§ 12.6,
> § 12.8) in both ports.

### § 12.1: Two association channels

Tunnels enter the estate by two channels that meet only in the tunnel store,
distinguished by `tunnels.provenanceBitmap`:

- **Declared**: palace `tunnels.json` and vault wikilinks, imported directly
  via VaultKit PalaceBridge. Not inferred. Provenance = declared.
- **Emergent**: REM-ALPHA routes gated recall-evidence pairs to the
  GeniusLocusKit dream sink under R-284. Provenance = dreamed.

REM-ALPHA suppresses pairs with an active dreamed tunnel or a declared
tunnel, so it never sends a declared pair to the sink. Dreaming never retires
declared tunnels (§ 12.8).

### § 12.2: The dreaming queue

Dreaming is recall-sourced. The recall verbs, beside queueing their trace rows
for `recall_trace` (GENIUSLOCUSKIT_SPEC "Reward traces leave the reply path"),
enqueue a **dreaming item** onto the **one per-estate queue** under
`stream_id="dreaming"` (one queue per estate, many streams by type; backend by
the estate's storage class (an encrypted SQLite queue DB for SQLite estates,
Postgres for Postgres, InMemory for ephemeral; never a plaintext maildir for a
private estate) see QUEUEKIT_SPEC § 3 and the recall-driven dreaming contract Decision 7). The item is the
HLC-stamped set of drawer ids **used** in that recall (the reward targets);
items with fewer than two used drawers are not enqueued (no pair possible).
Enqueue is batched (one commit per batch). "Dreaming fires" = a **stream-scoped
drain** of the `"dreaming"` stream; `pending_count(stream:"dreaming") == 0` is
the cheap trigger (empty ⇒ no work, no scan). `recall_trace` stays the durable
record consumed by the longer-window REM cycles (§ 12.6 THETA) and crash
recovery: it is not the live ALPHA feed (the queue item carries the per-event
co-recall grouping directly).

### § 12.3: Co-recall pairing (candidate generation)

A candidate pair `(a, b)` is generated when `a` and `b` appear in the **same
drained recall item** (recalled together), `a < b` by id (canonical order).
There is **no co-location/room enumeration**: the v1 O(room²) all-pairs
builder is removed. Candidates may span rooms (cross-room association is
intended). A drain unions the items in its claim window and emits the distinct
co-recall pairs over that union.

### § 12.4: `attempts` = co-recall count

`minAttempts` (3) gates on how many distinct recall events have paired
`(a, b)`: the **co-recall count**, maintained in a persistent per-pair store
updated per drained window. (v1 used room size; v2 uses co-recall frequency, a
strictly stronger "seen together ≥ N times" signal.)

### § 12.5: Decide math (unchanged from v1)

Per candidate, in canonical order: contrastive confidence, then EWC++ blend,
then gate. Reward is per-target (`used → 1`, else `0`), meaned over the pair's
two endpoints. REM-ALPHA reads rewards from the recall traces in its reward
window, which starts one `tickIntervalMs` before the cycle's `now`. The
bound is a whole epoch millisecond, the form `recall_trace.recalledAt` is
stored in, so a window built from it is exactly one tick wide. Three forms
give the same instant, in both ports:

- **From epoch milliseconds:** `DreamingPolicy.remAlphaRewardWindowSinceMs(nowEpochMs:)`
  / `neuron_kit::rem_alpha_reward_window_since_epoch_ms(policy, now_epoch_ms)`
  returns `now_epoch_ms - tickIntervalMs` exactly, saturating at the `Int64` /
  `i64` range, with no clamp at zero (callers clamp). An integer-millisecond
  caller uses this form.
- **From an instant, in milliseconds:** `remAlphaRewardWindowSinceMs(now:)` /
  `rem_alpha_reward_window_since_ms(policy, now_epoch_secs)` turns `now` into
  epoch milliseconds through SubstrateTypes' one conversion (`EpochMillis.from`
  / `epoch_millis_from_secs`: round to the nearest millisecond, NaN gives 0,
  out of range clamps; SUBSTRATETYPES_SPEC § 5.13), then applies the
  epoch-millisecond form.
- **From an instant, as an instant:** `remAlphaRewardWindowSince(now:)` /
  `rem_alpha_reward_window_since(policy, now_epoch_secs)` returns the
  millisecond form as a `Date` / as epoch seconds (milliseconds over 1000).

Every NeuronKit narrowing of seconds to milliseconds goes through that
SubstrateTypes conversion, the governor's recall-window bound included, so
one tick uses one rule. Swift's `DreamingDaemon` and Rust's
`AutonomicGovernor` (for the dreaming reader it builds) call these forms.
Status: NeuronKit's change on its zone floors to the millisecond through its
own helper instead of the SubstrateTypes conversion; the move onto
SubstrateTypes, and the removal of that helper, is owed, and none of these
forms is on develop yet.

- `contrastiveConfidence(mean) = exp(mean/τ) / (exp(mean/τ) + exp(baseline/τ))`
  with `τ = temperature = 0.2`, `baseline = minSuccessRate = 0.6`. Empty
  evidence ⇒ 0. Computed in f64, returned as f32.
- `effective = max(raw, consolidated[key] · ewcRetention)`, `ewcRetention = 0.9`.
- emit iff `effective ≥ minConfidence (0.7)` AND `coRecallCount ≥ minAttempts (3)`
  AND no tunnel in the cycle's suppression input AND not a this-cycle
  duplicate. THETA also suppresses prior proposals; a key leaves that set once its
  pair has an active tunnel in this suppression input, and the pair can be
  proposed again after that tunnel retires. THETA's suppression input is
  its active dreamed tunnels plus every active declared tunnel from the same
  declared read ALPHA uses: not tombstoned, dreamed provenance bit 0 clear, both
  drawer endpoints present, lifecycle active, not retired (bit 13 clear); a
  retired, non-active or tombstoned tunnel, declared or dreamed, does not
  suppress THETA, so its association can re-form. ALPHA's suppression input is
  its active dreamed tunnels plus every declared tunnel: not tombstoned, dreamed
  provenance bit 0 clear, both drawer endpoints present, of any lifecycle,
  retired or not (GLK's declared class, read through `allTunnels` /
  `all_tunnels`). ALPHA passes an empty prior-proposal set; it neither reads
  nor updates proposal history.
- R-284 routes each passing REM-ALPHA candidate to the GLK sink to create a
  dreamed tunnel or unretire the pair's retired dreamed tunnel (§ 12.6, § 12.8).
  THETA continues to file proposals.

### § 12.6: The REM schedule

Dreaming is one engine parameterized by `(window, decay, breadth, prune,
retire)` at four cadences:

| Cycle | Cadence (default) | Job | Scope | Tunnel writes |
|---|---|---|---|---|
| **REM-ALPHA** | 300 s | drain the queue → form fresh co-recall tunnels | just-recalled set | gated dreamed create or audited unretire through GLK (R-284) |
| **REM-THETA** | daily | consolidate cross-event links; EWC decay; bump `attempts` | last day of `recall_trace` | propose + adjust |
| **REM-BETA** | weekly | prune the consolidated + co-recall-counts stores by last co-recall age (memory-only) | internal stores | none |
| **REM-OMEGA** | biweekly | retire dreamed tunnels no longer reinforced by recall | shipped dreamed tunnels | retire |

REM-ALPHA sends passing pairs in one batch to the dream sink, with canonical
smaller endpoint as source, `changedBy` = `dreaming-daemon`, and cycle `now`.
The adapter supplies passed gates, fresh UUIDs and a limit equal to batch size;
Rust converts the cycle time to epoch milliseconds at the I/O edge. The sink
sets dreamed provenance bit 0 on create. Swift rethrows a GLK error unchanged,
aborting the cycle before its diary; Rust records `write_dreamed_tunnels: <error>`
in `write_errors` and continues. The report records pairs sent in
`dreamedTunnelPairs` / `dreamed_tunnel_pairs` and proposals filed in
`proposalsEmitted` / `proposals_emitted` (empty for ALPHA). Other cycles report
no dreamed pairs. A declared pair is suppressed before the sink: it counts in
`suppressedDuplicates` / `suppressed_duplicates` (the diary's `suppressed`), not
in `dreamedTunnelPairs` or the `dreamed_tunnels` tag, and consolidation still
folds for it, as for an active dreamed pair. The diary format is unchanged and
ALPHA writes `proposed 0`.
See GENIUSLOCUSKIT_SPEC § 9 Dreamed tunnels and GENIUSLOCUSKIT_INTERFACE Dream sink.

All four are bounded by recall activity (recalled-set²), never by estate shape.

**REM-BETA prune rule (S-623, S-638).** Each consolidated and co-recall entry carries
the time its pair was last co-recalled, set when ALPHA or THETA counts a
co-recall of the pair. BETA drops an entry from both stores when the pair was
last co-recalled more than `DreamingPolicy.betaPruneWindowSeconds` /
`beta_prune_window_secs` before the cycle's `now`, unless the pair is
confident: consolidated confidence ≥ `minConfidence` and co-recall count ≥
`minAttempts` (a NaN confidence is not confident). It then drops consolidated
entries below `betaPruneFloor` (0.01) and co-recall counts with no
consolidated entry. The window defaults to 1,209,600 s (14 days), a provisional
value until the arrival rate of new pairs is measured (S-638): an
unconfident pair lives at most 21 days (window plus one BETA period) after
its last co-recall, so the stores hold at most the confident pairs plus 21
days of distinct co-recalled pairs. State saved before entries carried times
loads with none; ALPHA, THETA and BETA stamp such an entry with their own
`now` before acting, so nothing is dropped on the first BETA after load and
the first age drop comes one window after the first cycle.

#### § 12.6.1: THETA basis-retrain duty (v1.12.0)

Each REM-THETA fire triggers a full corpus basis retrain on the estate's
attached Corpus (if any). Distributional embedding bases freeze their
vocabulary at training time; the ALPHA corpus-growth probe fires on
vocabulary GROWTH, but quiescent estates (content changes in kind rather
than in raw word count) can go stale without an unconditional daily
retrain. Attaching the retrain to the existing 24 h THETA gate ensures
every live estate refreshes its embedding basis at least once per day,
matching the "no stale basis without a manual `moot_reindex`" promise.

**Seam:** `ThetaBasisRetrainHook` (Swift protocol / Rust trait): injected
into `DreamingDaemon` at construction time (nil/None-defaulted). The daemon
calls the hook once per THETA gate invocation (on BOTH the consolidation
path AND the early-return / no-data path). Hook failures emit `theta_retrain_error` once and do NOT abort the THETA cycle. A LocusOnly estate
with no Corpus registered passes nil/None and the duty is silently skipped.

**Production adapter:** Swift: `EstateThetaBasisRetrainHook` (wired by
`GovernorDaemonSeams.estate`, `Governor/GovernorDaemonSeams.swift:55`, and
handed to the daemon by `AutonomicGovernor`) pays GLK's retrain-basis duty as a
claimed QueueKit job: one `enqueueDuty` and one `drainDuty` of `.retrainBasis`
through `runRetrainBasisDuty` (`Dreaming/runRetrainBasisDuty.swift`), reading the
drain report's `unitsPaid` (`Dreaming/runRetrainBasisDuty.swift`), so a
dreamer that dies mid-retrain leaves a reclaimable job. Rust: the governor does
not inject a hook; `theta_retrain_basis_duty`
(`rust/src/autonomic_governor/theta_retrain_basis_duty.rs`, called from
`AutonomicGovernor::tick`) runs a claimed `DutyKind::RetrainBasis` job
through `run_retrain_basis_duty` (`run_retrain_basis_duty.rs`), which ALPHA's
`alpha_retrain_basis_duty` shares. Under a short coordinator lock it enqueues and
claims the job; with the claim held it calls GLK `basis_retrain_began`, reads
`retraining_budget()` and opens the rebuild span. It retrains with
`bounded_retraining::reindex_with_budget_reporting` under that budget outside the
lock. Under a second short lock it completes the job, closes the span, calls
`record_retrain_outcome(handle, completed)` on `Ok` (nothing on `Err`), and calls
`basis_retrain_ended` on every exit (a lock poisoned after the retrain skips all
but `basis_retrain_ended`). So a degraded retrain is recorded in GLK and
the resident does not queue it again on this open, a completed one settles the
retrain's census, and each governor retrain raises the recall generation. Against
a tick whose claim is held elsewhere, a completed or refused retrain raises it by 3
and a degraded one by 2 (`tests/integration/retrain_outcome_record_tests.rs:124-130`,
the THETA and ALPHA cases). The retrain reports `theta_retrain`,
`theta_retrain_degraded` or `theta_retrain_error` (§ 10.1).

**HNSW graphs:** THETA calls nothing on the HNSW maintenance seam. The
retrain publishes through `publishShadowRegistry(modelIDs:into:)` (Rust
`publish_shadow_registry_into`), and then CorpusKit's post-publish loop
rebuilds each trainable model's HNSW graph from its new serving rows
(`rebuildHNSWIndex(for:)` / `rebuild_hnsw_index`; CorpusKit
`CorpusContentEngine+ReindexImpl.swift:218-221`,
`content_engine/reindex_impl.rs:296-303`). Graph membership between rebuilds
is held by SYNAPSEKIT_SPEC B-13h's install guard.

**Invariant:** `now` is always caller-injected (the cycle's deterministic
timestamp); the hook MUST NOT read the system clock internally.

**Completion signal:** the hook returns `Bool` via Swift `async throws` and
`Result<bool, DreamingError>` in Rust: `true` / `Ok(true)` means every provider
retrained; `false` / `Ok(false)` means at least one
provider was skipped at its retraining backstop, i.e. a DEGRADED retrain, or that
no retrain ran here because another process holds the retrain-basis claim lease
or no retrain job was claimed. A throw / `Err` is an error, including a refused
retrain-basis enqueue or a failed claim (`estateNotOpen` on a closed estate
included). The completion signal
distinguishes a fully completed retrain from one that was degraded or did not run. This applies
identically to the ALPHA corpus-growth probe's `reindex(now:)` seam
(`CorpusGrowthProbe` / `EstateCorpusGrowthProbe`), which shares the same
completion-signal contract. Callers on both the ALPHA and THETA paths in
`DreamingDaemon` advance the persisted vocabulary baseline
(`lastReindexVocab`) ONLY when the retrain reports `true`. A DEGRADED
(`Ok(false)`) retrain is reported as `theta_retrain_degraded` and leaves the baseline unchanged, so the next
cycle retries against the same unadvanced baseline instead of silently
treating a partial retrain as if the full corpus had been reindexed.

#### § 12.6.2: Performance-health duty (v1.13.0)

Each 24 h window, a timing-derivation health duty is scheduled by the maintenance
daemon (`MaintenanceDaemon`), gated on `lastPerformanceHealthAt` /
`last_performance_health_epoch_secs`. It pages the estate audit log from a
persisted watermark, derives INGEST and CYCLE timing samples via
`NeuronKit.deriveTimings`, and emits the results through the existing
`Intellectus.report(.metric(...))` path: the same `PersistenceStatsSink` write
path the resident observer uses for live samples (D6 boundary expansion;
see `docs/decisions/DECISION_OBSERVER_AGGREGATION_2026-08-14.md`).

**Metrics emitted** (11 total, all under `neuronkit.perf_health.*`):

| Metric | What it measures |
|---|---|
| `ingest_p50_ms` / `ingest_p95_ms` | INGEST p50 / p95, epoch ms |
| `cycle_vector_p50_ms` / `cycle_vector_p95_ms` | CYCLE_VECTOR p50 / p95 |
| `cycle_novel_p50_ms` / `cycle_novel_p95_ms` | CYCLE_NOVEL p50 / p95 |
| `cycle_novel_unbounded` | rows with no novel-term marker |
| `cycle_dreamt_p50_ms` / `cycle_dreamt_p95_ms` | CYCLE_DREAMT p50 / p95 |
| `cycle_dreamt_unbounded` | rows with no dream-end marker |
| `ingest_sample_count` | count of rows measured in the window |

**Watermark discipline:** the HLC physical-time watermark is persisted in
`MaintenanceDaemonState.performanceHealthWatermarkMs` /
`performance_health_watermark_ms`. Each successful duty call advances the
watermark to the last event's HLC physical time; each event is measured
exactly once across restarts (A6 contract, `deriveTimings`'s
`sinceExclusiveMs` guard handles the overlap at the cursor millisecond).

**Seam:** `PerformanceHealthDuty` (Swift protocol / Rust trait): injected
into `MaintenanceDaemon` at construction time (nil/None-defaulted). Failures
are caught and reported as `neuronkit.perf_health.duty_error`; they do NOT abort the maintenance cycle; the watermark
is NOT advanced on failure so the next due cycle retries the same window.

**Production adapter:** `EstatePerformanceHealthDuty` (wired in the Swift
`AutonomicGovernor`, `Governor/AutonomicGovernor.swift:329`). Page size 2 000
events, max 10 pages per duty call. Each p50 / p95 pair is emitted under the
base name plus `_p50_ms` / `_p95_ms`; a duty failure emits
`neuronkit.perf_health.duty_error` (§ 10.1).

Rust: `EstatePerformanceHealthDuty` is installed by the governor's
`build_inner` through `MaintenanceDaemon::with_duty`. It holds a GLK
coordinator and estate handle, with no DrawerStore field or import.
`run_cycle_scoped` reports `health_duty_due` at step 6.5; the governor's
maintenance-category closure detaches the duty, releases both its coordinator
and maintenance guards, and then runs it through `EstateCoordinator::audit_events`.
It never acquires the coordinator lock while holding the maintenance mutex.
Swift executes the duty inside its cycle; this is an ordering difference of
the same value/metric contract. Rust `run_cycle` executes a due duty for a
standalone caller, which must hold no locks the duty acquires.
Page size, page cap, watermark discipline, the empty-window rule and the
uppercase hyphenated estate tag match Swift. Only success advances the
watermark and last-run time. A failure retains both for retry and emits
`neuronkit.perf_health.duty_error` with the originating cycle's `cycle` tag,
even if another maintenance cycle runs while the duty is detached.

**Cadence constant:** `healthDutyCadenceSecs = 86_400` (24 h), matching the
`thetaCadenceSecs` constant used by the DreamingDaemon THETA gate.

**Invariant:** `now` is always caller-injected; the duty MUST NOT read the
system clock internally.

### § 12.7: Trigger modes and the forked dreamer

The trigger mode selects **who drives** dreaming, decoupled from § 12.6:

- **`.timer`**: a resident scheduler (the governor) ticks and runs due cycles
  in-process; no fork. Default for `serve --http`.
- **`.event`**: no loop; dreaming runs in a short-lived `mootx01 dream`
  process launched by an operator, a script, or the `mootx01 drain` finisher.
  A stdio `serve` spawns nothing (GeniusLocusKit § DUTY_LIFECYCLE). Default
  for stdio.
- **`.hybrid`**: resident loop plus event pokes (low-latency ALPHA on a large
  recall). Optional.

`mootx01 dream` (sibling of `mootx01 drain`): takes the dreaming drain-lease
(heartbeat-TTL; at most one dreamer per estate) and heartbeats it for its whole
life, computes due-ness itself (ALPHA if queue non-empty; THETA/BETA/OMEGA if
their persisted last-run is overdue), runs the due cycles, pays one bounded
batch of each row-debt duty, exits. It is the coordinator, never the settle
loop; `mootx01 drain` settles.

### § 12.8: OMEGA provenance rule

OMEGA's retire predicate is `provenance = dreamed AND not reinforced by recall`.
It MUST NOT retire a declared tunnel (§ 12.1). Retirement is reversible: a
retired tunnel is flipped via an `operationalBitmap` bit (no Bool stored field)
and audited. No hard delete.

R-284 (implemented in the GLK sink in both ports): revival is an
audited unretire under the same tunnel id. When a REM-ALPHA candidate passes
§ 12.5 for a pair whose dreamed tunnel is retired, the GeniusLocusKit dream sink
clears that tunnel's retired bit (bit 13) and writes no new tunnel row. No
`associate` step is involved. A declared tunnel is never touched. When the pair
has an active dreamed tunnel or a declared tunnel, ALPHA suppresses the
candidate and nothing is unretired. OMEGA retire
and the ALPHA route to the dream sink are implemented in both ports.

### § 12.9: Bulk-import intersection

A massive import (palace corpus, vault) has ≈ zero intersection with
recall-driven dreaming: import feeds the encode pipeline, writes no
`recall_trace`, enqueues no dreaming items, so all four REM cycles stay idle.
Imported content is dream-eligible only once it is later co-recalled. Declared
tunnels (§ 12.1) arrive at import time through the declared channel, not
dreaming.

### § 12.10: Conformance vectors (v2)

Canonical input → output, asserted bit-identically in both ports. Float values
are the f32 narrowing of the f64 computation.

**CV-D1: contrastive confidence** (`τ = 0.2`, `baseline = 0.6`):

| endpoints rewarded | mean | confidence (f32) |
|---|---|---|
| neither | 0.0 | `0.0474258736` |
| one | 0.5 | `0.3775406778` |
| both | 1.0 | `0.8807970881` |

**CV-D2: EWC++ blend** (`effective = max(raw, consolidated · 0.9)`):

| raw | consolidated | retained | effective |
|---|---|---|---|
| 0.8807971 | 0.0 | 0.0 | 0.8807971 |
| 0.0474259 | 0.95 | 0.855 | 0.855 |
| 0.3775407 | 0.90 | 0.810 | 0.810 |

**CV-D3: co-recall pairing.** A recall item with used set `{A, B, C}`
(`A < B < C`) generates exactly the pairs `(A,B), (A,C), (B,C)` in canonical
order; a used set of size < 2 generates none and is not enqueued.

**CV-D4: gate + `attempts` (the v2 contract).** Pair `(A,B)`, both endpoints
rewarded (raw = 0.8807971 ≥ 0.7, confidence PASS), no prior consolidation:

| co-recall # | coRecallCount (attempts) | emits? | why |
|---|---|---|---|
| 1 | 1 | no | attempts < 3 |
| 2 | 2 | no | attempts < 3 |
| 3 | 3 | **yes** | confidence ≥ 0.7 AND attempts ≥ 3 |

**CV-D5: never-emittable.** A pair whose endpoints are not both rewarded has
confidence ≤ 0.3775406778 < 0.7 and never emits regardless of `attempts`
(the basis for the recall-gated candidate reduction).

---

*End of NeuronKit Specification.*

## Security repair contract

### Runtime signal reconciliation

The Rust resident host may reconcile standing-signal registrations before a
governor tick. A reconciliation failure skips that tick so a stale
registration cannot fire while its authorization cannot be established.
Signal removal is idempotent and removes its subscriptions.

### Governor stop and join

A host that owns an estate's governor can stop it and confirm that no
governor work survives. The contract is the same in both ports.

- **Stop is requested, never forced.** A stop request never interrupts a
  tick. A tick that has begun runs to completion. The loop then exits
  without starting another tick.
- **A stop wakes the inter-tick sleep.** A loop asleep between ticks returns
  at once. It does not wait out the base tick.
- **No new duty starts after a stop request.** After a stop request, no new
  duty Task starts. Duties already running are awaited, never cancelled.
- **Stop is idempotent and non-blocking to request.** Requesting a stop
  twice has the effect of one request.
- **Join waits for exit.** After a join returns successfully, the loop has
  exited and no governor work for that loop is running. The Rust port joins
  its own thread. The Swift port awaits the run loop and every in-flight duty
  task.

Rust ports the contract as `GovernorStop`, `GovernorThread` and
`AutonomicGovernor::spawn`. Swift ports it as `requestStop()`,
`isStopRequested` and `stop() async`. The interface document gives the
signatures.

### Governor change watermarks

The graph-centrality duty's default cadence is 6 hours (21 600 000 ms), the same as graph analytics.
The graph-centrality and topology duties skip a cadence when the estate has
not changed since their last run. The graph-centrality duty in both ports,
and the Swift topology duty, read their change watermark BEFORE they load
their inputs, and that pre-load value is the one stored after the run; the
Rust topology gate reads `topology_change_signature` before the reads and
stores that pre-load value after a write that lands. A write
that lands while a duty is loading or computing is therefore never recorded
as seen: the next cadence finds the watermark changed and loads again.

Topology window: the topology duty also holds the instant of its last completed full read, and re-reads a moved
signature only once 6 hours (the graph-analytics window, `autonomicGovernorGraphWindowMs` / `GRAPH_WINDOW_MS`) have passed.

- Swift: `graphCentralityScan` and `topologySnapshotDuty` read the change
  signature before the load and store that value.
- Rust: the centrality duty and the graph-analytics duty capture GLK
  `topology_change_signature` before they run; the centrality duty stores it
  after a successful run only (`last_centrality_signature`), and graph
  analytics stores it whatever the handler's outcome
  (`last_graph_analytics_signature`; § Governor duties: graph analytics and
  HNSW reclaim). The Rust topology gate compares `topology_change_signature`
  read before the reads, then the fingerprint built from the rows and node
  tree it loaded, so a later write changes the next fingerprint.
- Rust's centrality duty reads its inputs (live drawers, tunnels, KG facts)
  through GLK `all_drawers`, `all_tunnels` and `recall_kg_facts_background`,
  the gate-free background form of `recall_kg_facts`
  (`rust/src/autonomic_governor/graph_centrality_duty.rs`); the preference
  producer reads its live-drawer count through
  `rust/src/autonomic_governor/live_drawer_count.rs`. GLK refuses those reads
  on a quiesced or draining estate. A refused read, or a poisoned coordinator
  lock, is logged as that producer's error; the producer runs no duty,
  stamps no cadence and records no signature, so the next tick reads again
  (`rust/src/autonomic_governor/autonomic_governor_impl.rs`). Status: the
  Rust graph-analytics and centrality gates on `topology_change_signature`
  are in NeuronKit's governor-gate change, not yet on develop; until it
  lands, Rust's centrality duty gates on change counts. Swift's graph-centrality scan reads its inputs through
  GLK `allDrawers`, `allTunnels` and `recallKGFactsBackground`
  (`Governor/AutonomicGovernor.swift:787`-`:789`, bound in
  `Governor/GovernorGraphSubstrate.swift:32`-`:34`), and a throwing
  scan is logged and never reaches `tick()` (`:513`, `:535`).

### Governor duties: graph analytics and HNSW reclaim

Both ports run the graph-analytics duty and report the HNSW reclaim. Both
report them on the governor report, under the same field meanings.

- **Graph analytics cadence.** The host injects a graph-analytics handler. The
  resident host uses it to run the per-wing Keystones and Constellation scan.
  The duty is due on the governor's first tick and then whenever at least the
  cadence has elapsed since it last fired and the estate changed since then
  (GENIUSLOCUSKIT_SPEC § Calm scheduling). The default cadence is 6 hours
  (21 600 000 ms). A cadence of 0 fires on every tick. Each due tick passes the
  governor's injected `now` to the handler unchanged.
- **Graph analytics report.** `graphAnalyticsFired` (`graph_analytics_fired`
  in Rust) is true when the cadence elapsed this tick, the change-signature
  read answered and the duty went on to its work. It does not depend on
  whether a handler is installed, and it does not depend on whether the
  handler succeeds. A handler error is logged and never reaches the report.
  Once the signature read has answered, the cadence advances and the estate's
  change mark is recorded whatever the handler's outcome, so a failing handler
  is not retried until the estate changes again or the governor restarts
  (§ Calm scheduling, no pass repeats while it pays nothing). A refused or
  failed signature read is the one exception: the next bullet.
- **Graph analytics on a quiesced estate.** The change gate reads GLK's
  topology change signature, which GLK refuses on a quiesced or draining
  estate. A refused gate read is handled as a refused centrality read is: it
  is logged, the handler is not called, `graphAnalyticsFired` is false, and
  the duty stamps no cadence and records no change mark, so the next tick
  reads again. NeuronKit makes no mount-state check of its own; the refusal is
  GLK's.
- **A refused or failed gate read stamps nothing.** The same rule holds for
  all three governor gate reads, graph analytics, graph centrality and the
  topology snapshot, in both ports. When the read that decides whether the
  duty runs is refused or fails, the duty logs it, runs no work, stamps no
  cadence and records no change mark or counts, and reports that it did not
  fire; the next tick reads again. A retry each tick costs a mount-state check
  and no disk read while the estate is quiesced, and stops when the estate
  closes. With no topology duty, or with monitoring off, the topology gate
  reads nothing and fires on cadence: there is no load for it to guard. Graph
  analytics reads its gate whether or not a handler is installed (Graph
  analytics report). The rule covers the gate read only. Once the gate read has
  answered, the cadence is stamped; a failure after that, including the
  duty's own reads refused because the estate was quiesced after the gate
  read, is a duty failure, handled as any duty failure is: it is logged and
  does not take back the cadence already stamped, so the duty waits for its
  next cadence, in both ports. Status: not built; the ports stamp the cadence
  before the gate read today.
- **HNSW reclaim report.** `hnswReclaimFired` (`hnsw_reclaim_fired` in Rust)
  is true when the REM-BETA cycle is due this tick and an HNSW maintenance
  handle is installed on the governor. The BETA cycle then dispatches
  compaction and `reclaimSupersededGenerations` to that handle. The flag is set
  whatever the cycle's outcome. It is false when BETA is not due or no handle
  is installed.

One behaviour differs by port. Rust calls the graph-analytics handler
synchronously on the governor thread, with no coordinator lock held. The
handler locks the coordinator itself. Swift runs the handler as a tracked
duty Task, so `tick` does not await it, and `stop()` awaits it under the stop
contract above. The cadence gate, the report field and the `now` argument are
the same in both ports.
