---
title: SubstrateML Specification
version: 5.0.2
status: active
date: 2026-12-23
description: "Behavior and invariants for SUBSTRATEML."
spec_type: kit
authors: MOOTx01 maintainers
relates_to:
  - docs/reference/SUBSTRATEML_INTERFACE.md
  - docs/reference/SUBSTRATETYPES_SPEC.md
  - docs/reference/SUBSTRATEKERNEL_SPEC.md
  - docs/reference/SUBSTRATELIB_SPEC.md
  - docs/engineering/HARNESS_REFERENCE.md#6-the-four-package-substrate-split
  - docs/engineering/GENIUSLOCUS_ENGINEERING_COOKBOOK.md
purpose: |
  SubstrateML is Layer 3 of the four-package substrate: the
  cold-path and federation-driven algorithms over the value types
  in SubstrateTypes and the kernel primitives in SubstrateKernel.
  It owns the audit-log fold, the matrix decay model, Bradley-Terry
  preference estimation, NMF factorization, FFT, eigenvalue
  centrality, random walks, lattice distance, anomaly detection,
  community detection, feature extractors for ambient signals,
  float-input SimHash, the moment-summary windowed roll-up,
  partial-state recall, the pairing handshake, the tier-contribution
  fingerprint, the tier-ascending federation query, the
  action-outcome matrix, the DP-OR temporal reduction, the LLM
  calibration curve, the temporal-compression window, the sparse
  PPMI kernel, the deterministic contradiction projection with its
  meeting-decision grammar, and the token-compaction transform. The
  companion INTERFACE document carries the bilingual signatures.
---

# SubstrateML Specification

## Sparse PPMI kernel

For directed pair counts C(a,b), row sums r(a), column sums c(b), and
Z = sum_b c(b)^alpha, the kernel computes
`max(0, log2(C(a,b)) + log2(Z) - log2(r(a)) - alpha * log2(c(b)))`.
Defaults are alpha 0.75, keep 32, work limit 1,000,000. Keep must be 1–32,
alpha finite and in (0,1], and the work limit nonnegative. Identical duplicate
pairs count once; conflicting duplicate counts, overflow, invalid IDs and
nonfinite intermediate values are errors. Zero mass yields no neighbor.

Work is twice the distinct pair count. If the limit is insufficient, return
an incomplete result with no partial neighbors. Positive scores sort descending,
then by term ID. Encoding uses half-away-from-zero rounding of score × 1000,
saturated to signed Int16 maximum. Numeric tolerance applies across ports;
platform logarithms are not universally byte identical.

CorpusKit owns cohort admission, cancellation around the operation, revision
checks and publication. The kernel has no cancellation callback or storage.
Existing NMF and Jacobi SVD APIs serve room topics and scoped LSA unchanged.

## § 1: What this package is

SubstrateML is the cold-path and federation-driven algorithm layer.
"Cold-path" means: invoked during the dreaming pass, maintenance
daemons, federation handshakes, or other off-hot-path workflows.
"Federation-driven" means: the algorithms that compute artifacts
peers exchange, tier-contribution fingerprints, federation queries,
the pairing nonce.

This package is a **Lib**: pure functions and value types with no
managed state, no actors, no lifecycle, no I/O. Algorithms here
operate on values from SubstrateTypes (rows, fingerprints, HLC,
matrices), call into SubstrateKernel for hot-path primitives where
needed (SimHash signing, Hamming distance, OR-reduce), and return
new values.

The split between SubstrateKernel (hot path) and SubstrateML (cold
path) tracks the §17.6 cookbook performance gate: kernel operations
have hard latency budgets and run on every audit-write hot path;
ML algorithms have no such budget and run during dreaming, on
periodic compaction, or on federation events. A consumer reaching
for an algorithm here can assume it allocates, may take
milliseconds-to-seconds on realistic inputs, and is intended to
run off the hot path.

## § 2: Scope

This specification defines:

- **Audit log fold** (`AuditLogFold`): the projection that
  reconstructs visible row state from the G-Set audit log,
  ordered by HLC.
- **Matrix decay model** (`MatrixDecay`, `DecayingMatrix`): the
  half-life-based aging applied to MatrixC/O/T per cookbook §6.
- **Bradley-Terry preference estimation** (`BradleyTerryEstimator`):
  online SGD per cookbook §8.12.
- **NMF factorization** (`NMFAlternatingLeastSquares`): non-negative
  matrix factorization per cookbook §8.6.
- **FFT and rhythm detection** (`FFT`, `RhythmResult`): per cookbook
  §8.7.
- **Eigenvalue centrality** (`EigenvalueCentrality`): graph
  centrality over the tunnel graph, cookbook §8.9.
- **Random walks** (`RandomWalks`, `SplitMix64`): random walks
  with a deterministic PRNG for reproducibility, cookbook §8.10.
- **Sampling** (`Sampling`): deterministic continuous-distribution
  samplers (Normal via Box-Muller, Gamma via Marsaglia-Tsang, Beta via
  the Gamma ratio) over `SplitMix64`, cookbook §8.17. The sampling math
  underneath the Thompson-Sampling dreaming-trigger bandit;
  conformance-gated to f64 bit-identity.
- **Shingle similarity** (`ShingleSimilarity`): character-shingle
  Jaccard set similarity (3-gram lowercase, `|∩|/|∪|` as f32),
  cookbook §8.20. The substrate home for the recall-ranking diversity
  (MMR) similarity term. NeuronKit's `HybridRecallEngine` rerank term and
  GeniusLocusKit's `RecallDirector` unionBest dedup term delegate here in
  both ports; conformance-gated to f32 bit-identity.
- **Cohesion roster** (`CohesionRoster`): the integer bookkeeping behind
  the incremental per-chest anomaly sweep (ADR-026): 24-bit fixed-point
  quantisation of the shingle Jaccard, exact Int64 sums per member, add /
  remove / replace, and the z-score flags over the sums.
- **Content fingerprint** (`ContentFingerprint`): a 256-bit feature
  SimHash of a text's character 3-shingles, the chest placement key input
  (LocusKit § 12). A pure function of the text; no manifest, no families.
- **Lattice distance** (`UDCTreeDistance`, `LatticeDistance`,
  `LatticeAnchorStr`, `WikidataAdjacencyProvider`): distance
  between two lattice anchors per cookbook §8.11.
- **Composite distance** (`CompositeDistance`): the weighted
  combination of semantic + temporal + lattice distances used by
  recall scoring per cookbook §8.5.
- **Anomaly detection** (`AnomalyDetection`): outlier detection
  in observation streams, cookbook §8.13.
- **Community detection** (`CommunityDetection`): community
  partitioning over the tunnel graph, cookbook §8.14. Two entry
  points: `detect` (Louvain phase 1: the per-level local-move
  engine) and `detectFull` (full Louvain: phase 1 + phase-2
  aggregation loop, with a Reichardt–Bornholdt resolution
  parameter, default 1.0).
  - `detect` carries a documented **pair-locking limitation**: on
    graphs dominated by strongly-bonded pairs (e.g. tunnel bonds,
    w = 1.0) with weaker star bonds (lattice bonds, w = 0.2),
    phase-1 local-move can never pull a member out of its pair:
    the move is strictly negative modularity. At resolution 1.0
    the pair partition is the true modularity optimum, so
    `detectFull(resolution: 1.0)` correctly preserves it.
  - The cure for pair-locking is the **resolution parameter**: a
    supernode with degree k and edge weight w into a target
    community merges whenever γ < w/k, scale-invariantly. Small γ
    (e.g. 0.05) absorbs pair supernodes into hub communities
    without merging large continents over weak bridges (their
    thresholds shrink as w_bridge/m).
  - **Determinism rules** (cross-leg bit-identity): candidate
    communities are evaluated in ascending label order (gain ties
    resolve to the lowest label); labels are canonicalized at
    every level (the label doubles as the supernode index);
    condensation accumulates in ascending node order and emits
    each supernode's adjacency in ascending neighbor order;
    internal weight lands twice on the supernode self-loop
    (degree-preserving: 2m is invariant across levels).
- **Feature extractors** (`FeatureExtractors`, `AmbientSampleRow`,
  `HealthKitSample`, `StreamSourceFlag`): extract featurized rows
  from ambient signal sources (CoreLocation, EventKit, HealthKit,
  ScreenTime, SystemTelemetry), cookbook §11.4.
- **Float-input SimHash** (`FloatSimHash`): SimHash variant that
  accepts external-provider float embeddings, cookbook §17.5.
- **Moment summary** (`MomentSummary`, `RowLite`): windowed
  statistical roll-up over recent rows, cookbook §8.16.
- **Partial state recall** (`PartialStateRecall`): recall against
  partial fingerprint masks, cookbook §11.7.
- **Pairing handshake** (`PairingHandshake`, `PairingNonce`,
  `PairingRecord`): federation peer-pairing protocol, cookbook §12.3.
- **Tier contribution fingerprint** (`TierContributionFingerprint`,
  `TierContribution`, `FederationCase`): federation per-tier
  contribution shape, cookbook §12.5.
- **Tier ascending query** (`TierAscendingQuery`, `TargetTier`,
  `PeerResponse`): federation query protocol, cookbook §12.7.
- **Action-outcome matrix** (`ActionOutcomeMatrix`,
  `ActionOutcomeKey`, `ActionOutcomeCell`): cookbook §6.5 keyed
  causal matrix.
- **DP-OR temporal reduction** (`DPORReduction`, `DPParameters`):
  differential-privacy-style temporal OR-reduce, cookbook §8.18.
- **LLM calibration curve** (`LLMCalibrationCurve`): confidence
  recalibration for external LLM outputs, cookbook §8.19.
- **Information theory** (`InformationTheory`): entropy / KL /
  mutual-information primitives.
- **Temporal compression** (`TemporalCompression`, `TemporalWindow`,
  `WindowLevel`): multi-level temporal-window roll-up, cookbook §15.2.
- **Association-rule mining** (`mineAssociationRules`, `AssociationRule`,
  `Item`, `MiningThresholds`): pairwise co-occurrence rules over `MatrixO`,
  cookbook §6.3. Pure engine: `MatrixO` + active row count + threshold scalars
  in, ranked `[AssociationRule]` out. No estate, no clocks, no I/O.
- **Bounded formal concept analysis** (`FormalContext`, `FormalAttribute`,
  `FormalConcept`, `BoundedConceptMiner`, `StabilityEstimator`): finds
  exact attribute closures (emergent provenance and about-ness clusters)
  over a materialized row × attribute context, with optional sampled
  Kuznetsov stability estimation. Pure engine: fully-materialized
  `FormalContext` in, ranked `[FormalConcept]` out. Randomness only when
  `stabilityBudget > 0` (deterministic via explicit seed).
  Bounding contract: seeds are by default frequent single attributes
  (`.single` mode); `.multi` mode additionally seeds from frequent
  2-attribute pairs; one closure per seed; deduplicated by intent; no
  full lattice enumeration. Stability is sampled-only, never exact.
  The audit-log-backed context builder lives in `GeniusLocusKit`
  (`EstateFormalConcepts`). The recipe wrapper lives in `CognitionKit`
  (`FormalConcepts`).
- **Bounded Duquenne–Guigues canonical basis** (`Implication`,
  `ConceptImplications`): computes sound logical implications over a
  `FormalContext` via bounded D-G pseudo-intent enumeration (Ganter &
  Wille §7). Every emitted implication holds universally: any row
  carrying all attributes in `premise` also carries all attributes in
  `conclusion`. Enumeration visits subsets of the attribute universe in
  non-decreasing size order (lexicographic within each size); each
  candidate is tested against the two D-G pseudo-intent conditions
  ((1) not closed, (2) all smaller pseudo-intent conclusions fit inside
  the candidate). Output is sorted for determinism (premise size asc,
  lex premise, lex conclusion). Two bounding caps: `maxImplications`
  (hard cap; `isTruncated == true` when triggered) and `maxPremiseSize`
  (size filter; never sets `isTruncated`). Both Swift and Rust
  implementations pass the four-way conformance gate on canonical vectors
  `concept_implications.json`. The estate-backed entry point lives in
  `GeniusLocusKit` (`EstateFormalConcepts.conceptImplications`). The
  recipe surface lives in `CognitionKit` (`FormalConcepts.Output.implications`).
- **Jacobi SVD** (`SVDResult`, `JacobiSVD`): deterministic one-sided
  cyclic Jacobi SVD for real matrices (m × n, m ≥ n). Used by
  the optional `LsaProvider` contract. It is outside default recall. Bit-identical
  across ports via fixed sweep count, fixed tournament column-pair order,
  scalar Float32, and a canonical sign convention.
- **Distillation pipeline** (`DistillationFeatureType`, `TypedDecayWeighting`,
  `DeltaType`, `DeltaAnalysis`, `DeltaFeatureExtractor`, `ExtractedFeature`,
  `DistillationSNR`, `FeatureGraph`, `DistillationScorer`, `DistillationInput`,
  `DistillationOutput`, `DistilledHeader`, `DistillationPipeline`): the
  five-stage cold-path memory distillation algorithm specified
  in § 5.24.
  Feature extraction is injected by the caller. Stage 2.5 rescues CONVERGENT
  features via `DeltaFeatureExtractor`. Consumed by NeuronKit's
  `distillCluster`. Inline recall hydration uses ContextDistillLib.
  As built, neither port defines a `DistilledHeader` type (see § 5.24.4).
- **ConflictCue** (`ConflictCueKind`, `ConflictCueResult`, `ConflictCue`):
  deterministic pairwise text-conflict screen with three cues (valueDivergence,
  negationAsymmetry, markerRevision). Backed by `ShingleSimilarity`. Consumed
  by GeniusLocusKit's `ContradictionScoutSignal` and AriaMcpKit's
  `moot_hunt_contradictions`. Both ports also carry a fourth, weakest cue,
  `wordExclusion`, whose score is clamped below the strong threshold (§ 5.25).
- **Deterministic contradiction projection** (`TypedConflictValue`,
  `TemporalBasis`, `ConflictSignature`, `ConflictRuleRegistry`,
  `ConflictEvaluator` and companions): the typed lane that proves a pairwise
  contradiction (§ 5.27), with its fixture ledger (§ 5.29).
- **Meeting-decision extractor** (`MeetingDecisionExtractor`): the
  controlled-decision grammar that turns transcript lines into proposed typed
  claims (§ 5.28).
- **Token compaction** (`TokenCompaction`): the fixed-table compaction
  transform and the integer token-count estimator (§ 5.30).

This specification does NOT define:

- API signatures: those live in `SUBSTRATEML_INTERFACE.md`.
- The value types these algorithms operate on: those live in
  `SUBSTRATETYPES_SPEC.md`.
- Hot-path primitives these algorithms call into: those live in
  `SUBSTRATEKERNEL_SPEC.md`.
- Verb mechanics that use these algorithms: those live in
  `SUBSTRATELIB_SPEC.md`.
- The dreaming daemon orchestration: lives in `NEURONKIT_SPEC.md`.
- The estate-backed `MatrixO` wiring that feeds `mineAssociationRules`:
  that belongs in `GeniusLocusKit`. SubstrateML owns the pure algorithm;
  GeniusLocusKit owns the estate-tier orchestration that supplies inputs.
- The estate-backed context builder that maps audit-log entries to
  `FormalAttribute` triples: that belongs in `GeniusLocusKit`
  (`EstateFormalConcepts`). SubstrateML owns the pure FCA engine;
  GeniusLocusKit owns the estate-tier orchestration that materializes
  the `FormalContext`.

## § 3: Position in the kit family

```
   Consumers (Swift):  SubstrateLib  LatticeLib  LocusKit  SynapseKit  CorpusKit
                       CognitionKit  NeuronKit   GeniusLocusKit  AriaMcpKit
   Consumers (Rust):   substrate-lib  locus-kit  synapse-kit  corpus-kit
                       (rust and rust/providers)  cognition-kit  neuron-kit
                       genius-locus-kit  aria-mcp-kit
                                   │
                                   ▼
                     ┌────────────────────────────┐
                     │ SubstrateML (THIS PACKAGE) │
                     └────────────────────────────┘
                       │        │          │            │
                       ▼        ▼          ▼            ▼
              SubstrateTypes  SubstrateKernel  ContextDistillLib  IntellectusLib
```

**Depends on:** `SubstrateTypes`, `SubstrateKernel`, `ContextDistillLib`,
`IntellectusLib` in both ports (Swift `Package.swift`; Rust `Cargo.toml`
crates `substrate-types`, `substrate-kernel`, `context-distill-lib`,
`intellectus-lib`). `ContextDistillLib` renders the complete source-ordered
distilled text (§ 5.24.4). `IntellectusLib` is the zero-dependency telemetry
leaf behind the VizGraph signals (§ 8). No dependency points back up: every
one of the four is upstream of SubstrateML.

**Consumed by (Swift):** `SubstrateLib`, `LatticeLib`, `LocusKit`,
`SynapseKit`, `CorpusKit`, `CognitionKit`, `NeuronKit`, `GeniusLocusKit`,
`AriaMcpKit`.

**Consumed by (Rust):** `substrate-lib`, `locus-kit`, `synapse-kit`,
`corpus-kit` (both the `rust` and the `rust/providers` crates),
`cognition-kit`, `neuron-kit`, `genius-locus-kit`, `aria-mcp-kit`.
LatticeLib's Rust crate has no SubstrateML dependency; its Swift package
does.

## § 4: Invariants

- **I-30.** The substrate ships as four packages. SubstrateML is
  Layer 3.

ML-specific:

- **ML-1.** Every algorithm here is *pure*: given the same inputs
  it returns the same outputs. Algorithms that need randomness
  take a seeded PRNG (e.g. `SplitMix64`) as an explicit parameter;
  there is no hidden time-of-day or system-entropy source.
- **ML-2.** The audit-log fold is order-stable: folding the same
  set of audit entries in any order, sorted by HLC, produces the
  same `ProjectedRowState`.
- **ML-3.** Matrix decay is multiplicative: a matrix decayed by
  half-life `h` over duration `d` has every cell multiplied by
  `exp(-d / h * ln 2)`. This composes: decay over `d1 + d2` equals
  decay over `d1` then decay over `d2`.
- **ML-4.** Bradley-Terry estimation is monotone: an additional
  observation favoring item `A` over item `B` either increases
  `A`'s estimated strength or leaves it unchanged; never decreases.
- **ML-5.** Federation algorithms (`PairingHandshake`,
  `TierContributionFingerprint`, `TierAscendingQuery`) produce
  outputs that are bit-identical across ports per I-7. Peers
  running different ports must agree on every value exchanged.

## § 5: Behavioral contracts

### § 5.1 AuditLogFold

`projectStateAt(rowId:asOf:log:)` reconstructs the projected state
of `rowId` as of HLC `asOf`. The fold walks the row's audit entries
in HLC order, applying each event's `after` value to the running
state, stopping at the first entry with HLC > `asOf`. The result
includes the projected bitmaps, the lattice anchor at that HLC,
the state enum, and the asOf HLC itself.

If `rowId` has no entries at or before `asOf`, the fold returns
`nil` (row didn't exist yet). If `rowId` has entries but is in a
terminal state, the fold returns the terminal projection.

**As built (both ports).** The entry point is
`projectStateAt(rowId:nounType:events:asOf:)` (Rust
`project_state_at(row_id, noun_type, events, as_of)`), beside
`projectCurrentState(rowId:nounType:events:)` and
`projectAll(events:asOf:nounTypeFor:)`. Events arrive as an unordered
`[AuditEvent]`; the fold keeps the row's events with HLC at or before
`asOf`, sorts them by HLC, and takes each event's after-bitmaps and
after-lattice-anchor. `stateRaw` is the low six bits of the adjective
bitmap, `tombstoned` latches once `stateRaw` reaches 33, and the result
carries `lastEventHLC` (the HLC of the last folded event), not `asOf`.

### § 5.2 MatrixDecay

`DecayingMatrix` wraps a matrix value (MatrixC / MatrixO / MatrixT)
with its last-touched HLC. `decay(by:halfLife:asOf:)` returns a new
`DecayingMatrix` with cells aged according to ML-3.

`DecayHalfLives` is the static table of per-matrix-kind half-lives
per cookbook §6.4 (MatrixC: 30 days, MatrixO: 14 days, MatrixT:
7 days; subject to revision).

**As built (both ports).** `DecayingMatrix` is a dense row-major
`[Double]` grid (`rows`, `cols`, `values`, `halfLifeSeconds`,
`lastDecayTimeSeconds`); it does not wrap MatrixC, MatrixO or MatrixT and
has no HLC. There is no `decay(by:halfLife:asOf:)`. The calls are
`MatrixDecay.apply(to:nowSeconds:)`, which multiplies every cell in place
by `decayFactor(elapsedSeconds:halfLifeSeconds:)` =
`exp(-elapsed × ln 2 / halfLife)` (1.0 when elapsed ≤ 0) and stamps
`lastDecayTimeSeconds`, and `decayAndAdd(to:nowSeconds:row:col:increment:)`,
which decays first and then adds (Rust `decay::apply`,
`decay::decay_factor`, `decay::decay_and_add`). `DecayHalfLives` (Rust
`decay::half_lives`) holds seven constants: field presence 90 days,
correlation 180, co-activation 60, temporal causality 30, action outcomes
365, calibration 730, W-ranking 90.

### § 5.3 BradleyTerryEstimator

Online SGD over `PreferenceObservation`s. Each observation is a
pairwise preference `(winner, loser, weight)`. `update(_:)` advances
the per-item strength estimates; `strength(_:)` reads the current
estimate. The estimator is monotone per ML-4.

**As built (both ports).** A `PreferenceObservation` is one winner over a
list of losers (`winnerID`, `losers`, `weight`, default 1.0). The update
call is `observe(_:)` (Rust `observe`), with `observeBatch(_:)`; there is
no `update(_:)`. `strength(of:)` returns `exp(theta)` (theta defaults to
0, so an unseen row has strength 1.0); `probability(_:beats:)` (Rust
`probability_beats`) is the logistic of the theta difference. The
constructor requires `learningRate > 0` and `l2 ≥ 0` (Swift
`precondition`, Rust `assert!`); the observation weight is not checked.

### § 5.4 NMFAlternatingLeastSquares

Non-negative matrix factorization.
`factorize(V:rank:maxIterations:tolerance:seed:)` returns an
`NMFFactorization` of the input matrix `V` into two non-negative
factors `W` and `H` such that `W × H ≈ V`. The algorithm uses
Lee-Seung multiplicative updates, which preserve non-negativity
without explicit projection.

**Domain preconditions** (enforced at entry; §6): `V` must be
rectangular (every row the same column count), all entries finite,
and all entries `≥ 0`. Negative input violates the Lee-Seung theorem
and produces undefined output; the engine rejects it rather than
trapping incidentally or returning garbage.

### § 5.4b NMFDoubleFrobeniusSquared

**Experimental: not yet validated for production. See
`docs/validation/substrate_math_performance/`.**

Double-precision NMF with Frobenius-squared `||O - WH||_F^2` convergence
criterion and floored SplitMix64 initialization (`max(raw, 1e-3)`).

This is an alternate, double-precision NMF algorithm to
`NMFAlternatingLeastSquares` (the canonical f32 RMS algorithm). The
canonical algorithm is `NMFAlternatingLeastSquares`; this f64/Frobenius²
variant is provided so the two approaches can be benchmarked on equal terms.

Do not wire any production consumer to this variant until it has passed
`docs/validation/substrate_math_performance/` benchmarking:
- Iteration count to convergence vs `NMFAlternatingLeastSquares`
- Wall-time comparison
- Memory footprint
- Recall-quality impact on the estate matrix pipeline

Any SIMD, Metal, BLAS, or NEON acceleration for this f64 variant also
carries FMA-divergence risk and is itself subject to perf-eval-before-
production. The scalar cross-port (Swift ↔ Rust) is the gated floor today.

**Correctness conformance** (the production gate applies to performance,
not correctness): despite the production gate, the Swift and Rust scalar
ports must produce bit-identical output for identical inputs. Cross-port
conformance vector: `nmf_double_frobenius_squared.json`.

`factorize(o:rows:cols:rank:seed:maxIterations:tolerance:)` returns
`NMFDoubleFrobeniusSquaredFactorization` (all `Double` fields).
Default seed: `0xC0FFEE_BABE_BEEF`. Default tolerance: `1e-6` (Frobenius²
delta, distinct from the `1e-4` RMS delta of `NMFAlternatingLeastSquares`).

### § 5.5 FFT

`forward(_ signal:)` and `inverse(_ spectrum:)` over `Complex`
arrays. Power-of-two lengths only. `RhythmResult` is the convenience
shape returned by `detectRhythm(signal:samplingRate:)`.

**As built (both ports).** Neither port has an inverse transform or a
`detectRhythm`. `FFT.forward(real:)` (Rust `fft::forward`) is a radix-2
decimation-in-time forward transform of a real signal whose length must be
a positive power of two; `FFT.magnitudeSpectrum(real:)` (Rust
`fft::magnitude_spectrum`) returns the bin magnitudes. `RhythmResult` comes
from `RhythmAnalysis.analyze(series:bucketDurationSeconds:)` (Rust
`fft::analyze`), which also requires a positive bucket duration, and from
`RhythmAnalysis.analyze(fingerprints:block:bitPosition:bucketDurationSeconds:)`
(Rust `fft::analyze_fingerprints`), which reads one fingerprint bit across
an ordered series (block 0 to 3, bit 0 to 63).

### § 5.5a Sampling

`Sampling` exposes three deterministic continuous-distribution
samplers over a caller-threaded `SplitMix64`: `sampleNormal` (Box-Muller,
fixed two-uniform consumption), `sampleGamma(shape:)` (Marsaglia-Tsang
for shape ≥ 1, Ahrens-Dieter reduction for shape < 1; precondition
`shape > 0`), and `sampleBeta(alpha:beta:)` (the Gamma ratio;
precondition `alpha, beta > 0`). All randomness routes through
`RandomWalks.uniform01`; the samplers do not re-own the PRNG (ML-4-class
determinism, invariant on seeded PRNG-as-parameter).

Cross-port behavior is exact f64 bit-identity given the same seed and
starting RNG state: the same conformance regime as FFT (§5.5):
transcendentals (`ln`, `sqrt`, `cos`, `pow`) resolve to platform libm,
which the substrate gates to bit-equality across the Swift and Rust
scalar ports. Conformance vector `sampling` (CRC `0xfc883023`, cookbook
§8.17). Sampling is scalar-only; there is no SIMD or Metal path.

### § 5.5b ShingleSimilarity

`ShingleSimilarity` exposes the character-shingle Jaccard set similarity
used by recall-ranking diversity (MMR) passes. `shingles(_:)` builds the
set of 3-character lowercase shingles of a string (1–2 chars collapse to
a single whole-string shingle; `""` yields the empty set);
`similarity(_:_:)` returns `|S(a) ∩ S(b)| / |S(a) ∪ S(b)|` as f32, with
both-empty inputs defined as 0.0. The function is a pure function of its
two string arguments: no locale-sensitive transforms, no clock, no
randomness (ML-4-class determinism). A set overload (Swift
`similarity(_:_: Set<String>)`, Rust `similarity_sets`) computes the
identical value over PRE-COMPUTED shingle sets; the string form delegates
to it (one implementation, I-25). It exists for pairwise-corpus callers
(NeuronKit's MMR rerank) that shingle each text once: rebuilding both
sets per pairwise call measured 181 s over a 250-drawer pool.

This is the substrate home for the 3-gram Jaccard. `NeuronKit`'s
`HybridRecallEngine` rerank similarity term and `GeniusLocusKit`'s
`RecallDirector` unionBest dedup term both delegate here, in both ports, so
the math has one owner (I-25); both kits already depend on SubstrateML. Their
live shingle and set-similarity calls reach this module. Not every MMR pair
takes that path: same-container and source-mask shortcuts in the callers
still bypass the similarity term for those pairs. Cross-port behavior is exact f32
bit-identity: the value is a ratio of two integer set cardinalities, so
no transcendental is involved. Conformance vector `shingle_similarity`
(CRC `0x8a5d8888`, cookbook §8.20). Scalar-only; no SIMD or Metal path.

### § 5.5c CohesionRoster

`CohesionRoster` is the integer bookkeeping behind the incremental anomaly
sweep (ADR-026; GeniusLocusKit spec § CHESTS). A roster holds, for every
member of a chest, its `id`, the `digest` of the content it was scored
with, and the SUM of its quantised similarities to every other member.
`quantise(similarity)` maps a Float32 in `[0, 1]` to 24-bit fixed point
(`scale = 1 << 24`, Rust `SCALE`), rounding to nearest; sums are exact
Int64 arithmetic, so `add` then `remove` restores the roster bit for bit,
`replace` equals remove-then-add, and Swift and Rust agree on every sum
whatever order members arrived in. The caller computes the similarities
(in roster order, via `ShingleSimilarity`) and hands them in; the roster
computes nothing and reads no storage. `flags(threshold:minimumSize:)`
returns each member's anomalous flag: cohesion is `sum / ((n − 1) ·
scale)` as Float32, the z-score is `AnomalyDetection.zScore` against the
roster's mean and population standard deviation over identical integers
in the same operation order, and a member is anomalous when its z is at
or below `−threshold`; a roster under `minimumSize` (default 3) flags
nothing. Conformance vectors: the four-member roster in
`CohesionRosterTests` / `cohesion_roster_tests.rs` (the unlike member
flags at 1.5σ and not at 2σ). Scalar-only.

### § 5.5d ContentFingerprint

`ContentFingerprint` is the 256-bit SimHash of a text's character
3-shingles: the chest placement key input (LocusKit § 12, ADR-026 D2).
The drawer fingerprint LocusKit stores is structural (bitmaps, lattice,
lineage and capture week, channel and source) and carries no text; this
value is the content side, computed at capture and at re-bin and never
stored. `fingerprint(of:)` shingles the text with `ShingleSimilarity`
and delegates to `fingerprint(ofShingles:)` (Rust `fingerprint`,
`fingerprint_of_shingles`), which is a classic feature SimHash: every
shingle contributes four FNV-1a 64 feature hashes, one per block, of the
shingle prefixed by the block salt (`blockSalts` = `c0:`, `c1:`, `c2:`,
`c3:`); per bit position a counter takes +1 for a set bit and −1 for a
clear one; the output bit is set when the counter ends above zero. The
counters are exact integer sums, so visiting order cannot change the
result; the empty shingle set yields the zero fingerprint. Shared
shingles push the same bits the same way, so the Hamming distance between
two content fingerprints falls with shingle overlap. It does not use the
hyperplane `SimHash.block` kernel: that hashes a fixed-width bit vector
through a manifest family, a shingle set has no fixed width, and the
value must be a pure function of the text so a chest name derived from it
is the same on every device (ADR-026 D7). Conformance vectors:
`ContentFingerprintTests` / `content_fingerprint_tests.rs` (a pinned
sentence, a two-character text, the empty text, and two Hamming
distances). Scalar-only.

### § 5.6 EigenvalueCentrality

`computeCentrality(graph:iterations:)` returns a vector of per-node
centrality scores. Power-iteration based.

**As built (both ports).** There is no `computeCentrality`. The call is
`EigenvalueCentrality.compute(adjacency:maxIterations:tolerance:estate:ts:)`
(Rust `EigenvalueCentrality::compute`) over a weighted adjacency list,
defaulting to 100 iterations and tolerance 1e-6; `estate` and `ts` are
required in both ports and feed only the VizGraph emit (§ 8).

### § 5.7 LatticeDistance / UDCTreeDistance

`UDCTreeDistance.distance(_ a: String, _ b: String)` returns the
UDC tree distance normalized to [0, 1] (cookbook §8.3).

**Normalization choice:** the divisor is `lenA + lenB`, NOT
`max(lenA, lenB)`. Proof of bound: when `lcp = 0`,
`raw = lenA + lenB = divisor`, so the output is 1.0 at worst.
Using `max(lenA, lenB)` would allow outputs greater than 1 (for
example "004" vs "37": raw=5, max=3, d=5/3 ≈ 1.667).

`WikidataAdjacencyProvider` is the protocol consumers implement to
supply Wikidata-adjacency information; this package does not embed
a Wikidata snapshot.

`LatticeDistance.distance(_:_:provider:alphaUDC:alphaQID:)` combines
the UDC tree distance with Wikidata graph distance into a single
distance score in [0, 1] when `alphaUDC + alphaQID = 1`.

### § 5.8 CompositeDistance

`CompositeDistance.distance(latticeDistance:fingerprintHammingDistance:alphaLattice:alphaFingerprint:compatibleSeedScope:)`
combines lattice and fingerprint distances into a single recall score.

**Precondition:** both component distances must be in [0, 1]. The
Swift implementation traps via `precondition()` on out-of-range
inputs; the Rust implementation uses `debug_assert!`. As built, the
Rust implementation uses `assert!`, so out-of-range inputs panic in release
builds as well, matching the Swift precondition. Callers that
derive `latticeDistance` from `LatticeDistance.distance` and
`fingerprintHammingDistance` from `SimHash.hammingDistance` satisfy
the precondition by construction. The weights are caller-supplied
per cookbook §8.5.

### § 5.9 FeatureExtractors

`extractAmbientSample(source:rawRecord:hlc:)` produces an
`AmbientSampleRow` from a raw ambient-signal record. `source` is
`StreamSourceFlag` (one of `.coreLocation`, `.eventKit`, `.healthKit`,
`.screenTime`, `.systemTelemetry`). The extractor normalizes the
record into the substrate's row shape.

**As built (both ports).** There is no `extractAmbientSample`. Each source
has its own extractor struct (`HealthKitExtractor`, `CoreLocationExtractor`,
`EventKitExtractor`, `ScreenTimeExtractor`, `SystemTelemetryExtractor`),
built over the four per-block hyperplane families, whose `extract` takes the
typed sample, an HLC and a row id and returns an `AmbientSampleRow`. The
Swift `StreamSourceFlag` cases are spelled `.healthkit`, `.corelocation`,
`.eventkit`, `.screentime`, `.systemTelemetry`, plus `.latticeLookup`; the
raw values are single bits.

**Narrowing.** Each extractor scales numeric fields and narrows them into
64-bit subhash words. Both ports follow Rust's `as` cast semantics for
every such field: HealthKit `value` and `endDate`, EventKit `startDate`,
CoreLocation latitude, longitude, altitude and geohash buckets, and
SystemTelemetry `cpuPercent` and `batteryLevel`.
- A finite in-range value truncates toward zero.
- NaN gives 0.
- An out-of-range value, including the infinities, saturates at the
  target's bounds: `Int64.min` / `Int64.max`, or 0 / `UInt64.max`.
- Signed integer fields reinterpret their bits as unsigned. ScreenTime
  counts and the thermal state are sign-extended to 64 bits. The thermal
  state is `Int` in Swift and `i32` in Rust, so the ports agree on every
  value in the `i32` range, the only values Rust can receive.
- Swift implements this in `FeatureNarrowing`, so no input traps.
- Truncation is kept, so stored fingerprints are unchanged
  (SUBSTRATETYPES_SPEC § 5.13).
- The shared table `Tests/SharedVectors/ambient_narrowing.tsv` pins both
  ports.

### § 5.10 FloatSimHash

Variant of SimHash that accepts float-valued embedding vectors from
external providers (e.g. an embedding API). `sign(embedding:family:)`
produces a `Fingerprint256` whose bits are the sign of the dot
product between the embedding and each hyperplane.

**As built (both ports).** There is no `sign(embedding:family:)`. The call
is `FloatSimHash.project(vector:seed:)` (Rust `float_simhash::project`): the
seed, not a hyperplane family, determines a ±1 plane set drawn from
`SplitMix64`, and the result bit is the sign of the signed sum. An empty
vector yields the zero fingerprint. `planes(seed:dim:)` exposes the plane set
the projection applies through the SubstrateKernel dispatch op.

**Batch projection (both ports).** `FloatSimHash.projectBatch(vectors:seed:)`
(Rust `float_simhash::project_batch`) projects a list of vectors under one seed
and returns one `Fingerprint256` per input, in input order. Element i equals
`project(vectors[i], seed)` bit for bit, for any mix of dimensions. An empty
inner vector yields the zero fingerprint, and an empty list yields an empty
result. The batch call adds no precondition and no panic path beyond those of
`project`.

- **Routing.** A batch of 0 or 1 vectors goes through `project`, the
  single-vector scalar op (SUBSTRATEKERNEL_SPEC § 5.4). For two or more
  vectors, the non-empty vectors are grouped by dimension. Each group goes once
  through the platform kernel's batch op (`floatSimHashProjectBatch` in Swift,
  `float_simhash_project_batch` in Rust), using the cached `(seed, dim)` plane
  set.
- **Swift.** On Apple Silicon the platform kernel is `SimdKernel`. Its batch
  override vectorizes across hyperplanes for groups of four or more vectors,
  and it is bit-identical to the scalar path.
- **Rust.** SubstrateML depends on substrate-kernel without the `simd-nightly`
  feature, so on its own the platform kernel is `ScalarKernel`. Its batch op is
  the trait default, which runs the per-vector op for each vector. The output is
  identical; there is no SIMD speedup. Another crate in the same build can
  enable `substrate-kernel/simd-nightly` (the speedtest bench does), because
  Cargo unifies features across one build; on aarch64 the platform kernel is then
  `SimdKernel` for SubstrateML too, with the same bits.
- **Determinism.** The output is bit-identical across ports and backends, as
  it is for `project`.

SubstrateML's `projectBatch` / `project_batch` call the kernel batch op; nothing
above SubstrateML calls those yet. The CorpusKit and SynapseKit providers still
call `project` once per text. Wiring the providers is measured 1.2 work (R-151).

### § 5.11 MomentSummary

`summarize(rows:window:asOf:)` produces a `RowLite` statistical
summary of a windowed slice of recent rows. Used by the maintenance
daemon for session-level roll-ups.

**As built (both ports).** The call is
`summarize(rows:window:activeDuring:)`: it keeps the rows the caller's
`activeDuring` predicate accepts for the window and returns the OR-reduce
of their fingerprints as one `Fingerprint256`. `RowLite` is an input (a
fingerprint and a capture HLC), not the result. `capturedDuring(_:_:)` is
the stock predicate and `orReduce(_:)` the reduction. Swift adds an
overload over full `Row` values.

### § 5.12 PartialStateRecall

`recall(query:mask:candidates:topK:)` is a SimHash recall variant
that ignores bits outside the `mask`. Used when only part of a row's
fingerprint is meaningful (e.g. specific feature axes).

**As built (both ports).** There is no `recall(query:mask:candidates:topK:)`.
The surface is `score(rowFingerprint:anchor:matchBlocks:differBlocks:)`,
`topK(anchor:rows:matchBlocks:differBlocks:k:)` and
`hammingBlocks(_:_:blocks:)`: a row scores high when it matches the anchor
on the `matchBlocks` 64-bit blocks and differs on the `differBlocks`
blocks. Block indices must lie in 0 to 3 (precondition in Swift, `assert!`
in Rust). `k` must be non-negative in Swift (precondition); Rust takes `k` as
`usize`, so a negative value cannot be expressed and no check exists.

### § 5.13 PairingHandshake

`PairingNonce` is the per-peer challenge; `PairingRecord` is the
agreed-pairing record stored after a successful handshake.
`generateNonce(now:)` produces a nonce; `validate(nonce:response:)`
checks a peer's response.

**As built (both ports).** Neither port has `generateNonce` or `validate`.
`PairingNonce` wraps 32 caller-supplied bytes (Swift precondition on the
length; Rust takes `[u8; 32]`) and `seedWith(estateA:estateB:)` derives the
order-independent 64-bit seed of the pair. `PairingHandshake` offers
`generateSharedFamily(nonce:estateA:estateB:density:)` (the shared
hyperplane families), `sharedFamilyKey(case:peerEstate:)`
(`H_shared_<case>_<short form>`, where the short form is lowercase hex of the
peer UUID's first 4 bytes, or the first 8 characters of its lowercase UUID string), and
`buildPairEvent` / `buildUnpairEvent`, which return a
`PairingAuditPayload` carrying a hash of the shared families.
`PairingRecord` also carries `dissolvedAt`, `lastSyncAt` and the computed
`isActive`.

### § 5.14 TierContributionFingerprint, TierAscendingQuery

Federation per-tier shape (cookbook §12.5–12.7).
`TierContribution(tier:fingerprints:)` captures one peer's
contribution to a given tier; `TierContributionFingerprint` is the
namespace for combining contributions. `TierAscendingQuery` is the
query protocol: a peer issues a query for a target tier, peers
respond with their contributions, the issuer aggregates.
`FederationCase` enumerates the federation handling cases per
cookbook §12.2.

**As built (both ports).** `TierContribution` carries `estateUUID`,
`federationCase`, `rowCount`, the OR-reduced `aggregate` fingerprint and an
`hlc`; it has no `tier:fingerprints:` initializer. It is built by
`TierContributionFingerprint.build(estateUUID:case:shareableFingerprints:hlc:)`,
which OR-reduces through the platform kernel, and crosses the wire through
`encode` / `decode` (64 bytes). The federation query is the
`TierAscendingQuery` value plus the `TierAscendingQueryProtocol` steps:
`applyDPToContribution` (Laplace noise of scale 1/ε on each score; a zeroed
`DistanceBreakdown` prevents exact per-component distances crossing the DP boundary) and
`combine` (union by row, scores summed, widest confidence interval kept)
in both ports, and `computeLocal`, which only the Swift port has.
`PrivacyLedger` tracks the per-peer daily ε and δ spend.

### § 5.15 ActionOutcomeMatrix

Cookbook §6.5 causal matrix. Keyed by `(actionKind, outcomeCategory)`:
both 6-bit fields (bitmaps o07/o08). Each `ActionOutcomeCell` accumulates
`successCount` and `totalCount` (plus `lastUpdateHLC`); the empirical
`successRate` and a 95 % `wilsonLowerBound` are derived from those counts.
`observe(action:outcome:success:at:)` records one observation.
`topActions(forOutcome:k:minObservations:)` selects the best actions for an
outcome ranked by the Wilson lower bound (so under-observed cells don't float
to the top) and returns all four signals, `(action, rate, wilsonLowerBound,
count)`, so callers rank and read from the same values rather than re-deriving
a raw rate that would imply a different ordering.

### § 5.16 DPORReduction

Differential-privacy-style temporal OR-reduce. `reduce(window:params:)`
takes a window of events and produces a privacy-budgeted reduction.
`DPParameters` carries the budget.

**As built (both ports).** The call is `reduce(fingerprints:params:rngSeed:)`
over per-estate fingerprints: per bit, Laplace noise is added to the
popcount, and the bit is set when the noisy count reaches the k-anonymity
floor. An empty input yields the zero fingerprint. `DPParameters` defaults
to ε 1.0, δ 1e-9, k 3; the initializer requires ε > 0, δ in [0, 1) and
k ≥ 1.

### § 5.17 LLMCalibrationCurve

`LLMCalibrationCurve(observations:)` builds a recalibration curve
from observed (predicted, actual) pairs. `calibrate(_:)` adjusts a
new prediction using the curve.

**As built (both ports).** There is no `init(observations:)` and no
`calibrate(_:)`. The curve starts empty (`init()`, Rust `new`), holds 20
buckets of width 0.05, and is fed one pair at a time by
`observe(claimedConfidence:actualOutcome:)`. It reads back through
`actualRate(in:)`, `midpoint(of:)`, `expectedCalibrationError()` and
`brierScore()`, and ages through `decay(factor:)` (factor in [0, 1]).

### § 5.18 InformationTheory

`entropy(_:)`, `klDivergence(_:_:)`, `mutualInformation(_:_:)`
operating on `[Double]` probability distributions.

**As built (both ports).** The functions take `Float32` (`f32`)
distributions, not `Double`, and mutual information takes one joint table,
`mutualInformation(joint:)`. The namespace also carries `crossEntropy`,
`jensenShannon` and `normalizedMutualInformation(joint:)`.

### § 5.19 TemporalCompression

`WindowLevel` enumerates the multi-resolution windows (`hour`,
`day`, `week`, `month`, `season`, `year`). `TemporalWindow` is a
single window's `(level, range)` pair. `TemporalCompression.compress
(events:to:)` compresses an event stream into a coarser window
level.

**As built (both ports).** The levels are `hour`, `day`, `week`, `month`,
`quarter`, `year` (no `season`). `TemporalWindow` carries `startHLC`,
`endHLC`, `level`, an OR-reduced `fingerprint` and a `rowCount`.
`compress(rows:startHLC:endHLC:level:)` folds row fingerprints into one
window, `rollup(windows:to:)` merges windows into a coarser level, and
`cascadeRollup(hourWindows:upTo:)` builds every level from hour windows.

### § 5.20 AssociationRuleMining

Pairwise co-occurrence rule mining over `MatrixO` (cookbook §6.3).

`mineAssociationRules(matrix:activeRowCount:thresholds:)` mines all
single-antecedent → single-consequent rules with support and
confidence at or above `MiningThresholds` thresholds. The five
metrics per rule (`support`, `confidence`, `lift`, `leverage`,
`conviction`) are derived from the co-occurrence counts and
`activeRowCount` (injected by the caller; the engine never derives
it from the matrix). When `confidence == 1.0`, `conviction` is
`+infinity`.

Rules are emitted in ascending packed `(antecedent, consequent)`
key order: total, deterministic, and identical across the Swift and
Rust ports. The diagonal (`O[A,A]`) provides single-item support
but is never emitted as a rule (an `A → A` self-rule has
`confidence ≡ 1` and carries no information). Off-diagonal cells
`O[A,B]` without a corresponding diagonal entry on either side
are silently skipped (engine guard; reachable only via
decay/expunge imbalance).

`activeRowCount <= 0` returns an empty rule list immediately.

### § 5.20a RowAttributeView

Row-replay shape extractor for audit-log–based mining. Converts a
`[RowAuditEntry]` (SubstrateML-native, see §5.20b) into a
`[RowAttributeView]`, one view per (tier, rowID) pair, each holding
a sorted `[(field: UInt8, value: UInt8)]` attribute list.

**Input type `RowAuditEntry`** (`tier`, `rowID`, `fieldPath`, `hlc`,
`value: RowAuditValue`) carries one audit event. `RowAuditValue` is the
SubstrateML-native counterpart to `UnifiedAuditValue`; GeniusLocusKit
converts at the kit boundary to preserve layer separation.

**Extraction algorithm** (pure, deterministic):
1. Build a vocabulary: sorted unique fieldPaths across all entries,
   capped at 64. Field index = vocabulary position.
2. Group entries by `(tier, rowID)`.
3. For each group, for each fieldPath in vocabulary order, take the
   entry with the latest HLC (latest-write-wins deduplication).
4. Extract attributes:
   - `.bitmap(v)`: each set bit → `(field: vocabIdx, value: bitPosition)`.
     Zero bitmaps are dropped. Up to 64 items per field.
   - `.integer(n)`: low byte `UInt8(n & 0xFF)` → `(field: vocabIdx, value: lowByte)`.
   - `.null`: dropped (no categorical content).
5. Output: `RowAttributeView` values sorted by `(tier, rowID.uuidString)`
   for deterministic downstream mining.

**Use by Apriori**: `RowAttributeView.from(auditEntries:)` is the
entry point. Each resulting `RowAttributeView.attributes` array becomes
one `[Item]` row for `AprioriMining.mine`.

**Conformance**: deterministic for identical inputs on any platform.
No Rust port (pure Swift, only used via GeniusLocusKit's Apriori path).
As built, a Rust port exists: `row_attribute_view::RowAttributeView::from`
over `RowAuditEntry` values with `u128` row ids, sorting by tier and the UUID
string of the row id exactly as Swift does.

### § 5.20b AprioriMining

Multi-antecedent association-rule mining over row-replay data (Agrawal
& Srikant 1994 Apriori algorithm). Complements `AssociationRuleMining`
(§5.20) with k-item antecedents.

**Input**: `[RowAttributeView]` (from §5.20a) and `AprioriThresholds`
(`minSupport`, `minConfidence`, `minLift`, `maxK`). `maxK` is the
maximum total itemset size (antecedent count + 1); minimum effective
value is 2 (promoted from lower values).

**Output type `AprioriRule`**: `antecedent: [Item]`, `consequent: Item`,
plus `support`, `confidence`, `lift`, `conviction`, `leverage`,
`evidenceCount: Int`. `conviction` is `+infinity` when `confidence ==
1.0`. Antecedent items are sorted ascending on packed key.

**At `maxK = 2`** (one antecedent item) the output is equivalent to
`mineAssociationRules` on the same row data.

**Algorithm outline**:
1. Convert each row to a `Set<Item>` for O(1) subset testing.
2. Level 1: count frequent 1-itemsets (support ≥ minSupport).
3. Join: generate size-k candidates from frequent (k-1)-itemsets that
   share a lexicographic prefix of length k-2 (Apriori join step).
4. Count candidate support via subset tests.
5. Prune below minSupport. Repeat 3-5 until k > maxK or no candidates.
6. Extract rules from all frequent itemsets of size ≥ 2 (iterated in
   canonical sorted order, not dictionary hash order): each item can
   be the consequent.
7. Filter by minSupport, minConfidence, minLift.
8. Sort: lift DESC, confidence DESC, evidenceCount DESC, then
   lexicographic (antecedent packed keys ASC, consequent packed key
   ASC).

**Total-order determinism**: the four-key sort plus canonical-order
itemset iteration make the output a total order. Equal-metric ties
resolve lexicographically rather than by dictionary hash order, so
Swift and Rust produce bit-identical output regardless of their
differing dictionary implementations.

**Free function**: `mineAprioriRules(rows:thresholds:)` is a thin
wrapper around `AprioriMining.mine(rows:thresholds:)` for call-site
convenience.

**Conformance vectors**: `docs/engineering/substrate_reference/
test-harness/vectors/apriori_mining.json`. Both Swift and Rust ports
must produce identical rules for each case.

**Rust port**: `substrate-ml/src/apriori_mining.rs` re-uses
`crate::association_rule_mining::Item`.

### § 5.21 FormalConceptAnalysis

Bounded formal concept analysis over a materialized `FormalContext`
(this is a pure engine: it reads no estate, no `MatrixO`, no clocks,
no randomness).

**Bounding contract** (the reason this is "bounded" FCA):
- Seeds are frequent single attributes only (support ≥ `minSupport`)
  in `.single` mode (the default, v1 behaviour).
- Optional multi-seed pass (`seedMode: .multi`): additionally seeds
  from frequent 2-attribute pairs, each pair tried up to `maxSeeds`
  times. Discovers concepts whose minimal generator is a pair rather
  than a singleton. Still bounded: O(|frequent|²) additional closures,
  capped by `maxSeeds`.
- ONE closure per seed (not full lattice enumeration, in either mode).
- Deduplicated by intent (two seeds whose closure is the same set of
  attributes produce one concept, not two).
- Truncated to `maxConcepts` after sorting.
- `FormalConcept.stability` is `nil` by default (when
  `stabilityBudget == 0`). Set `stabilityBudget > 0` on the miner to
  populate it via `StabilityEstimator`. The exact Kuznetsov stability
  is exponential and is never computed: only the sampled estimate is
  available.

**Sampled Kuznetsov stability** (`StabilityEstimator`):

`StabilityEstimator.estimate(concept:context:budget:seed:)` approximates
Kuznetsov stability by Bernoulli(p=0.5) sampling over the concept's
extent. For each of `budget` independent draws, a random subset of the
extent rows is selected (each row independently included with probability
0.5), the FCA `intent` operator is applied to the subset, and a "hit"
is counted when the resulting intent equals the concept's full intent.
The stability estimate is `hits / budget`.

**Empty-subset semantics**: the empty subset's intent is the full
attribute universe (standard FCA convention). For a concept whose
intent equals the full universe, all draws (including the empty subset
draw) count as hits.

**Per-concept RNG isolation**: the per-concept seed is
`globalSeed XOR fnv64(canonicalKey(concept))`. The canonical key is
`"rowID0,rowID1,...|ns:key:val|ns:key:val|..."` (extent indices
comma-joined; intent attributes, already sorted ascending, pipe-joined
as `namespace:key:value`). This gives each concept an independent PRNG
stream regardless of miner call order.

**Canonical conformance seed**: `0xCAFEBABEDEADBEEF`. Conformance
vectors are at
`docs/engineering/substrate_reference/test-harness/vectors/fca_stability.json`.
Both Swift and Rust ports must produce bit-identical output on these
vectors. The Swift implementation uses `SplitMix64` (from `RandomWalks`)
and `FNV.hash64` (from `SubstrateTypes`); the Rust implementation uses
`crate::random_walks::SplitMix64` and `substrate_types::fnv::hash64`.

`FormalContext(rows:)` materializes a context from per-row attribute
sets. Row `i` of `rows` becomes `RowID(i)`. The attribute universe is
the sorted union across all rows; duplicate attributes within a row are
collapsed. `extent(of:)` and `intent(of:)` are the standard FCA
derivation operators; `closure(of:)` is idempotent.

`FormalContext.from(rowAttributeViews:)` builds a context from
`[RowAttributeView]`: the canonical row-replay input shape shared
with `AprioriMining`. Each `(field, value)` pair becomes
`FormalAttribute(namespace:"row", key:String(field), value:String(value))`.

`BoundedConceptMiner.mine(context:)` returns concepts sorted by support
descending, then intent size ascending, then lexicographic intent (the
stable key), truncated to `maxConcepts`. Cost is O(|attributes| ×
closure): polynomial, no exponential path.

Output is deterministic and identical across the Swift and Rust ports.

**Cover deltas (structural lens):**

`ConceptCoverDeltas.covering(concepts:)` derives the cover-delta set
over the emitted concept set: a structural lens over the concept order.
For each pair of concepts `(A, B)` where `A.intent ⊂ B.intent` and no
intermediate concept `C` in the input has `A.intent ⊂ C.intent ⊂
B.intent`, the function emits a `CoverDelta`:

    lowerIntent = A.intent
    addedAttributes = B.intent − A.intent

**This is NOT the Duquenne–Guigues canonical basis.** It is the
cover-relation structural lens over the emitted concept set:

- **Structural**: every delta holds within the emitted concept set
  (`lowerIntent` and `lowerIntent ∪ addedAttributes` both correspond
  to emitted concepts).
- **Not universally sound**: a cover delta does NOT assert that every
  row carrying `lowerIntent` also carries `addedAttributes`. Rows not
  in the more-specific concept's extent may carry `lowerIntent` without
  `addedAttributes`.
- **Incomplete**: some implications in the full D-G canonical basis
  may be omitted (those not captured by a direct cover relation in the
  emitted set).

Callers treat cover deltas as structural lattice summaries, not
universally valid rules. For sound logical implications (the full
Duquenne–Guigues canonical basis), see `ConceptImplications`.

The cover-delta set is sorted: `lowerIntent` size ascending, then
lexicographic on `lowerIntent`, then lexicographic on `addedAttributes`.
Output is deterministic and identical across Swift and Rust.

### § 5.22 TemporalCausalityFold

Pure fold engine for the T (temporal causality) matrix population pass
(cookbook §6.4). Invoked by `MatrixTier.rebuildTemporal(from:)` in
GeniusLocusKit on each hourly TemporalCausalitySignal fire per
the temporal-matrix cadence.

**Input types** (local to SubstrateML: GeniusLocusKit maps at the kit
boundary to avoid a circular import):
- `TemporalAuditEntry`: `hlc: HLC`, `fieldCoords: [TemporalFieldCoord]`
- `TemporalFieldCoord`: `fieldPath: String`, `valueRepr: String`
- Entries must be pre-sorted ascending by HLC (caller responsibility).

**Output**: `(deltas: [(TemporalCausalityKey, Int64)], newWatermark: HLC)`
- `TemporalCausalityKey`: `(source: TemporalFieldCoord, target: TemporalFieldCoord, lagBucket: Int)`
- Deltas in stable insertion order (source HLC ascending).

**Algorithm** (cookbook §6.4 update rule):
```
for each new entry E (HLC > startWatermark):
    evict from buffer entries where minuteDiff(E, older) > windowMinutes
    for each older entry O in buffer:
        deltaMinutes = max(1, (E.hlc.physicalTime - O.hlc.physicalTime) / 60_000)
        bucket = lagBucket(deltaMinutes)
        for each srcCoord in O.fieldCoords:
            for each tgtCoord in E.fieldCoords:
                emit delta[(srcCoord, tgtCoord, bucket)] += 1
    add E to buffer
    advance newWatermark to E.hlc
```

**Lag bucket function** (canonical): smallest boundary ≥ deltaMinutes from
{1, 2, 4, 8, 16, 32, 64, 128}; clamped to 128 above. This is the canonical
implementation; GeniusLocusKit's `MatrixTier.lagBucket(forMinutes:)` delegates
to it.

**Window cap**: 256 minutes (defaultWindowMinutes). Entries farther apart
than windowMinutes are excluded by buffer eviction before pairing.

**Determinism**: same sorted input, same startWatermark, same windowMinutes →
identical deltas in identical order. No clocks or randomness.

**Conformance vectors**: `docs/engineering/substrate_reference/
test-harness/vectors/temporal_causality_fold.json`. Swift and Rust ports must
produce identical deltas on canonical test cases.

### § 5.23 JacobiSVD

Deterministic one-sided cyclic Jacobi SVD for real matrices (m × n, m ≥ n).
`decompose(A:rank:sweeps:)` returns the top-k singular triplets.

**Algorithm:** fixed `sweeps` rounds of the round-robin tournament column-pair
schedule. Each round contains column-disjoint (p, q) pairs, enabling
column-disjoint parallel sweeps. Default sweep count: 30, pinned in both Swift
and Rust.

**Bit-identity contract** (cross-port):
1. Fixed sweep count (no float-comparison convergence criterion).
2. Fixed tournament column-pair order (`tournamentRounds(_:)` is a pure integer
   function of n; both ports implement the identical algorithm).
3. Identical scalar Float32 arithmetic: no SIMD, no Accelerate, no LAPACK on
   either port.
4. Identical `jacobiCS` expression tree (α, β, γ → c, s).
5. Canonical sign convention: for each left singular vector U[:,j], find the
   component with the largest absolute value (ties broken by lowest index) and
   force it positive; apply the same sign flip to V[:,j].

**Preconditions** (precondition-terminated in Swift, panic in Rust): A
non-empty, rectangular, m ≥ n, rank ≥ 1, sweeps ≥ 0.

**Truncation:** `rank` is clamped to `min(m, n)`.

**Consumers:** CorpusKit's `LsaProvider` (LSA term-document matrix
factorization). SubstrateML owns the SVD math primitive; CorpusKit holds no
SVD arithmetic.

**Conformance vectors:** `JacobiSVDTests.swift` pins a 4×3 canonical input
with expected singular values and vectors; both ports assert bit-for-bit
agreement.

### § 5.24 Distillation Pipeline

The distillation subsystem occupies four files and covers six algorithm stages.
All components are pure: no I/O, no state, no randomness except where an
explicit seed is threaded.

**§ 5.24.1 TypedDecayWeighting**

Type-specific exponential temporal decay. The formula and the per-type λ values
are stated in this section: four feature types with associated λ: ENT=0.1,
REL=0.2, TMP=0.5, NUM=0.8.

`weight(featureType:ageInUnits:)` = `exp(-λ × max(0, ageInUnits))`. Returns
1.0 at age 0; negative ages are clamped to 0 (future timestamps treated as
present).

`weightedDocFrequency` computes `df_w(f) = Σ_{present} weight(i) /
Σ_{all} weight(i)`. Returns 0 when the all-memory timestamp list is empty.
Returns uniform (unweighted) doc frequency when no timestamps are supplied.

**§ 5.24.2 DeltaFeatureExtractor (Stage 2.5)**

Trajectory analysis over an ordered (value, timestamp) sequence for a single
feature. Detection order (early-exit) for categorical sequences:
1. M ≤ 1 → STATIC. The empty sequence gives `terminalValue` `""`.
2. All values identical → STATIC.
3. Period-2 pattern (A→B→A→B) on last 4 observations → OSCILLATING.
4. Trailing-match score C = k/M ≥ `decayLambda` (default 0.5) → CONVERGENT.
5. Otherwise → DIVERGENT.

Detection order for numerical sequences:
1. M ≤ 1 → STATIC. The empty sequence gives `terminalValue` `"0.0"`.
2. All consecutive differences zero → STATIC.
3. All differences positive or all negative → MONOTONE.
4. Signs strictly alternate across all steps → OSCILLATING. This applies
   for any M ≥ 3; `[1, 3, 1]` is OSCILLATING. A zero difference breaks the
   alternation: `[1, 3, 3, 1]` is DIVERGENT.
5. Otherwise → DIVERGENT.

`slope` (non-nil for MONOTONE only) is the average per-step difference.

`convergenceScore`:
- categorical CONVERGENT and DIVERGENT: k/M. For DIVERGENT this is the score
  that fell below the threshold.
- MONOTONE and STATIC: 1.0.
- OSCILLATING (both paths) and numerical DIVERGENT: 0.0.

`confidence`:
- categorical CONVERGENT: C, the same value as `convergenceScore`.
- MONOTONE: `decayLambda` (default 0.8 for numerical).
- STATIC (both paths): 1.0. Numerical STATIC never uses `decayLambda`.
- OSCILLATING and DIVERGENT (both paths): 0.0, including categorical DIVERGENT.

A numerical `terminalValue` is Swift's `Double.description` of the terminal
value: shortest round-trip digits, in decimal form with `.0` added to integral
values for 1e-4 ≤ |x| ≤ 2^53 (2^53 itself is decimal), and for `0.0` and
`-0.0`. Outside that range it is exponent form, `e+NN` or `e-NN` with at least
two exponent digits (`1e+16`, `1e-05`). `nan`, `inf` and `-inf` are spelled
out.

Tie rule. When the value lies exactly midway between two shortest candidates of
the same length, the candidate with an even last digit is used, in both forms.
`1000000000000000.25` gives `1000000000000000.2`, and `0.000061511993408203125`
gives `6.151199340820312e-05`. Rust's shortest form keeps the upper candidate on
such a tie, so the Rust port resolves it explicitly. The Rust port otherwise
formats to match, and the `term` rows of the shared table in § 5.24.5 check it.

**§ 5.24.3 DistillationScorer**

Structural scoring and PMI coherence graph over extracted features.

`structuralThreshold(M:)` = 2 / M. A feature is structural iff it recurs in at
least 2 of M units: the minimal meaningful-repetition bar for intra-item
distillation.

`computeSNR(features:M:)` computes `snr = structuralSignal /
max(episodicNoise, 1e-6)`. `readyToDistill` is true when snr ≥ 2.0. The 1e-6
floor prevents division by zero when all features are structural.

`computeStructuralScores` sets `σ(f) = df × (1 − H(df))` (binary entropy; `H`
is 0 at p=0 and p=1). Rewards features appearing often and consistently.

`buildPMIGraph` constructs the symmetric PMI matrix over threshold-passing
features. `PMI(f_j, f_k) = log₂(p(j∧k) / (p(j)×p(k)))`; set to −∞ when the
joint probability is zero. Connected components are sorted by total weighted
doc frequency descending, so `components[0]`, when present, is the dominant semantic
cluster. An incidence matrix with fewer than M rows or any row shorter than n
(the number of threshold-passing features) returns a graph retaining the nodes
but with an empty PMI matrix and components, without a trap or panic.

`computeConfidence(selected:allThreshold:)` = `mean_df(F*) ×
(|F*| / |V_thresh|)`. The coherence ratio penalizes fragmented V_thresh.

**§ 5.24.4 DistillationPipeline**

Five-stage pure pipeline: Stage 1 (feature extraction and incidence matrix),
Stage 2 (typed decay weighting, SNR gate, structural recurrence threshold),
Stage 2.5 (DeltaFeatureExtractor rescue pass), Stage 3 (PMI coherence graph,
dominant component), Stage 4 (structural scores), Stage 5 (confidence,
content, fingerprint).

`featureSimHashSeed` is `0x44495354494C4C41` ("DISTILLA" as ASCII big-endian
UInt64). Changing it invalidates all stored distillation fingerprints and
requires a full re-distillation sweep.

`featureHash(_:)` mixes each UTF-8 byte into the seed via SplitMix64 avalanche
steps, then expands the 64-bit state to four blocks via SplitMix64. Identical
in the Rust port.

`queryFingerprint(query:extractFeatures:)` = OR-reduce of `featureHash` over
all extracted feature values. Pure Hamming arithmetic: no embedding model
inference.

`run(input:extractFeatures:intraItem:)`: when `intraItem = true`, the SNR
hold and PMI dominant-component pruning are bypassed: a single document is one
coherent thing, so every recurring feature is its content. As built, the
Swift entry point is `run(input:extractFeatures:intraItem:renderLimits:)`
(`renderLimits` is a `ReferenceExpansionLimits?` with no default); Rust splits it
into `run(input, extract_features, intra_item, render_limits)` and
`run_with_rendering(input, extract_features, intra_item, Option<render_limits>)`.
The limits are the caller's: the pipeline holds no settings and passes them to
`CompleteContentReducer.distill`. `renderLimits = nil` (`None`) skips the text
rendering and leaves every structural result and the fingerprint unchanged.

`DistilledHeader.parse(_:)` is co-located with the pipeline because the code
that writes the DIST format owns the parser. Returns nil if the content does
not start with `"[DIST|"`.

Output `drawerContent` format: `"[DIST|conf=X.XX|src=N|snr=Y.YY|delta=Z]
prose text"`, with `|uncertain` appended when `conf ∈ [0.4, 0.7)`.

**As built (both ports).** Neither port defines `DistilledHeader` or a
`parse` for it, and neither writes a `[DIST|` header: `DistillationOutput`
has no `drawerContent` field. Its text field is `distilledText` (Rust
`distilled_text`), the complete content rendered in source order by
ContextDistillLib, empty when rendering is disabled. Confidence, SNR, delta
type and the uncertain flag travel as separate `DistillationOutput` fields.
The Rust pipeline tests assert that `distilled_text` does not start with
`[DIST|`.

**§ 5.24.5 Conformance**

Bit-identical Swift ↔ Rust output is required for `featureHash`, `queryFingerprint`,
and `run` (given the same inputs and a stateless `FeatureExtractor`). The Rust
port uses `fn` pointers rather than `@Sendable` closures; only stateless
extractors are conformance-testable cross-port. Parity is asserted by
`DistillationConformanceTests.swift` against `rust/tests/distillation_conformance.rs`
and `rust:distillation_pipeline::tests`.

`DeltaFeatureExtractor` parity is asserted by one shared table,
`Tests/SharedVectors/delta_feature_shared_vectors.tsv` (kit-relative). Both
`DeltaFeatureSharedVectorTests.swift` and `rust/tests/delta_feature_shared_vectors.rs`
read every row and run it through the public entry points; both ports must agree
exactly. The table has the numerical and categorical classification rows (the
§ 5.24.2 rules, including `[1, 3, 1]` OSCILLATING and categorical DIVERGENT
`convergenceScore` = k/M) and the `term` rows for numerical `terminalValue`
formatting. Its inputs and expected values are fixed: a failing row means the
algorithm is wrong, not the row.

### § 5.25 ConflictCue

Deterministic pairwise text-conflict screen. Pure function of two input
strings: no locale-sensitive transforms beyond ASCII-safe lowercasing, no
stemming, no randomness, no clock. Results are bit-identical across ports.

**Tokenizer contract** (mirrored exactly in both ports): lowercase the input,
then a token is a maximal run of `[a-z0-9.]`; leading/trailing `.` are trimmed;
empty tokens after trimming are dropped. Operates at Unicode scalar level (not
grapheme cluster) for locale independence.

**Three cues, checked strongest-first:**

1. **valueDivergence**: both streams are the same length (≥ 4 tokens), every
   differing position carries a digit in both tokens. Score: fraction of shared
   template. Highest-precision signal.

2. **negationAsymmetry**: exactly one side carries a negation cue (standalone
   tokens or bigrams: `not`, `never`, `without`, `stopped`, `cannot`, `isn't`,
   `no longer`, etc.) AND stripped-claim shingle similarity ≥ `borderlineThreshold`.
   Score: the shingle similarity after stripping negation cues.

3. **markerRevision**: exactly one side carries a revision/supersession marker
   (`deprecated`, `superseded`, `replaced`, `instead of`, `moved to`, etc.)
   AND shingle similarity ≥ `borderlineThreshold`.
   Score: the shingle similarity.

**As built, a fourth cue follows the three (both ports):**

4. **wordExclusion**: reached only when cues 1 to 3 all decline. Both sides
   carry the same negation standing and the same marker standing, they share
   a leading token run of at least 2 tokens covering at least half of the
   longer stream, both tails are non-empty, and the two tails do not both
   carry a digit. Score: `borderlineThreshold + 0.24 × anchorFraction`,
   clamped to 0.69, so this cue can never reach `strongThreshold` and only
   ever surfaces a candidate for adjudication. Raw value `word_exclusion`.

`ConflictCueKind.contradictionTier` (Rust `contradiction_tier`) maps
`valueDivergence` to tier 3 and `negationAsymmetry`, `markerRevision` and
`wordExclusion` to tier 2; `none` has no tier, and no kind maps to tier 1
(the typed lane of § 5.27). Swift returns `Int?`, Rust `Option<u8>`.

**Thresholds:**
- `strongThreshold` = 0.70: auto-propose a `contradicts` tunnel (lifecycle
  `.proposed`, still user-reviewable).
- `borderlineThreshold` = 0.45: surface for BYOAI client adjudication; never
  auto-proposed.

**`kind == .none`** is always returned with score 0. Identical inputs (same
token stream) return `.none`: agreement is not conflict.

**Consumers:** GeniusLocusKit `ContradictionScoutSignal` (dreaming's
content-driven phase); AriaMcpKit `moot_hunt_contradictions` (on-demand sweep).

**Conformance:** `ShingleSimilarity` (already conformance-gated to f32
bit-identity, CRC `0x8a5d8888`) provides the similarity scores, so ConflictCue
scores are deterministic and cross-port identical by composition.

### § 5.26 AnomalyDetection

Statistical anomaly scoring for ambient streams and matrix-tier cells
(cookbook § 8.13). The namespace exposes five pure functions; all are
stateless and free of clocks and randomness.

**`zScore(value:mean:stddev:)`**: classic z-score: `(value − mean) / stddev`.
Returns 0 when `stddev` is zero (no statistical structure to score against).

**`rollingZScore(window:current:estate:ts:)`**: computes mean and stddev
from the supplied window in one pass, then delegates to `zScore`. Empty
window returns 0 (no baseline). When monitoring is enabled, emits one
`VizGraphSignals.anomalyFlag` sample with `value = abs(z)`, tagged
`method: "z_score"` and the window size; off-path cost is a single
atomic-bool load.

**`modifiedZScore(value:median:mad:)`**: 0.6745 × (value − median) / MAD.
Returns 0 when MAD is zero. The 0.6745 scaling constant makes the score
consistent with the classical z-score on normally distributed data, so the
same threshold applies to both methods.

**`rollingModifiedZScore(window:current:estate:ts:)`**: computes the median
and MAD from the window. It makes one sorted copy of the window for the median
and a separate buffer of absolute deviations from that median for the MAD; the
deviations buffer is also sorted. The caller's window is not modified. For an
even-length window, the median and the MAD each take the upper middle element
of their sorted buffer (index n/2, zero-based), not the average of the two
middle elements. Worked example: window `[4, 1, 3, 2]`, current 5. The sorted
window is `[1, 2, 3, 4]`, so the median is index 2 = 3. The deviations are
`[1, 2, 0, 1]`, sorted `[0, 1, 1, 2]`, so the MAD is index 2 = 1. The score is
0.6745 × (5 − 3) / 1 = 1.349. Empty window returns 0. When monitoring is enabled,
emits one `VizGraphSignals.anomalyFlag` sample with `value = abs(z_mod)`, tagged
`method: "modified_z_score"` and the window size; off-path cost is a single
atomic-bool load.

**`isAnomalous(zScore:threshold:)`**: returns `true` when `|zScore| >= threshold`.
Default threshold 3.0 yields approximately 0.27% false positive rate under a
normal distribution. The same threshold applies to both classical and modified
z-scores because of the 0.6745 normalization above.

**Invariants:**

- All five functions are pure: same inputs → same output; no mutation of
  caller state; no clock reads.
- Zero-guard behaviour is identical across ports: Swift returns `0` via
  `guard` on `stddev <= 0` and `mad <= 0`; Rust returns `0.0` via the
  same condition.
- The `isAnomalous` threshold parameter has a Swift default of 3.0; the
  Rust function requires the caller to supply the threshold explicitly
  (no default argument in Rust's type system).
- The rolling functions emit at most one VizGraph signal per call regardless
  of window size. The emit is a pure side-effect and does not alter outputs
  (monitored and unmonitored calls produce bit-identical return values).

**Conformance:** the four rolling/scalar functions are regression-tested in
`AnomalyDetectionTests.swift` and `rust:anomaly::tests`. The emit
path is non-conformance-critical (side-effect only); monitoring on/off
conformance is verified by `VizGraphSignalsTests.swift` / `viz_graph_signals_tests.rs`.

### § 5.27 ConflictProjection

Deterministic Contradiction Projection (DCP) v0.1: the typed lane that proves
contradiction between two recorded claims, as distinct from `ConflictCue`
(§ 5.25), which only *screens* text and never proves. Pure value types and pure
functions: no database, clock, network, locale, or randomness.

The mathematical contract: a set of claims C is contradictory under rule set R
exactly when R ∪ C is unsatisfiable. v0.1 proves the pairwise
functional-dependency subset (same canonical key, same dimension, overlapping
scope and time, mutually exclusive normalized values) and reports everything
weaker as candidate evidence, never as proof.

**Registered dimensions (v0.1 registry).** All rules share: scope policy =
exact-equal canonical scoped key; minimum proof trust = both facts active and
not below the default trust floor; supersession converts overlap to
`HistoricalSuccession` only via an ACCEPTED supersedes tunnel or disjoint
validity.

| ruleID | canonical dimension | type | cardinality | comparator |
|---|---|---|---|---|
| `dim.person.employer v1` | `employer` | enum token (closed set, case-insensitive exact) | single | non-equivalent ⇒ exclusive |
| `dim.person.city v1` | `city` | enum token | single | non-equivalent ⇒ exclusive |
| `dim.person.role v1` | `role` | enum token | single | non-equivalent ⇒ exclusive |
| `dim.person.primary_language v1` | `primary language` | enum token | single | non-equivalent ⇒ exclusive |
| `dim.decision.launch_date v1` | `decision:launch_date` | date (ISO `YYYY-MM-DD` only) | single | date inequality ⇒ exclusive |
| `dim.decision.budget_ceiling v1` | `decision:budget_ceiling` | decimal + unit (`USD`; `k`/`m` ×1000/×1e6, exact) | single | numeric inequality after exact unit normalization ⇒ exclusive |

Every other dimension resolves to `UnknownRule`: the lookup is total and never
proves.

**Canonical serialization (identity bytes).** UTF-8, lowercase type tag, `:`
separator, no whitespace, NFC-normalized text, no locale involvement anywhere:

- boolean → `b:true` | `b:false`
- integer → `i:<base-10, no leading zeros, "-" for negatives, "0">`
- decimal → `d:<sign><integer part, no leading zeros>.<fraction, no trailing
  zeros>`; integral values carry NO fraction and NO dot (`d:1500000`); scale is
  exact (integer mantissa + exponent, never floating point)
- duration → `dur:<seconds as integer>` (exact conversion only: h×3600, min×60)
- date → `dt:<YYYY-MM-DD>` (explicit-format parse only)
- instant → `ts:<epoch seconds as integer>`
- version → `v:<numeric dot components, no leading zeros per component>`
  (compared componentwise numeric)
- enum token → `e:<ruleID>#<canonical token>` (canonical token = NFC,
  lowercased, internal whitespace collapsed to one space, trimmed; membership in
  the rule's closed set is required: a non-member is INVALID for that rule, not
  a free string)
- entity id → `id:<canonical scoped id>` (as-is after NFC + trim)
- string → `s:<NFC, trimmed, whitespace-collapsed; case preserved>` (equality
  only; never proves contradiction on similarity)

`ConflictSignature.stableID` digests the `|`-joined UTF-8 concatenation
`dcp1|<ruleID>@<ruleVersion>|<canonical key>|<canonical dimension>|<value
bytes>|<sourceDrawerID>|<temporal basis bytes>` with SHA-256 (domain-separated
by the `dcp1|` prefix), rendered lowercase hex. Temporal basis bytes are
`t:pt:<epoch-secs>`, `t:iv:<from>:<to>`, or `t:unknown`. A RESULT's identity
sorts the two stableIDs lexicographically and joins them with `+` before
digesting, so pair order can never change contradiction identity. As
built, the digested string is `dcp1|pair|<lower>+<higher>`; each value digest
is the SHA-256 of `dcp1|value|<canonical bytes>`, and the coordinate digest
used for redacted rendering is the SHA-256 of `dcp1|coord|<key>|<dimension>`.

**Reason codes (stable API spellings).** `same_coordinate`,
`value_equivalent`, `values_exclusive`, `cardinality_multi`, `scope_mismatch`,
`scope_unknown`, `validity_overlap`, `validity_disjoint`, `validity_unknown`,
`accepted_supersession`, `source_below_threshold`, `parse_ambiguous`,
`rule_unknown`, `bucket_truncated`. No additions in v0.1.

**Time semantics.** `point(t)` is a closed instant: it overlaps `point(u)` iff
`t == u`, and overlaps `interval[a,b]` iff `a ≤ t ≤ b`. `interval[a,b]` is
closed and overlaps by standard closed-interval intersection; malformed (`a > b`)
is `InvalidInput`. `unknown` is distinct from all-time; every v0.1 rule uses
`unknown-pair-concurrent`, so two unknowns at the same coordinate are treated as
concurrent (both filed as currently valid) with `validity_unknown` recorded, while
unknown versus known is `CandidateReview`: never proof.

**Outcome precedence (first match wins).** `InvalidInput`, `Irrelevant`,
`Agreement`, `CompatiblePlurality`, `HistoricalSuccession`,
`ProvenContradiction`, `CandidateReview`. Exactly one primary outcome per
evaluated pair.

**Consumers:** GeniusLocusKit `ConflictProjectionPass` (the projection step and
its in-memory coordinate index); AriaMcpKit's contradiction report sections.

**Conformance:** cross-port byte equality on canonical values, outcome classes,
reason codes, and stable identities, via the golden corpus in
`ConflictProjectionGoldenTests.swift` / `conflict_projection_golden.rs`.

### § 5.28 MeetingDecisionExtractor

DCP's controlled-decision grammar. Line-anchored, one decision per line; the
entity and dimension must both resolve, and everything else yields `Unknown`.
Accepted forms:

- `Decision: <entity>.<dimension> = <value>`
- `Approved <dimension> for <entity>: <value>`
- `Replaces decision <result-or-fact id>: <entity>.<dimension> = <value>`

Rejected to `Unknown`: a pronoun as entity, an unregistered dimension, an
ambiguous date form, a quoted span, a line containing `if`, `would`, `might`,
`reportedly`, or `according to` (hypothetical and reported speech), and multiple
`=` on one line. Extractor id `dcp-meeting-v1`; output is PROPOSED KGFacts
through the existing capture API: the extractor never asserts.

### § 5.29 DCP fixture ledger

The normative case list. Each case is cited by ID from the test that owns it, so
a reader can move between a test and the behavior it pins.

| # | Case | Test home |
|---|---|---|
| F01 | identical decision, different wording (same normalized value) → Agreement | golden corpus |
| F02 | same number, equivalent units (1h vs 60min) → Agreement | golden corpus |
| F03 | genuinely different numeric values → ProvenContradiction | golden corpus |
| F04 | true vs false, same proposition → ProvenContradiction | golden corpus |
| F05 | same dimension, different scopes → Irrelevant (`scope_mismatch`) | golden corpus |
| F06 | explicit accepted supersession → HistoricalSuccession | GLK evaluator tests |
| F07 | overlapping validity, still contradictory → ProvenContradiction | golden corpus + GLK |
| F08 | multi-valued compatible facts → CompatiblePlurality | golden corpus |
| F09 | unknown predicate cardinality → CandidateReview (`rule_unknown`) | golden corpus |
| F10 | ambiguous date (`03/04/26`) → InvalidInput/Unknown (`parse_ambiguous`) | golden corpus |
| F11 | pronoun entity → Unknown (extractor reject) | extractor tests |
| F12 | quoted/hypothetical decision text → Unknown | extractor tests |
| F13 | restricted+normal pair redaction | AriaMcpKit report tests |
| F14 | rejected tunnel; exact repeat suppressed | tunnel lifecycle tests |
| F15 | rejected tunnel; rule-version change → new instance | tunnel lifecycle tests |
| F16 | oversized bucket → `bucket_truncated` diagnostics | GLK index tests |
| F17 | malformed typed values → InvalidInput | golden corpus |
| F18 | 10/10 planted recovery (four enum dimensions) | benchmarker structured tier |
| F19 | zero false positives across F01/F02/F05/F06/F08/F12 shapes at benchmark scale | benchmarker adversarial tier |
| F20 | pair-order invariance of result identity | golden corpus + GLK |
| F21 | two conflicting controlled transcripts → one proposed contradicts tunnel end to end | GLK integration test |
| F22 | later explicit replacement → HistoricalSuccession end to end | GLK integration test |

### § 5.30 TokenCompaction

One pure text transform, `compact`, and one advisory estimator,
`estimateTokenCount`. The transform's production use is GeniusLocusKit
hydration: it computes the tokenized-on-read variants of a drawer's content
and of its distilled rendering at retrieval time
(`HydrationRepresentation.resolve` in Swift, `resolve_hydration_representation`
in Rust), and those variants are never stored. Swift exposes both as statics on the
caseless `TokenCompaction` enum; Rust exposes the free functions
`token_compaction::compact` and `token_compaction::estimate_token_count`.

**Determinism.** Given the same input string the output is byte-identical
across runs and between the ports. Every step is a fixed table, integer
arithmetic, or ASCII case arithmetic: no locale, no ICU, no
platform-dependent string API.

**Format rules, in priority order.**

1. *Propositional fidelity.* Negations and quantifiers are never in a drop
   table, so they always survive. The word core is ASCII-lowercased before
   any table lookup, so case does not protect a token: a capitalized word that
   spells a stopword or filler ("The", "Very", "Anyway") is dropped, and
   `compact("The meeting moved …")` gives "Meeting moved …". Only a core that
   carries a digit is guaranteed to survive, because no drop-table entry
   contains one; numbers, quantities and dates therefore pass through
   verbatim.
2. *Stopword removal.* A fixed, conservative single-word list matched against
   the lowercase word core: the articles `a`, `an`, `the`; the fillers
   `really`, `very`, `quite`, `actually`, `basically`, `literally`, `honestly`,
   `frankly`; `anyway`; `please`; and the bare present copulas `is`, `are`,
   `am`. Modality words and past copulas stay, because they carry force or
   tense.
3. *Dense wording.* A fixed phrase table, longest match first at each
   position: `due to the fact that` becomes `because`, `at this point in time`
   becomes `now`, `in the event that` becomes `if`, `as a result of` becomes
   `because of`, `with regard to` becomes `regarding`, `in order to` becomes
   `to`; `make sure to`, `has been`, `have been`, `had been`, `kind of`,
   `sort of` and `of course` are dropped. No rewrite changes tense.
4. *Minimal markup.* Decorative Unicode punctuation folds to ASCII first:
   curly single quotes to `'`, curly double quotes to `"`, en dash, em dash
   and horizontal bar to `-`, the ellipsis character to `...`, and the
   no-break, figure and narrow no-break spaces to a space. No markdown is
   produced.
5. *Single spacing.* Whitespace runs collapse to one space. When a token is
   dropped or a phrase is rewritten to nothing, its trailing clause
   punctuation (`.`, `,`, `;`, `:`, `!`, `?`) moves onto the previous emitted
   token unless that token already ends in clause punctuation; a non-empty
   rewrite keeps the trailing punctuation of the last matched token.

The word core of a token strips leading and trailing ASCII punctuation and
lowercases ASCII letters only, so internal apostrophes and hyphens stay
(`doesn't` never matches a table). After joining, sentence starts are
recapitalized: the first character of the text, and the first character after
a `.`, `!` or `?` that is followed by whitespace or the end of the text, is
uppercased when it is an ASCII lowercase letter. A dot that follows another
dot (an ellipsis) or sits inside a number is not a terminator. Empty or
all-whitespace input yields the empty string. Changing any table entry
changes the output, so the golden vectors of both ports are regenerated
together.

**Token estimate.** `estimateTokenCount` returns a 64-bit integer (Swift
`Int64`, Rust `i64`): with `B` the UTF-8 byte count and `W` the
whitespace-separated word count, it is `(3·B + 16·W + 12) / 24` in integer
division, and 0 when `W` is 0. It blends the bytes-over-four and
four-thirds-per-word estimators and is advisory only, never load-bearing.

**Port asymmetry.** Rust also exposes `normalize_unicode_punctuation` and
`recapitalize_sentences` as `pub` functions of the `token_compaction` module.
Their Swift twins, `normalizeUnicodePunctuation(_:)` and
`recapitalizeSentences(_:)`, are internal to the package, as are the Swift
`stopwords` and `phrases` tables. The public contract shared by both ports is
`compact` and the estimator.

**Conformance.** `TokenCompactionConformanceTests.swift` and
`rust/tests/token_compaction_conformance.rs` pin the same golden inputs to the
same byte-exact outputs and estimates; `TokenCompactionTests.swift` covers the
individual rules.

## § 6: Error model (conceptual)

ML algorithms here reject out-of-domain input at the public entry
point via precondition (process-terminating, the substrate
convention for programmer-error contract violations):

- `NMFAlternatingLeastSquares.factorize` requires `V` rectangular
  (every row the same length), all entries finite (no NaN, no Inf),
  and all entries `≥ 0` (the Lee-Seung multiplicative-update theorem
  requires `V ≥ 0`).
- `RandomWalks.walk` requires a valid Markov kernel: every neighbor
  index in `[0, N)`, every edge weight finite and `≥ 0`.
  `RandomWalks.sampleWeighted` requires a non-empty neighbor list.
- `AprioriMining.mine` accepts any row set; out-of-domain enforcement
  is not applicable, but its output is a total order (see §5.20b).
- `FFT` raises on non-power-of-two signal lengths.
  As built, `FFT.forward` and `RhythmAnalysis.analyze` require a signal length
  that is a positive power of two (Swift precondition, Rust `assert!`);
  `analyze` also requires a positive bucket duration.
- `BradleyTerryEstimator` raises on observation weights ≤ 0.
  As built, neither port checks the weight: the constructor requires
  `learningRate > 0` and `l2 ≥ 0` (Swift precondition at init, Rust
  `assert!` in `BradleyTerryEstimator::new`).
- `PairingHandshake.validate` raises on signature mismatch.
  As built, neither port has a `validate`; the pairing precondition is
  that a `PairingNonce` holds exactly 32 bytes.
- `JacobiSVD.decompose` requires A non-empty, rectangular, m ≥ n,
  rank ≥ 1, sweeps ≥ 0.

All other failure modes are non-error returns (empty result,
`nil`, default-valued).

As built, further entry preconditions exist in both ports:
`DecayingMatrix` (positive dimensions and half-life), `DPParameters`
(ε > 0, δ in [0, 1), k ≥ 1), `ActionOutcomeKey` (both fields below 64),
`LLMCalibrationCurve` (finite claimed confidence, bucket in range, decay
factor in [0, 1]), `PartialStateRecall` (block indices 0 to 3; Swift also
`k ≥ 0`, which Rust's `usize` makes unrepresentable),
`CohesionRoster` (one similarity per member), `CompositeDistance`
(component distances in [0, 1]), `Sampling` (positive shape and Beta
parameters), and `RandomWalks.walkWithRestart` (`steps ≥ 1`, restart
probability in [0, 1)). Two surfaces return typed errors instead:
`PPMI.neighbours(request:)` and `PPMI.encode(score:)` throw `PPMIError`
(Rust `Result<_, PPMIError>`), and the cancellable
`JacobiSVD.decompose(A:rank:sweeps:shouldCancel:)` throws
`JacobiSVDCancelled` (Rust `decompose_cancellable` returns
`Err(JacobiSvdCancelled)`).

## § 7: Conformance requirements

Per I-7 and ML-5, federation-affecting algorithms ship shared
conformance vectors:

- **AuditLogFold vectors:** fold the same audit log on Swift and
  Rust, get identical `ProjectedRowState`.
- **MatrixDecay vectors:** decay over fixed durations and half-
  lives, identical cell values across ports.
- **TierContributionFingerprint vectors:** identical fingerprints
  across ports for identical contributions.
- **PairingHandshake vectors:** identical nonce derivation across
  ports.
- **FloatSimHash vectors:** identical signing across ports given
  identical hyperplane families and identical input embeddings. The batch
  projection (§ 5.10) is held to the same rule: its output equals the
  per-vector `project` output in both ports.

Rust `audit_log_fold`, `tier_contribution` and `dp_or_reduce` have in-module
tests. Cross-port suites under `rust/tests/` include
`cohesion_roster_tests.rs`, `conflict_projection_golden.rs`,
`conflict_projection_overflow.rs`, `content_fingerprint_tests.rs`,
`distillation_conformance.rs`, `feature_extractor_narrowing.rs`,
`float_simhash_batch.rs`, `float_simhash_kernel_equivalence.rs`,
`ppmi_conformance.rs`, `token_compaction_conformance.rs` and
`viz_graph_signals_tests.rs`.

Other algorithms (Bradley-Terry, NMF, FFT, eigenvalue centrality,
random walks) are conformance-tested but not federation-critical;
small floating-point drift between ports is tolerated within an
ε-bound per algorithm.

**Association-rule mining** is deterministic on IEEE-754 integer
arithmetic (counts and multiplications of exact integers over N).
It is bit-for-bit conformance-gated:

- **AssociationRuleMining vectors:** 8 hand-computed cases from
  `docs/validation/substrate_math_performance/test-harness/vectors/association_rule_mining.json`.
  Both ports (Swift SubstrateML and Rust `substrate_ml`) must
  reproduce all metrics bit-for-bit. `conviction == +infinity`
  is encoded as IEEE-754 `+Inf` (`0x000000000000f07f` LE).

## § 8: VizGraph telemetry layer

SubstrateML's five graph-analytic algorithms emit IntellectusLib telemetry
signals at their result boundary. This is the **VizGraph layer**: the
set of signals the moot-mgr Topology view reads to visualize graph-analytic
results in real time.

### § 8.1 Design principles

- **Off by default.** Monitoring is disabled at process start. The
  off-path cost is a single atomic-bool load plus a branch (~1 ns).
  The result value is bit-identical whether monitoring is enabled or
  disabled: the emit is a pure side-effect that does not alter outputs.

- **Caller-supplied timestamps.** The `ts: Double` parameter is the
  caller's wall-clock epoch time. SubstrateML never reads a clock
  internally per invariant ML-1 (every algorithm here is pure).

- **Estate tagging.** The `estate: String` parameter is forwarded to
  the metric's `tags` dictionary. Callers at the substrate layer pass
  `""` when no estate context is available; kit-layer callers
  (LocusKit, GeniusLocusKit) pass the estate identifier.

### § 8.2 The five VizGraph signals

| Metric name              | Algorithm                       | Value                  | Tags                                              |
|--------------------------|--------------------------------|------------------------|--------------------------------------------------|
| `community.assignment`   | `CommunityDetection.detect` / `detectFull` | community count | estate, node_count, community_count          |
| `centrality.score`       | `EigenvalueCentrality.compute` | 1.0 (completion)       | estate, node_count, iterations_to_convergence    |
| `nmf.factor`             | `NMFAlternatingLeastSquares.factorize` | final reconstruction error | estate, rows, cols, rank            |
| `anomaly.flag`           | `AnomalyDetection.rollingZScore` / `rollingModifiedZScore` | abs(z-score) | estate, method, window_size |
| `edge.decayed_weight`    | `MatrixDecay.apply`            | applied decay factor   | estate, matrix_rows, matrix_cols, elapsed_seconds|

Canonical metric name constants live in `VizGraphSignals.swift` (Swift)
and `viz_graph_signals.rs` (Rust). The string values are identical across
both ports.

### § 8.3 Emit site contract

Each algorithm emits exactly one sample per call when monitoring is
enabled. Early-return paths behave as follows:

- `CommunityDetection.detect`: empty or zero-weight input → returns
  immediately with no emit (no graph, no community signal to report).
- `CommunityDetection.detectFull`: same degenerate-input contract as
  `detect`; otherwise emits exactly ONE sample for the FINAL partition
  at the outer boundary regardless of how many aggregation levels run
  (the per-level phase-1 cores are non-emitting).
- `MatrixDecay.apply`: `dt == 0` (no time elapsed) → emits one sample
  with `value = 1.0` (identity factor, elapsed_seconds="0"). This
  distinguishes "the daemon checked but found no work" from "the daemon
  never ran."

All other algorithms: one sample unconditionally when monitoring is enabled.

### § 8.4 Dependency

IntellectusLib is a declared dependency of SubstrateML
(authority: `the package-dependency rule`).
The VizGraph emit is the only use of IntellectusLib in this package.

### § 8.5 Conformance

The emit does not affect algorithm outputs. The conformance requirement
for each algorithm (§ 7) is extended to include a monitoring conformance
check: the algorithm must produce bit-identical output when called with
monitoring enabled versus disabled, for the same inputs and seed. The
monitoring conformance tests in `VizGraphSignalsTests.swift` and
`viz_graph_signals_tests.rs` check selected outputs; the Swift NMF test
checks final error and iteration count.

## Security repair contract

### Cooperative decomposition cancellation

Jacobi decomposition admits a caller-owned cancellation predicate. Cancellation
checks occur outside parallel column-pair rounds and never change completed
arithmetic. Partial factors are discarded; uncancelled output remains identical
between the cancellable and non-cancellable entry points in both ports.
