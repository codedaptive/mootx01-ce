---
title: SubstrateML Interface
version: 5.0.1
status: active
date: 2026-11-28
description: Public API surface for SubstrateML in both the Swift and Rust ports.
spec_type: kit
authors: MOOTx01 maintainers
package: SubstrateML
languages: [swift, rust]
relates_to:
  - docs/reference/SUBSTRATEML_SPEC.md
  - docs/reference/SUBSTRATETYPES_INTERFACE.md
  - docs/reference/SUBSTRATEKERNEL_INTERFACE.md
purpose: |
  Public API surface of SubstrateML in both ports. Its Swift
  files publish the cold-path algorithms over substrate types: the
  audit-log fold, matrix decay, Bradley-Terry estimation, NMF, FFT,
  eigenvalue centrality, lattice distance, anomaly / community
  detection, feature extractors, float-input SimHash, moment summary,
  partial-state recall, pairing handshake, tier-contribution
  fingerprint, tier-ascending query, action-outcome matrix, DP-OR
  reduction, LLM calibration curve, information theory, temporal
  compression, temporal-causality fold, pairwise association-rule
  mining, Apriori rule mining, row-attribute projection, bounded
  formal concept analysis, the Duquenne–Guigues concept-implication
  basis, a deterministic Jacobi SVD, the five-stage distillation
  pipeline (TypedDecayWeighting, DeltaFeatureExtractor,
  DistillationScorer, DistillationPipeline, DistilledHeader), the
  ConflictCue pairwise text-conflict screen, the sparse PPMI kernel,
  the shingle-similarity, sampling, cohesion-roster and
  content-fingerprint primitives, the deterministic contradiction
  projection (ConflictProjection), the meeting-decision extractor
  (MeetingDecisionExtractor), the token-compaction transform
  (TokenCompaction), and the VizGraph signal names. The Rust mirror
  exposes the same shapes.
---

# SubstrateML Interface

## PPMI public surface

| Swift / Rust | Public contract |
|---|---|
| `DirectedPairCount` | Source term ID, context term ID and UInt64/u64 count. |
| `PPMIRequest` | `counts`, `keep`, `alpha`, `workLimit` / `work_limit`. |
| `PPMINeighbour` | Term ID and positive score. |
| `PPMIResult` | Neighbors keyed by source term, completed, consumed work and optional reason. |
| `PPMIError` | Invalid request, inconsistent pair, count overflow or nonfinite value. |
| `PPMI.neighbours(request:)` / `ppmi::neighbours` | Throwing / Result-returning pure sparse calculation. |
| `PPMI.encode(score:)` / `ppmi::encode` | Checked millibit Int16 encoding. |

The request contains a work limit, not a cancellation closure. Callers prevent
publication after cancellation or cohort change. NMF and Jacobi SVD signatures
remain unchanged. See the [specification](SUBSTRATEML_SPEC.md) for bounds.

## § 1: Package layout

**Swift:** `packages/libs/SubstrateML/`

- `Sources/SubstrateML/`: 170 files, most holding one type or one extension
  (including `TemporalCausalityFold.swift`, `RowAttributeView.swift`,
  `AprioriMining.swift`, `ConceptImplications.swift`, `JacobiSVD.swift`,
  `ConflictCue.swift`, `DeltaFeatureExtractor.swift`,
  `TypedDecayWeighting.swift`, `DistillationScorer.swift`,
  `DistillationPipeline.swift`, `ConflictProjection.swift`,
  `MeetingDecisionExtractor.swift`, `TokenCompaction.swift`, `PPMI.swift`,
  `CohesionRoster.swift`, `ContentFingerprint.swift`, and
  `VizGraphSignals.swift`).
- `Tests/SubstrateMLTests/`: unit + conformance.
- `Package.swift`: depends on `SubstrateTypes`, `SubstrateKernel`,
  `ContextDistillLib`, `IntellectusLib`.

**Rust:** `packages/libs/SubstrateML/rust/`

- `src/lib.rs`: crate root.
- `src/<algorithm>.rs`: per-algorithm module.
- `tests/`: conformance.
- `Cargo.toml`: depends on `substrate-types`, `substrate-kernel`,
  `context-distill-lib`, `intellectus-lib`.
- `src/lib.rs` also exports `pub const VERSION: &str = "1.0.0-skeleton"`, a
  crate marker string with no Swift counterpart; it is not the document
  version and nothing in the package reads it.

Naming differs by port convention; *results* are bit-for-bit
identical for federation-affecting algorithms (SPEC § 7, ML-5).

## § 2: Public types

This section lists the top-level public types per algorithm. Where
an algorithm exposes only a namespace `enum X { static func ... }`
plus its result type(s), the namespace is listed but signatures
live in § 3.

### `ProjectedRowState`, `AuditLogFold`

SPEC § 5.1.

```swift
public struct ProjectedRowState: Sendable, Equatable {
    public var rowId: UUID
    public var nounType: NounType
    public var stateRaw: UInt8
    public var adjectiveBitmap: Int64
    public var operationalBitmap: Int64
    public var provenanceBitmap: Int64
    public var latticeAnchor: LatticeAnchor
    public var tombstoned: Bool
    public var lastEventHLC: HLC
    public init(rowId: UUID, nounType: NounType, stateRaw: UInt8, /* … */)
}

public enum AuditLogFold {
    // Project from an unordered [AuditEvent] slice (the fold sorts by HLC).
    public static func projectCurrentState(
        rowId: UUID, nounType: NounType, events: [AuditEvent]
    ) -> ProjectedRowState?
    public static func projectStateAt(
        rowId: UUID, nounType: NounType, events: [AuditEvent], asOf: HLC
    ) -> ProjectedRowState?
    public static func projectAll(
        events: [AuditEvent], asOf: HLC? = nil,
        nounTypeFor: (UUID) -> NounType
    ) -> [UUID: ProjectedRowState]
}
```

```rust
pub struct ProjectedRowState { /* same fields, snake_case; row_id: RowId */ }
pub struct AuditLogFold;
impl AuditLogFold {
    // RowId = substrate_types::RowId (newtype over u128).
    pub fn project_current_state(row_id: RowId, noun_type: NounType, events: &[AuditEvent]) -> Option<ProjectedRowState>;
    pub fn project_state_at(row_id: RowId, noun_type: NounType, events: &[AuditEvent], as_of: HLC) -> Option<ProjectedRowState>;
    pub fn project_all<F: Fn(RowId) -> NounType>(events: &[AuditEvent], as_of: Option<HLC>,
                                                  noun_type_for: F) -> HashMap<RowId, ProjectedRowState>;
}
```

### `DecayingMatrix`, `MatrixDecay`, `DecayHalfLives`

SPEC § 5.2.

```swift
public struct DecayingMatrix: Sendable {
    public let rows: Int
    public let cols: Int
    public var values: [Double]
    public let halfLifeSeconds: Double
    public var lastDecayTimeSeconds: Int64
    // Cells start at 0. Precondition: rows > 0, cols > 0, halfLifeSeconds > 0.
    public init(rows: Int, cols: Int, halfLifeSeconds: Double, lastDecayTimeSeconds: Int64 = 0)
    public subscript(row: Int, col: Int) -> Double { get set }   // row-major
}
public enum MatrixDecay {
    public static func apply(to matrix: inout DecayingMatrix, nowSeconds: Int64,
                             estate: String = "", ts: Double = 0)
    public static func decayFactor(elapsedSeconds: Double, halfLifeSeconds: Double) -> Double
    public static func decayAndAdd(to matrix: inout DecayingMatrix, nowSeconds: Int64,
                                   row: Int, col: Int, increment: Double)
}
extension Double {
    public static let ln2: Double   // 0.6931471805599453, matches Rust f64::consts::LN_2
}
public enum DecayHalfLives {
    public static let fieldPresenceSeconds:     Double = 90  * 86400
    public static let correlationSeconds:       Double = 180 * 86400
    public static let coActivationSeconds:      Double = 60  * 86400
    public static let temporalCausalitySeconds: Double = 30  * 86400
    public static let actionOutcomesSeconds:    Double = 365 * 86400
    public static let calibrationSeconds:       Double = 730 * 86400
    public static let wRankingSeconds:          Double = 90  * 86400
}
```

```rust
// substrate_ml::decay
pub struct DecayingMatrix { pub rows: usize, pub cols: usize, pub values: Vec<f64>,
                            pub half_life_seconds: f64, pub last_decay_time_seconds: i64 }
impl DecayingMatrix {
    // Panics unless rows > 0, cols > 0, half_life_seconds > 0.
    pub fn new(rows: usize, cols: usize, half_life_seconds: f64, last_decay_time_seconds: i64) -> Self;
    pub fn get(&self, row: usize, col: usize) -> f64;
    pub fn set(&mut self, row: usize, col: usize, value: f64);
    pub fn add(&mut self, row: usize, col: usize, increment: f64);
}
pub fn apply(matrix: &mut DecayingMatrix, now_seconds: i64, estate: &str, ts: f64);
pub fn decay_factor(elapsed_seconds: f64, half_life_seconds: f64) -> f64;
pub fn decay_and_add(matrix: &mut DecayingMatrix, now_seconds: i64,
                     row: usize, col: usize, increment: f64);
pub mod half_lives {
    pub const FIELD_PRESENCE_SECONDS: f64;      // 90 days
    pub const CORRELATION_SECONDS: f64;         // 180 days
    pub const CO_ACTIVATION_SECONDS: f64;       // 60 days
    pub const TEMPORAL_CAUSALITY_SECONDS: f64;  // 30 days
    pub const ACTION_OUTCOMES_SECONDS: f64;     // 365 days
    pub const CALIBRATION_SECONDS: f64;         // 730 days
    pub const W_RANKING_SECONDS: f64;           // 90 days
}
```

### `PreferenceObservation`, `BradleyTerryEstimator`

SPEC § 5.3.

A win-over-a-loser-set observation keyed by `UUID` row identifiers;
the estimator is online SGD over a `[UUID: Double]` strength map.

```swift
public struct PreferenceObservation: Sendable {
    public let winnerID: UUID
    public let losers: [UUID]
    public let weight: Double          // typically 1.0
    public init(winnerID: UUID, losers: [UUID], weight: Double = 1.0)
}
public struct BradleyTerryEstimator: Sendable {
    public private(set) var theta: [UUID: Double]
    public let learningRate: Double
    public let l2: Double
    // Precondition: learningRate > 0, l2 >= 0. Observation weights are not checked.
    public init(learningRate: Double = 0.05, l2: Double = 0.001, theta: [UUID: Double] = [:])
    public mutating func observe(_ obs: PreferenceObservation)
    public mutating func observeBatch(_ observations: [PreferenceObservation])
    public func strength(of rowID: UUID) -> Double
    public func probability(_ a: UUID, beats b: UUID) -> Double
}
```

```rust
pub struct PreferenceObservation { pub winner_id: RowId, pub losers: Vec<RowId>, pub weight: f64 }
impl PreferenceObservation {
    pub fn new(winner_id: RowId, losers: Vec<RowId>) -> Self;            // weight = 1.0
    pub fn with_weight(winner_id: RowId, losers: Vec<RowId>, weight: f64) -> Self;
}
pub struct BradleyTerryEstimator { pub theta: HashMap<RowId, f64>, pub learning_rate: f64, pub l2: f64 }
impl Default for BradleyTerryEstimator { /* learning_rate 0.05, l2 0.001, empty theta */ }
impl BradleyTerryEstimator {
    // Panics unless learning_rate > 0 and l2 >= 0 (assert!). No Result.
    pub fn new(learning_rate: f64, l2: f64) -> Self;
    pub fn observe(&mut self, obs: &PreferenceObservation);
    pub fn observe_batch(&mut self, observations: &[PreferenceObservation]);
    pub fn strength(&self, row_id: RowId) -> f64;
    pub fn probability_beats(&self, a: RowId, b: RowId) -> f64;
}
```

### `NMFFactorization`, `NMFAlternatingLeastSquares`

SPEC § 5.4.

```swift
public struct NMFFactorization: Sendable {
    public let W: [[Float32]]   // m × k
    public let H: [[Float32]]   // k × n
    public let rank: Int
    public let iterations: Int
    public let finalError: Float32
    public init(W: [[Float32]], H: [[Float32]], rank: Int, iterations: Int, finalError: Float32)
}
public enum NMFAlternatingLeastSquares {
    // Precondition: V rectangular, all entries finite, all entries ≥ 0
    // (Lee-Seung theorem requires V ≥ 0). Violations trigger precondition.
    public static func factorize(V: [[Float32]],
                                 rank: Int,
                                 maxIterations: Int = 100,
                                 tolerance: Float32 = 1e-4,
                                 seed: UInt64 = 0xDEADBEEFCAFEBABE,
                                 estate: String = "", ts: Double = 0) -> NMFFactorization
    public static func reconstructionError(V: [[Float32]], W: [[Float32]], H: [[Float32]]) -> Float32
}
```

```rust
pub struct NMFFactorization { pub w: Vec<Vec<f32>>, pub h: Vec<Vec<f32>>,
                              pub rank: usize, pub iterations: usize, pub final_error: f32 }
pub struct NMFAlternatingLeastSquares;
impl NMFAlternatingLeastSquares {
    // Same preconditions as Swift; violations panic.
    pub fn factorize(v: &[Vec<f32>], rank: usize, max_iterations: usize,
                     tolerance: f32, seed: u64, estate: &str, ts: f64) -> NMFFactorization;
    pub fn reconstruction_error(v: &[Vec<f32>], w: &[Vec<f32>], h: &[Vec<f32>]) -> f32;
    // Matrix helpers that are pub in Rust; their Swift twins are internal.
    pub fn mat_mul(a: &[Vec<f32>], b: &[Vec<f32>]) -> Vec<Vec<f32>>;
    pub fn mat_mul_atb(a: &[Vec<f32>], b: &[Vec<f32>]) -> Vec<Vec<f32>>;
    pub fn mat_mul_abt(a: &[Vec<f32>], b: &[Vec<f32>]) -> Vec<Vec<f32>>;
}
```

### `NMFDoubleFrobeniusSquaredFactorization`, `NMFDoubleFrobeniusSquared`

SPEC § 5.4b. **Not yet wired to production consumers.** An f64/Frobenius²
variant that must pass performance benchmarking before any consumer wires to
it. Correctness-gated: Swift scalar ↔ Rust scalar produce bit-identical output.
Conformance vector: `nmf_double_frobenius_squared.json`.

```swift
public struct NMFDoubleFrobeniusSquaredFactorization: Sendable, Equatable, Codable {
    public let w: [Double]           // rows × rank, row-major
    public let h: [Double]           // rank × cols, row-major
    public let rows: Int
    public let cols: Int
    public let rank: Int
    public let reconstructionError: Double  // raw Frobenius² (NOT RMS)
    public let iterations: Int
    public func loadings(forRow row: Int) -> [Double]
}
// PRODUCTION GATE: do not wire production consumers until benchmarked.
public enum NMFDoubleFrobeniusSquared {
    public static let defaultMaxIterations: Int   // 100
    public static let defaultTolerance: Double    // 1e-6 (Frobenius² delta)
    public static func factorize(
        o: [Double], rows: Int, cols: Int, rank: Int,
        seed: UInt64 = 0xC0FFEE_BABE_BEEF,
        maxIterations: Int = defaultMaxIterations,
        tolerance: Double = defaultTolerance
    ) -> NMFDoubleFrobeniusSquaredFactorization
}
```

```rust
// PRODUCTION GATE: do not wire production consumers until benchmarked.
pub struct NMFDoubleFrobeniusSquaredFactorization {
    pub w: Vec<f64>, pub h: Vec<f64>,
    pub rows: usize, pub cols: usize, pub rank: usize,
    pub reconstruction_error: f64,  // raw Frobenius² (NOT RMS)
    pub iterations: usize,
}
impl NMFDoubleFrobeniusSquaredFactorization {
    pub fn loadings_for_row(&self, row: usize) -> Vec<f64>;
}
pub struct NMFDoubleFrobeniusSquared;
impl NMFDoubleFrobeniusSquared {
    pub const DEFAULT_MAX_ITERATIONS: usize;   // 100
    pub const DEFAULT_TOLERANCE: f64;          // 1e-6
    pub fn factorize(o: &[f64], rows: usize, cols: usize, rank: usize,
                     seed: u64, max_iterations: usize, tolerance: f64)
        -> NMFDoubleFrobeniusSquaredFactorization;
}
```

### `Complex`, `FFT`, `RhythmResult`

SPEC § 5.5.

```swift
public struct Complex: Hashable, Sendable {
    public var real: Double
    public var imag: Double
    public init(real: Double, imag: Double)
    public static let zero: Complex
    public var magnitude: Double { get }
    public var magnitudeSquared: Double { get }
    public static func + (a: Complex, b: Complex) -> Complex
    public static func - (a: Complex, b: Complex) -> Complex
    public static func * (a: Complex, b: Complex) -> Complex
}
public enum FFT {
    // Precondition: input length is a positive power of two.
    public static func forward(real input: [Double]) -> [Complex]
    public static func magnitudeSpectrum(real input: [Double]) -> [Double]
}
public struct RhythmResult: Sendable, Hashable {
    public let dominantPeriodSeconds: Double?
    public let spectralEnergy: Double
    public let windowBuckets: Int
    public let bucketDurationSeconds: Double
}
public enum RhythmAnalysis {
    // Precondition: series length a positive power of two; bucketDurationSeconds > 0.
    public static func analyze(series: [Double], bucketDurationSeconds: Double) -> RhythmResult
    // Precondition: block in 0...3, bitPosition in 0...63.
    public static func analyze(fingerprints: [Fingerprint256], block: Int,
                               bitPosition: Int, bucketDurationSeconds: Double) -> RhythmResult
}
```

```rust
// substrate_ml::fft
pub struct Complex { pub real: f64, pub imag: f64 }
impl Complex {
    pub const ZERO: Complex;
    pub const fn new(real: f64, imag: f64) -> Self;
    pub fn magnitude(&self) -> f64;
    pub fn magnitude_squared(&self) -> f64;
}
// impl Add, Sub, Mul for Complex.
pub fn forward(input: &[f64]) -> Vec<Complex>;   // panics unless len is a positive power of two
pub fn magnitude_spectrum(input: &[f64]) -> Vec<f64>;
pub struct RhythmResult { pub dominant_period_seconds: Option<f64>, pub spectral_energy: f64,
                          pub window_buckets: usize, pub bucket_duration_seconds: f64 }
pub fn analyze(series: &[f64], bucket_duration_seconds: f64) -> RhythmResult;
pub fn analyze_fingerprints(fingerprints: &[Fingerprint256], block: usize,
                            bit_position: usize, bucket_duration_seconds: f64) -> RhythmResult;
// No inverse transform in either port.
```

### `EigenvalueCentrality`

SPEC § 5.6.

```swift
public enum EigenvalueCentrality {
    public typealias Adjacency = [[(neighbor: Int, weight: Double)]]
    public static let defaultMaxIterations: Int = 100
    public static let defaultTolerance: Double = 1.0e-6
    // § 8 documents `estate: String = ""`, `ts: Double = 0`. As built: no
    // default (EigenvalueCentrality.swift:96-97).
    public static func compute(
        adjacency: Adjacency,
        maxIterations: Int = defaultMaxIterations,
        tolerance: Double = defaultTolerance,
        estate: String,
        ts: Double
    ) -> [Double]
}
```

```rust
pub struct EigenvalueCentrality;
impl EigenvalueCentrality {
    pub const DEFAULT_MAX_ITERATIONS: usize;   // 100
    pub const DEFAULT_TOLERANCE: f64;          // 1.0e-6
    pub fn compute(adjacency: &[Vec<(usize, f64)>], max_iterations: usize, tolerance: f64,
                   estate: &str, ts: f64) -> Vec<f64>;
}
```

### `RandomWalks`, `SplitMix64`

SPEC § 5 (background).

```swift
public struct SplitMix64 {
    public var state: UInt64
    public init(seed: UInt64)
    public mutating func next() -> UInt64
}
public enum RandomWalks {
    public typealias Adjacency = [[(neighbor: Int, weight: Double)]]
    public static let defaultRestartProb: Double = 0.15

    // Indexed walk (NeuronKit / FreeAssociation consumer).
    // Precondition: every neighbor index in [0, N); every weight finite and ≥ 0.
    public static func walk(adjacency: Adjacency, start: Int, length: Int,
                            restartProb: Double = defaultRestartProb, seed: UInt64) -> [Int]

    // RowId walk (CognitionKit ExploratoryRecall consumer, cookbook § 19.1).
    // Operates in RowId (UUID) space; accumulates visit counts per RowId.
    // Preconditions: steps ≥ 1; restartProbability in [0, 1).
    public static func walkWithRestart(
        seed: RowId,
        steps: Int,
        restartProbability: Float32,
        rngSeed: UInt64,
        adjacency: [RowId: [RowId]]
    ) -> [RowId: Int]

    // Precondition: neighbors must be non-empty.
    public static func sampleWeighted(_ neighbors: [(neighbor: Int, weight: Double)],
                                      rng: inout SplitMix64) -> Int
    public static func uniform01(_ rng: inout SplitMix64) -> Double
}
```

```rust
pub struct SplitMix64 { pub state: u64 }
impl SplitMix64 { pub fn new(seed: u64) -> Self; pub fn next(&mut self) -> u64; }
pub struct RandomWalks;
impl RandomWalks {
    pub const DEFAULT_RESTART_PROB: f64;   // 0.15
    // Indexed walk (NeuronKit consumer). Same preconditions as Swift; violations panic.
    pub fn walk(adjacency: &[Vec<(usize, f64)>], start: usize, length: usize,
                restart_prob: f64, seed: u64) -> Vec<usize>;

    // RowId walk (CognitionKit ExploratoryRecall consumer, cookbook § 19.1).
    // Returns HashMap<RowId, u64> visit counts. RowId = substrate_types::row::RowId(u128).
    // Preconditions: steps ≥ 1; restart_probability in [0, 1).
    pub fn walk_with_restart(
        seed: RowId,
        steps: usize,
        restart_probability: f32,
        rng_seed: u64,
        adjacency: &HashMap<RowId, Vec<RowId>>,
    ) -> HashMap<RowId, u64>;

    pub fn sample_weighted(neighbors: &[(usize, f64)], rng: &mut SplitMix64) -> usize;
    pub fn uniform01(rng: &mut SplitMix64) -> f64;
}
```

### `Sampling`

SPEC § 5 (continuous-distribution samplers; cookbook §8.17).
Conformance-gated to exact f64 bit-identity (vector `sampling`,
CRC `0xfc883023`). All entry points thread the caller's `SplitMix64`
by reference; deterministic and cross-port reproducible from one seed.
Reuses `RandomWalks.uniform01`; does not re-own the RNG.

```swift
public enum Sampling {
    // Normal(0,1) via Box-Muller (cosine branch; fixed two-uniform draw).
    public static func sampleNormal(rng: inout SplitMix64) -> Double
    // Gamma(shape, scale=1) via Marsaglia-Tsang; Ahrens-Dieter reduction for shape<1.
    // Precondition: shape > 0.
    public static func sampleGamma(shape: Double, rng: inout SplitMix64) -> Double
    // Beta(alpha, beta) via the Gamma ratio. Precondition: alpha > 0, beta > 0.
    public static func sampleBeta(alpha: Double, beta: Double, rng: inout SplitMix64) -> Double
}
```

```rust
pub mod sampling {
    // Same algorithms, same RNG draw order; preconditions panic.
    pub fn sample_normal(rng: &mut SplitMix64) -> f64;
    pub fn sample_gamma(shape: f64, rng: &mut SplitMix64) -> f64;
    pub fn sample_beta(alpha: f64, beta: f64, rng: &mut SplitMix64) -> f64;
}
```

### `ShingleSimilarity`

SPEC § 5 (recall-ranking set similarity; cookbook §8.20).
Conformance-gated to exact f32 bit-identity (vector `shingle_similarity`,
CRC `0x8a5d8888`). The substrate home for the character-shingle Jaccard
used by recall-ranking diversity (MMR) passes: `NeuronKit`'s
`HybridRecallEngine` rerank term and `GeniusLocusKit`'s `RecallDirector`
unionBest dedup term delegate here in both ports (both kits already depend
on SubstrateML). Their same-container and source-mask shortcuts still bypass
this similarity for those pairs. Pure
function of two strings: 3-character lowercase shingles, `|∩| / |∪|`
as f32; both-empty inputs score 0.0. No locale transforms, no clock,
no randomness.

```swift
public enum ShingleSimilarity {
    public static let windowSize: Int  // 3
    // The set of 3-char lowercase shingles of `s`. 1–2 chars -> single
    // whole-string shingle; "" -> empty set.
    public static func shingles(_ s: String) -> Set<String>
    // Jaccard over the shingle sets. Both empty -> 0.0.
    public static func similarity(_ a: String, _ b: String) -> Float32
    // Same Jaccard over pre-computed shingle sets; the string form delegates here.
    public static func similarity(_ sa: Set<String>, _ sb: Set<String>) -> Float32
}
```

```rust
pub mod shingle_similarity {
    pub const WINDOW_SIZE: usize;  // 3
    pub fn shingles(s: &str) -> std::collections::BTreeSet<String>;
    pub fn similarity(a: &str, b: &str) -> f32;
    pub fn similarity_sets(sa: &BTreeSet<String>, sb: &BTreeSet<String>) -> f32;
}
```

### `CohesionRoster`

SPEC § 5.5c. The integer bookkeeping behind the incremental per-chest
anomaly sweep (ADR-026). Per member: id, content digest, exact Int64 sum
of its quantised similarities to every other member. The caller computes
the similarities (`ShingleSimilarity`, roster order) and hands them in.
Pinned vector: `CohesionRosterTests` / `cohesion_roster_tests.rs`.

```swift
public struct CohesionRoster: Equatable, Sendable, Codable {
    public struct Entry: Equatable, Sendable, Codable {
        public let id: String
        public var digest: String
        public var sum: Int64
        public init(id: String, digest: String, sum: Int64)
    }
    public static let scale: Int32                       // 1 << 24
    public private(set) var entries: [Entry]
    public init(entries: [Entry] = [])
    // Float32 similarity in [0, 1] -> 24-bit fixed point, round to nearest.
    public static func quantise(_ similarity: Float32) -> Int32
    // `similarities[i]` is the new member's similarity to `entries[i]`.
    public mutating func add(id: String, digest: String, similarities: [Int32])
    public mutating func remove(id: String, similarities: [Int32])
    public mutating func replace(id: String, digest: String,
                                 oldSimilarities: [Int32], newSimilarities: [Int32])
    // z <= -threshold is anomalous; under minimumSize nothing flags.
    public func flags(threshold: Float32, minimumSize: Int = 3) -> [(id: String, anomalous: Bool)]
}
```

```rust
pub mod cohesion_roster {
    pub struct RosterEntry { pub id: String, pub digest: String, pub sum: i64 }
    pub struct CohesionRoster { .. }   // Default, Clone, PartialEq, serde
    impl CohesionRoster {
        pub const SCALE: i32;                                  // 1 << 24
        pub fn new(entries: Vec<RosterEntry>) -> Self;
        pub fn entries(&self) -> &[RosterEntry];
        pub fn quantise(similarity: f32) -> i32;
        pub fn add(&mut self, id: &str, digest: &str, similarities: &[i32]);
        pub fn remove(&mut self, id: &str, similarities: &[i32]);
        pub fn replace(&mut self, id: &str, digest: &str,
                       old_similarities: &[i32], new_similarities: &[i32]);
        pub fn flags(&self, threshold: f32, minimum_size: usize) -> Vec<(String, bool)>;
    }
}
```

### `ContentFingerprint`

SPEC § 5.5d. The 256-bit feature SimHash of a text's character
3-shingles: the chest placement key input (LocusKit § 12). A pure function
of the text (no manifest, no hyperplane family, no clock) so it is the
same on every device and both ports. The empty text yields the zero
fingerprint. Pinned vectors: `ContentFingerprintTests` /
`content_fingerprint_tests.rs`.

```swift
public enum ContentFingerprint {
    public static let blockSalts: [String]        // "c0:", "c1:", "c2:", "c3:"
    public static func fingerprint(of text: String) -> Fingerprint256
    // Same math over a set the caller already built for the cohesion statistic.
    public static func fingerprint(ofShingles shingles: Set<String>) -> Fingerprint256
}
```

```rust
pub mod content_fingerprint {
    pub const BLOCK_SALTS: [&str; 4];
    pub fn fingerprint(text: &str) -> Fingerprint256;
    pub fn fingerprint_of_shingles(set: &BTreeSet<String>) -> Fingerprint256;
}
```

### `LatticeAnchorStr`, `UDCTreeDistance`, `LatticeDistance`, `WikidataAdjacencyProvider`

SPEC § 5.7.

```swift
public struct LatticeAnchorStr: Hashable, Sendable {
    public let udc: String
    public let qid: UInt64
    public init(udc: String, qid: UInt64 = 0)
}
public enum UDCTreeDistance {
    public static func longestCommonPrefixLength(_ a: String, _ b: String) -> Int
    public static func distance(_ a: String, _ b: String) -> Double
}
public protocol WikidataAdjacencyProvider {
    /// Q-IDs reachable from `qid` by one {subclass_of, instance_of, part_of} edge.
    func neighbors(of qid: UInt64) -> Set<UInt64>
}
public enum WikidataGraphDistance {
    public static let maxDepth: Int = 4
    public static let normalizationScale: Double = 3.0
    public static func shortestPathLength(from a: UInt64, to b: UInt64,
                                          provider: WikidataAdjacencyProvider, maxDepth: Int) -> Int?
    public static func distance(from a: UInt64, to b: UInt64,
                                provider: WikidataAdjacencyProvider, maxDepth: Int = maxDepth) -> Double
}
public enum LatticeDistance {
    public static let defaultAlphaUDC: Double = 0.5
    public static let defaultAlphaQID: Double = 0.5
    // Hashed-LatticeAnchor proxy (binary equality):
    public static func distance(_ a: LatticeAnchor, _ b: LatticeAnchor) -> Float32
    public static func isInSubtree(_ child: LatticeAnchor, of parent: LatticeAnchor) -> Bool
    // True combined UDC-tree + Wikidata-graph distance over the string form:
    public static func distance(_ a: LatticeAnchorStr, _ b: LatticeAnchorStr,
                                provider: WikidataAdjacencyProvider,
                                alphaUDC: Double = defaultAlphaUDC,
                                alphaQID: Double = defaultAlphaQID) -> Double
}
```

```rust
pub struct LatticeAnchorStr { pub udc: String, pub qid: u64 }   // qid 0 = null
impl LatticeAnchorStr { pub fn new(udc: impl Into<String>, qid: u64) -> Self; }
pub trait WikidataAdjacencyProvider { fn neighbors(&self, qid: u64) -> HashSet<u64>; }
impl UDCTreeDistance {
    pub fn longest_common_prefix_length(a: &str, b: &str) -> usize;
    pub fn distance(a: &str, b: &str) -> f64;
}
impl WikidataGraphDistance {
    pub const MAX_DEPTH: usize;              // 4
    pub const NORMALIZATION_SCALE: f64;      // 3.0
    pub fn shortest_path_length(a: u64, b: u64, provider: &dyn WikidataAdjacencyProvider,
                                max_depth: usize) -> Option<usize>;
    pub fn distance(a: u64, b: u64, provider: &dyn WikidataAdjacencyProvider, max_depth: usize) -> f64;
}
impl LatticeDistance {
    pub const DEFAULT_ALPHA_UDC: f64;   // 0.5
    pub const DEFAULT_ALPHA_QID: f64;   // 0.5
    pub fn distance_hashed(a: &LatticeAnchor, b: &LatticeAnchor) -> f32;
    // As built, the Rust port has no distance_hashed and no is_in_subtree: the
    // hashed-LatticeAnchor proxy and the subtree test exist only in Swift.
    pub fn distance(a: &LatticeAnchorStr, b: &LatticeAnchorStr,
                    provider: &dyn WikidataAdjacencyProvider, alpha_udc: f64, alpha_qid: f64) -> f64;
}
```

### `CompositeDistance`

SPEC § 5.8.

```swift
public enum CompositeDistance {
    public static let defaultAlphaLattice: Double = 0.5
    public static let defaultAlphaFingerprint: Double = 0.5
    public static let fingerprintTotalBits: Int = 256
    public static func distance(
        latticeDistance: Double,                 // must be in [0, 1]
        fingerprintHammingDistance: Int,
        alphaLattice: Double = defaultAlphaLattice,
        alphaFingerprint: Double = defaultAlphaFingerprint,
        compatibleSeedScope: Bool = true
    ) -> Double
}
```

```rust
impl CompositeDistance {
    pub const DEFAULT_ALPHA_LATTICE: f64;       // 0.5
    pub const DEFAULT_ALPHA_FINGERPRINT: f64;   // 0.5
    pub const FINGERPRINT_TOTAL_BITS: usize;    // 256
    // Panics (assert!) when a component distance is outside [0, 1].
    pub fn distance(lattice_distance: f64, fingerprint_hamming_distance: usize,
                    alpha_lattice: f64, alpha_fingerprint: f64,
                    compatible_seed_scope: bool) -> f64;
}
```

### `StreamSourceFlag`, `AmbientSampleRow`, the five extractors + their samples

SPEC § 5.9. Five platform-specific extractor structs each take a typed
`*Sample` and produce an `AmbientSampleRow` via
`extract(_:hlc:rowId:)`. There is no `FeatureExtractors` Interface type;
each extractor is used directly.

`StreamSourceFlag` is a single-bit-per-source bitmap (raw values are
powers of two, not ordinals). `AmbientSampleRow` carries the raw
`streamSource: UInt8` bitmap (field p06), not the enum directly. Each
extractor is constructed with the per-block `[HyperplaneFamily]` and
exposes an `extract` method.

```swift
public enum StreamSourceFlag: UInt8, Sendable {
    case healthkit       = 0b0000_0001
    case corelocation    = 0b0000_0010
    case eventkit        = 0b0000_0100
    case screentime      = 0b0000_1000
    case systemTelemetry = 0b0001_0000
    case latticeLookup   = 0b0010_0000
}
public struct AmbientSampleRow: Sendable {
    public let rowId: RowId
    public let captureHLC: HLC
    public let streamSource: UInt8        // bitmap field p06
    public let fingerprint: Fingerprint256
    public let lattice: LatticeAnchor
    public let payload: Data
    public init(rowId: RowId, captureHLC: HLC, streamSource: UInt8,
                fingerprint: Fingerprint256, lattice: LatticeAnchor, payload: Data)
}
// Typed per-source samples (each `Sendable`), e.g.:
public struct HealthKitSample: Sendable {
    public let quantityType: String       // "stepCount", "heartRate", …
    public let value: Double
    public let unit: String
    public let startDate: TimeInterval
    public let endDate: TimeInterval
    public let sourceDevice: String
    public init(quantityType: String, value: Double, unit: String, /* … */)
}
// CoreLocationSample / EventKitSample / ScreenTimeSample / SystemTelemetrySample — analogous.
// Concrete extractor structs, one per source, constructed with the hyperplane families:
public struct HealthKitExtractor {
    public init(hyperplanes: [HyperplaneFamily])
    public func extract(_ s: HealthKitSample, hlc: HLC, rowId: RowId) -> AmbientSampleRow
}
// CoreLocationExtractor / EventKitExtractor / ScreenTimeExtractor /
// SystemTelemetryExtractor — analogous (each init(hyperplanes:) + extract).
```

```rust
// substrate_ml::feature_extractors
pub enum StreamSourceFlag {   // explicit single-bit discriminants, as in Swift
    HealthKit = 0b0000_0001, CoreLocation = 0b0000_0010, EventKit = 0b0000_0100,
    ScreenTime = 0b0000_1000, SystemTelemetry = 0b0001_0000, LatticeLookup = 0b0010_0000,
}
pub struct AmbientSampleRow {
    pub row_id: u128, pub capture_hlc: HLC, pub stream_source: u8,
    pub fingerprint: Fingerprint256,
    pub lattice_udc: String,   // the UDC string, where Swift carries a LatticeAnchor
    pub payload: Vec<u8>,
}
pub struct HealthKitSample { /* quantity_type, value, unit, start_date: f64, end_date: f64, source_device */ }
// CoreLocationSample / EventKitSample / ScreenTimeSample / SystemTelemetrySample: same fields,
// snake_case; time fields are f64 epoch seconds; ScreenTime counts are i64; thermal_state is i32.
pub struct HealthKitExtractor<'a> { pub hyperplanes: &'a [HyperplaneFamily; 4] }
impl<'a> HealthKitExtractor<'a> {
    pub fn extract(&self, s: &HealthKitSample, hlc: HLC, row_id: u128) -> AmbientSampleRow;
}
// CoreLocationExtractor / EventKitExtractor / ScreenTimeExtractor /
// SystemTelemetryExtractor<'a>: same shape.
// Canonical key-sorted, length-prefixed payload encoding. Public in Rust; the
// Swift twin `encodePayload(_:)` is internal to the package.
pub fn encode_payload(kvs: &[(&str, &str)]) -> Vec<u8>;
```

### `FloatSimHash`

SPEC § 5.10.

```swift
public enum FloatSimHash {
    // Empty vector -> zero fingerprint.
    public static func project(vector: [Float], seed: UInt64) -> Fingerprint256
    // Batch form of `project`: one fingerprint per input, in input order. Element i
    // equals project(vector: vectors[i], seed: seed) bit for bit, for any mix of
    // dimensions. Empty `vectors` -> []. An empty inner vector -> zero fingerprint.
    // No precondition or panic beyond those of `project`.
    public static func projectBatch(vectors: [[Float]], seed: UInt64) -> [Fingerprint256]
    // The ±1 plane set `project` applies (a SubstrateTypes value); pure in (seed, dim).
    // Precondition: dim >= 0.
    public static func planes(seed: UInt64, dim: Int) -> FloatSimHashPlanes
}
```

```rust
// substrate_ml::float_simhash
pub fn project(vector: &[f32], seed: u64) -> Fingerprint256;
// Batch form of `project`; same contract as `FloatSimHash.projectBatch` above.
pub fn project_batch(vectors: &[&[f32]], seed: u64) -> Vec<Fingerprint256>;
pub fn planes(seed: u64, dim: usize) -> FloatSimHashPlanes;   // substrate_types::float_simhash_planes
```

Routing for the batch form (0 or 1 vector through `project`; two or more grouped
by dimension through the platform kernel's batch op) is specified in SPEC § 5.10.

### `RowLite`, `MomentSummary`

SPEC § 5.11.

`RowLite` is a lightweight (fingerprint, captureHLC) pair.
`MomentSummary.summarize` OR-reduces the fingerprints of rows passing
an `activeDuring` predicate and returns a single `Fingerprint256`.

```swift
public struct RowLite: Sendable, Hashable {
    public let fingerprint: Fingerprint256
    public let captureHLC: HLC
    public init(fingerprint: Fingerprint256, captureHLC: HLC)
}
public enum MomentSummary {
    public static func summarize(rows: [Row], window: TimeRange,
                                 activeDuring: (Row, TimeRange) -> Bool) -> Fingerprint256
    public static func summarize(rows: [RowLite], window: TimeRange,
                                 activeDuring: (RowLite, TimeRange) -> Bool) -> Fingerprint256
    public static func capturedDuring(_ row: RowLite, _ window: TimeRange) -> Bool
    public static func orReduce(_ fps: [Fingerprint256]) -> Fingerprint256
}
```

```rust
pub use substrate_types::time_range::TimeRange;
pub struct RowLite { pub fingerprint: Fingerprint256, pub capture_hlc: HLC }
pub struct MomentSummary;
impl MomentSummary {
    pub fn or_reduce(fps: &[Fingerprint256]) -> Fingerprint256;
    pub fn summarize<F: Fn(&RowLite, TimeRange) -> bool>(rows: &[RowLite], window: TimeRange,
                                                         active_during: F) -> Fingerprint256;
    pub fn captured_during(row: &RowLite, window: TimeRange) -> bool;
}
// No Rust overload over full Row values.
```

### `PartialStateRecall`

SPEC § 5.12.

Per-block match/differ scoring over the four 64-bit blocks: a row
scores high when it matches the anchor on `matchBlocks` and differs on
`differBlocks`.

```swift
public enum PartialStateRecall {
    public static func score(rowFingerprint: Fingerprint256, anchor: Fingerprint256,
                             matchBlocks: Set<Int>, differBlocks: Set<Int>) -> Double
    public static func topK(
        anchor: Fingerprint256,
        rows: [(rowId: UUID, fingerprint: Fingerprint256)],
        matchBlocks: Set<Int>, differBlocks: Set<Int>, k: Int
    ) -> [(rowId: UUID, score: Double)]
    public static func hammingBlocks(_ a: Fingerprint256, _ b: Fingerprint256, blocks: Set<Int>) -> Int
}
```

```rust
pub struct PartialStateRecall;
impl PartialStateRecall {
    // Block indices must be <= 3 (assert!). RowId = substrate_types::RowId.
    pub fn score(row_fingerprint: Fingerprint256, anchor: Fingerprint256,
                 match_blocks: &HashSet<u8>, differ_blocks: &HashSet<u8>) -> f64;
    pub fn top_k(anchor: Fingerprint256, rows: &[(RowId, Fingerprint256)],
                 match_blocks: &HashSet<u8>, differ_blocks: &HashSet<u8>, k: usize) -> Vec<(RowId, f64)>;
    pub fn hamming_blocks(a: Fingerprint256, b: Fingerprint256, blocks: &HashSet<u8>) -> u32;
}
```

### `PairingNonce`, `PairingRecord`, `PairingHandshake`

SPEC § 5.13.

```swift
public struct PairingNonce: Sendable, Equatable {
    public let bytes: [UInt8]   // 32 bytes
    public init(bytes: [UInt8])   // precondition: bytes.count == 32
    public func seedWith(estateA: UUID, estateB: UUID) -> UInt64
}
public struct PairingRecord: Sendable, Equatable {
    public let peerEstate: UUID
    public let federationCase: FederationCase
    // "H_shared_<case>_<short form>": lowercase hex of the peer UUID's first 4 bytes
    // (the first 8 characters of its lowercase UUID string).
    public let sharedFamilyKey: String
    public let pairedAt: HLC
    public var dissolvedAt: HLC?
    public var lastSyncAt: HLC
    public var isActive: Bool { get }      // dissolvedAt == nil
    public init(peerEstate: UUID, federationCase: FederationCase, sharedFamilyKey: String,
                pairedAt: HLC, dissolvedAt: HLC? = nil, lastSyncAt: HLC)
}
/// Top-level audit record emitted by a pairing or unpairing handshake.
/// Mirrors Rust top-level `PairingAuditPayload` (pairing.rs). peerEstate
/// is UUID in Swift; [u8; 16] in Rust — byte-equivalent representations.
public struct PairingAuditPayload: Sendable, Equatable {
    public let mutationKind: String          // "pair" | "unpair"
    public let peerEstate: UUID
    public let federationCase: FederationCase
    public let sharedFamilyHash: UInt64
    public let hlc: HLC
    public init(mutationKind: String, peerEstate: UUID, /* … */)
}
public enum PairingHandshake {
    public static func generateSharedFamily(nonce: PairingNonce, estateA: UUID, estateB: UUID,
                                            density: Double = 1.0) -> [HyperplaneFamily]
    public static func sharedFamilyKey(case federationCase: FederationCase, peerEstate: UUID) -> String
    public static func buildPairEvent(peerEstate: UUID, federationCase: FederationCase,
                                      families: [HyperplaneFamily], hlc: HLC) -> PairingAuditPayload
    public static func buildUnpairEvent(peerEstate: UUID, federationCase: FederationCase,
                                        families: [HyperplaneFamily], hlc: HLC) -> PairingAuditPayload
}
```

```rust
// Estate ids are raw 16-byte UUIDs ([u8; 16]) throughout this module.
pub struct PairingNonce { pub bytes: [u8; 32] }
impl PairingNonce {
    pub fn new(bytes: [u8; 32]) -> Self;
    pub fn seed_with(&self, estate_a: [u8; 16], estate_b: [u8; 16]) -> u64;
}
pub struct PairingRecord { pub peer_estate: [u8; 16], pub federation_case: FederationCase,
                           pub shared_family_key: String, pub paired_at: HLC,
                           pub dissolved_at: Option<HLC>, pub last_sync_at: HLC }
impl PairingRecord { pub fn is_active(&self) -> bool; }
pub struct PairingAuditPayload { pub mutation_kind: String, pub peer_estate: [u8; 16],
                                 pub federation_case: FederationCase, pub shared_family_hash: u64, pub hlc: HLC }
pub struct PairingHandshake;
impl PairingHandshake {
    pub fn generate_shared_family(nonce: &PairingNonce, estate_a: [u8; 16], estate_b: [u8; 16],
                                  density: f64) -> [HyperplaneFamily; 4];
    pub fn shared_family_key(federation_case: FederationCase, peer_estate: &[u8; 16]) -> String;
    pub fn build_pair_event(peer_estate: [u8; 16], federation_case: FederationCase,
                            families: &[HyperplaneFamily; 4], hlc: HLC) -> PairingAuditPayload;
    pub fn build_unpair_event(peer_estate: [u8; 16], federation_case: FederationCase,
                              families: &[HyperplaneFamily; 4], hlc: HLC) -> PairingAuditPayload;
}
// Neither port has a handshake validate function.
```

### `FederationCase`, `TierContribution`, `TierContributionFingerprint`

SPEC § 5.14.

```swift
public enum FederationCase: UInt32, Sendable {
    case household = 1
    case fleet     = 2
    case industry  = 3
}
public struct TierContribution: Sendable, Equatable {
    public let estateUUID: UUID
    public let federationCase: FederationCase
    public let rowCount: UInt32
    public let aggregate: Fingerprint256
    public let hlc: HLC
    public init(estateUUID: UUID, federationCase: FederationCase,
                rowCount: UInt32, aggregate: Fingerprint256, hlc: HLC)
}
public enum TierContributionFingerprint {
    // OR-reduces the shareable fingerprints through PortableKernel.
    public static func build(estateUUID: UUID, case federationCase: FederationCase,
                             shareableFingerprints: [Fingerprint256], hlc: HLC) -> TierContribution
    public static func encode(_ contrib: TierContribution) -> Data   // 64 bytes
    public static func decode(_ data: Data) -> TierContribution?
}
```

```rust
pub enum FederationCase { Household = 1, Fleet = 2, Industry = 3 }
impl FederationCase { pub fn raw(&self) -> u32; pub fn from_raw(v: u32) -> Option<Self>; }
pub struct TierContribution { pub estate_uuid: [u8; 16], pub federation_case: FederationCase,
                              pub row_count: u32, pub aggregate: Fingerprint256, pub hlc: HLC }
pub struct TierContributionFingerprint;
impl TierContributionFingerprint {
    pub fn build(estate_uuid: [u8; 16], federation_case: FederationCase,
                 shareable: &[Fingerprint256], hlc: HLC) -> TierContribution;
    pub fn encode(contrib: &TierContribution) -> [u8; 64];
    pub fn decode(bytes: &[u8]) -> Option<TierContribution>;
}
```

### `TargetTier`, `TierAscendingQuery`, `PeerResponse`

SPEC § 5.14.

```swift
public enum TargetTier: String, Sendable {
    case peer              = "peer"
    case fleetAggregate    = "fleet_aggregate"
    case industryAggregate = "industry_aggregate"
}
public struct TierAscendingQuery: Sendable {
    public let originatingEstate: UUID
    public let primitiveName: String
    public let primitiveInput: Data         // canonical-encoded primitive params
    public let targetTier: TargetTier
    public let privacyBudget: DPParameters
    public let queryHLC: HLC
    public init(originatingEstate: UUID, primitiveName: String, primitiveInput: Data,
                targetTier: TargetTier, privacyBudget: DPParameters, queryHLC: HLC)
}
public struct PeerResponse: Sendable {
    public let peerEstate: UUID
    public let contribution: RecallResult   // canonical recall vocabulary (SubstrateTypes)
    public let consumedEpsilon: Float64
    public let consumedDelta: Float64
}
public enum TierAscendingQueryProtocol {
    // Step 1: dispatch(primitiveName, primitiveInput) computes the exact local result.
    public static func computeLocal(query: TierAscendingQuery,
                                    dispatch: (String, Data) -> RecallResult) -> RecallResult
    // Step 4: Laplace noise of scale 1/epsilon on every score; CI = ±1.96 × scale.
    // The distance breakdown is zeroed so exact component distances do not cross the DP boundary.
    public static func applyDPToContribution(_ result: RecallResult, budget: DPParameters,
                                             rngSeed: UInt64) -> RecallResult
    // Step 5: union by row id, scores summed, sorted descending, widest peer CI kept.
    public static func combine(local: RecallResult, peers: [PeerResponse]) -> RecallResult
}
public struct PrivacyLedger: Sendable {
    public private(set) var entries: [UUID: (epsilon: Float64, delta: Float64)]
    public let dailyBudget: DPParameters
    public init(dailyBudget: DPParameters = DPParameters())
    public func remaining(peer: UUID) -> (epsilon: Float64, delta: Float64)
    public func canConsume(peer: UUID, query: DPParameters) -> Bool
    public mutating func consume(peer: UUID, query: DPParameters)
    public mutating func dailyReset()
}
```

```rust
pub enum TargetTier { Peer, FleetAggregate, IndustryAggregate }
pub struct TierAscendingQuery { pub originating_estate: [u8; 16], pub primitive_name: String,
                                pub primitive_input: Vec<u8>, pub target_tier: TargetTier,
                                pub privacy_budget: DPParameters, pub query_hlc: HLC }
pub struct PeerResponse { pub peer_estate: [u8; 16], pub contribution: RecallResult,
                          pub consumed_epsilon: f64, pub consumed_delta: f64 }
pub struct TierAscendingQueryProtocol;
impl TierAscendingQueryProtocol {
    pub fn compute_local(query: &TierAscendingQuery, /* … */) -> RecallResult;
    // As built, the Rust port has no compute_local: only the two functions below.
    // Returns a zeroed distance breakdown; exact component distances do not cross the DP boundary.
    pub fn apply_dp_to_contribution(result: &RecallResult, budget: &DPParameters,
                                    rng_seed: u64) -> RecallResult;
    pub fn combine(local: &RecallResult, peers: &[PeerResponse]) -> RecallResult;
}
pub struct PrivacyLedger { pub entries: HashMap<[u8; 16], (f64, f64)>, pub daily_budget: DPParameters }
impl PrivacyLedger {
    pub fn new(daily_budget: DPParameters) -> Self;
    pub fn remaining(&self, peer: [u8; 16]) -> (f64, f64);
    pub fn can_consume(&self, peer: [u8; 16], query: &DPParameters) -> bool;
    pub fn consume(&mut self, peer: [u8; 16], query: &DPParameters);
    pub fn daily_reset(&mut self);
}
```

### `ActionOutcomeKey`, `ActionOutcomeCell`, `ActionOutcomeMatrix`

SPEC § 5.15.

The matrix is keyed by `(actionKind, outcomeCategory)`: both 6-bit fields
(bitmaps o07/o08, each `< 64`). A cell counts successes against totals; the
empirical `successRate` and a 95 % `wilsonLowerBound` are derived. `topActions`
ranks by the Wilson lower bound (so under-observed cells don't float to the
top) and returns all four signals together, so callers rank and read from the
same values.

```swift
public struct ActionOutcomeKey: Hashable, Comparable, Sendable {
    public let actionKind: UInt8        // 6-bit field (bitmap o07), < 64
    public let outcomeCategory: UInt8   // 6-bit field (bitmap o08), < 64
    public init(actionKind: UInt8, outcomeCategory: UInt8)
    public var packed: UInt16           // (actionKind << 8) | outcomeCategory
}
public struct ActionOutcomeCell: Equatable, Sendable {
    public var successCount: UInt32
    public var totalCount: UInt32
    public var lastUpdateHLC: HLC
    public init(successCount: UInt32 = 0, totalCount: UInt32 = 0, lastUpdateHLC: HLC)
    public var successRate: Float32 { get }       // computed: successCount/totalCount; 0 when empty
    public var wilsonLowerBound: Float32 { get }  // computed: 95 % Wilson LB; always ≤ successRate
}
public struct ActionOutcomeMatrix: Sendable {
    public private(set) var cells: [ActionOutcomeKey: ActionOutcomeCell]
    public init()
    public mutating func observe(action: UInt8, outcome: UInt8, success: Bool, at hlc: HLC)
    public func successRate(action: UInt8, outcome: UInt8) -> Float32?
    public func observationCount(action: UInt8, outcome: UInt8) -> UInt32
    // Ranked by Wilson lower bound; ties broken by count desc, then action asc.
    public func topActions(forOutcome outcome: UInt8, k: Int, minObservations: UInt32 = 1)
        -> [(action: UInt8, rate: Float32, wilsonLowerBound: Float32, count: UInt32)]
    public var populatedCellCount: Int { get }
}
```

```rust
pub struct ActionOutcomeKey { pub action_kind: u8, pub outcome_category: u8 }  // each < 64
impl ActionOutcomeKey {
    pub fn new(action_kind: u8, outcome_category: u8) -> Self;   // panics when a field >= 64
    pub fn packed(&self) -> u16;
}
pub struct ActionOutcomeCell {
    pub success_count: u32,
    pub total_count: u32,
    pub last_update_hlc: HLC,
}
impl ActionOutcomeCell {
    pub fn new(last_update_hlc: HLC) -> Self;
    pub fn success_rate(&self) -> f32;
    pub fn wilson_lower_bound(&self) -> f32;
}
pub struct ActionOutcomeMatrix { pub cells: HashMap<ActionOutcomeKey, ActionOutcomeCell> }
impl ActionOutcomeMatrix {
    pub fn new() -> Self;
    pub fn observe(&mut self, action: u8, outcome: u8, success: bool, hlc: HLC);
    pub fn success_rate(&self, action: u8, outcome: u8) -> Option<f32>;
    pub fn observation_count(&self, action: u8, outcome: u8) -> u32;
    // Returns (action_kind, success_rate, wilson_lower_bound, total_count), Wilson-ranked.
    pub fn top_actions(&self, outcome: u8, k: usize, min_observations: u32) -> Vec<(u8, f32, f32, u32)>;
    pub fn populated_cell_count(&self) -> usize;
}
```

### `DPParameters`, `DPORReduction`

SPEC § 5.16.

```swift
public struct DPParameters: Sendable {
    public let epsilon: Float64
    public let delta: Float64
    public let kAnonymity: Int
    // Precondition: epsilon > 0, delta in [0, 1), kAnonymity >= 1.
    public init(epsilon: Float64 = 1.0, delta: Float64 = 1e-9, kAnonymity: Int = 3)
}
public enum DPORReduction {
    public static func reduce(fingerprints: [Fingerprint256],
                              params: DPParameters,
                              rngSeed: UInt64) -> Fingerprint256
}
```

```rust
pub struct DPParameters { pub epsilon: f64, pub delta: f64, pub k_anonymity: usize }
impl DPParameters { pub fn new(epsilon: f64, delta: f64, k_anonymity: usize) -> Self; }   // same asserts
impl Default for DPParameters { /* (1.0, 1e-9, 3) */ }
pub struct DPORReduction;
impl DPORReduction {
    pub fn reduce(fingerprints: &[Fingerprint256], params: &DPParameters, rng_seed: u64) -> Fingerprint256;
    // Public in Rust; the Swift twin `laplaceNoise(scale:rng:)` is internal.
    pub fn laplace_noise(scale: f64, rng: &mut SplitMix64) -> f64;
}
```

### `LLMCalibrationCurve`

SPEC § 5.17.

Bucketed reliability curve over (claimed-confidence, observed-outcome)
pairs. Lives in the Rust `calibration` module.

```swift
public struct LLMCalibrationCurve: Sendable {
    public static let binCount: Int        // 20
    public static let binWidth: Float32    // 0.05
    public private(set) var bins: [(predicted: UInt32, hit: UInt32)]
    public private(set) var sampleCount: UInt64
    public init()
    public mutating func observe(claimedConfidence: Float32, actualOutcome: Bool)
    public func actualRate(in bucket: Int) -> Float32?
    public static func midpoint(of bucket: Int) -> Float32
    public func expectedCalibrationError() -> Float32
    public func brierScore() -> Float32
    public mutating func decay(factor: Float32)
}
```

```rust
// In substrate_ml::calibration
pub struct LLMCalibrationCurve { pub bins: Vec<(u32, u32)>, pub sample_count: u64 }
impl LLMCalibrationCurve {
    pub const BIN_COUNT: usize;   // 20
    pub const BIN_WIDTH: f32;     // 0.05
    pub fn new() -> Self;
    pub fn midpoint(bucket: usize) -> f32;
    pub fn observe(&mut self, claimed_confidence: f32, actual_outcome: bool);
    pub fn actual_rate(&self, bucket: usize) -> Option<f32>;
    pub fn expected_calibration_error(&self) -> f32;
    pub fn brier_score(&self) -> f32;
    pub fn decay(&mut self, factor: f32);
}
```

### `InformationTheory`

SPEC § 5.18.

```swift
public enum InformationTheory {
    public static func entropy(_ p: [Float32]) -> Float32
    public static func mutualInformation(joint: [[Float32]]) -> Float32
    public static func klDivergence(_ p: [Float32], _ q: [Float32]) -> Float32
    public static func crossEntropy(_ p: [Float32], _ q: [Float32]) -> Float32
    public static func jensenShannon(_ p: [Float32], _ q: [Float32]) -> Float32
    public static func normalizedMutualInformation(joint: [[Float32]]) -> Float32
}
```

```rust
// substrate_ml::info_theory: associated functions on a unit struct, not free functions.
pub struct InformationTheory;
impl InformationTheory {
    pub fn entropy(p: &[f32]) -> f32;
    pub fn mutual_information(joint: &[Vec<f32>]) -> f32;
    pub fn kl_divergence(p: &[f32], q: &[f32]) -> f32;
    pub fn cross_entropy(p: &[f32], q: &[f32]) -> f32;
    pub fn jensen_shannon(p: &[f32], q: &[f32]) -> f32;
    pub fn normalized_mutual_information(joint: &[Vec<f32>]) -> f32;
}
```

### `WindowLevel`, `TemporalWindow`, `TemporalCompression`

SPEC § 5.19.

```swift
public enum WindowLevel: Int, Comparable, Sendable {
    case hour = 0, day = 1, week = 2, month = 3, quarter = 4, year = 5
    public var nextCoarser: WindowLevel? { get }   // nil for .year
    public var approxSeconds: Int64 { get }        // 3600 … 31_536_000
}
public struct TemporalWindow: Equatable, Sendable {
    public let startHLC: HLC
    public let endHLC: HLC
    public let level: WindowLevel
    public var fingerprint: Fingerprint256
    public var rowCount: UInt32
    public init(startHLC: HLC, endHLC: HLC, level: WindowLevel, /* … */)
    public static func empty(level: WindowLevel) -> TemporalWindow
}
public enum TemporalCompression {
    public static func compress(rows: [Fingerprint256], startHLC: HLC, endHLC: HLC,
                                level: WindowLevel) -> TemporalWindow
    public static func rollup(windows: [TemporalWindow], to targetLevel: WindowLevel) -> TemporalWindow
    public static func cascadeRollup(hourWindows: [TemporalWindow],
                                     upTo finalLevel: WindowLevel) -> [WindowLevel: [TemporalWindow]]
}
```

```rust
pub enum WindowLevel { Hour, Day, Week, Month, Quarter, Year }
impl WindowLevel { pub fn next_coarser(self) -> Option<WindowLevel>; pub fn approx_seconds(self) -> i64; }
pub struct TemporalWindow { pub start_hlc: HLC, pub end_hlc: HLC, pub level: WindowLevel,
                            pub fingerprint: Fingerprint256, pub row_count: u32 }
impl TemporalWindow { pub fn empty(level: WindowLevel) -> Self; }
pub struct TemporalCompression;
impl TemporalCompression {
    pub fn compress(rows: &[Fingerprint256], start_hlc: HLC, end_hlc: HLC, level: WindowLevel) -> TemporalWindow;
    pub fn rollup(windows: &[TemporalWindow], target_level: WindowLevel) -> TemporalWindow;
    // Takes the hour windows by value.
    pub fn cascade_rollup(hour_windows: Vec<TemporalWindow>, final_level: WindowLevel)
        -> HashMap<WindowLevel, Vec<TemporalWindow>>;
}
```

### `AnomalyDetection`, `CommunityDetection`, `Calibration`

SPEC § 5.26 (AnomalyDetection behavioral contract); see also § 8 (VizGraph telemetry).

```swift
public enum AnomalyDetection {
    /// Classic z-score: (value − mean) / stddev. Returns 0 when stddev is zero.
    @inlinable
    public static func zScore(value: Float32, mean: Float32, stddev: Float32) -> Float32

    /// Rolling-window z-score using the supplied window as the baseline distribution.
    /// Empty window returns 0.
    /// Emits `VizGraphSignals.anomalyFlag` (abs z-score, method: "z_score", estate, window_size)
    /// when monitoring is enabled; off-path cost is a single atomic-bool load.
    public static func rollingZScore(window: [Float32], current: Float32,
                                     estate: String = "", ts: Double = 0) -> Float32

    /// Modified z-score: 0.6745 × (value − median) / MAD. Returns 0 when MAD is zero.
    /// The 0.6745 constant makes the score consistent with the normal-distribution z-score.
    public static func modifiedZScore(value: Float32, median: Float32, mad: Float32) -> Float32

    /// Rolling modified z-score. Computes median and MAD from sorted copies of the
    /// window; the caller's window is not modified.
    /// Empty window returns 0.
    /// Emits `VizGraphSignals.anomalyFlag` (abs modified z-score, method: "modified_z_score",
    /// estate, window_size) when monitoring is enabled; off-path cost is a single atomic-bool load.
    public static func rollingModifiedZScore(window: [Float32], current: Float32,
                                              estate: String = "", ts: Double = 0) -> Float32

    /// Returns true when |zScore| >= threshold.
    /// Default threshold 3.0 yields ~0.27% false positive rate under a normal distribution.
    @inlinable
    public static func isAnomalous(zScore: Float32, threshold: Float32 = 3.0) -> Bool
}

public enum CommunityDetection {
    public typealias Adjacency = [[(neighbor: Int, weight: Double)]]

    /// Louvain phase 1 (local-move) — the per-level engine.
    /// As built: `estate` and `ts` have no default
    /// (CommunityDetection.swift:105-106); callers pass "" and 0 when unmonitored.
    public static func detect(adjacency: Adjacency,
                              maxPasses: Int = 10,
                              estate: String = "",
                              ts: Double = 0) -> [Int]

    /// Full Louvain: phase 1 + phase-2 aggregation loop, with a
    /// Reichardt–Bornholdt resolution parameter (1.0 = classical).
    /// Emits exactly one community.assignment signal for the final
    /// partition; per-level cores are non-emitting.
    /// As built: `estate` and `ts` have no default (CommunityDetection.swift:161-162).
    public static func detectFull(adjacency: Adjacency,
                                  maxLevels: Int = 10,
                                  maxPasses: Int = 10,
                                  resolution: Double = 1.0,
                                  estate: String = "",
                                  ts: Double = 0) -> [Int]

    /// Renumber labels 0..K-1 in order of first appearance.
    public static func canonicalize(_ labels: [Int]) -> [Int]
}

public struct LLMCalibrationCurve { /* … see § 5.17 */ }
```

```rust
pub struct AnomalyDetection;
impl AnomalyDetection {
    /// Classic z-score. Returns 0 when stddev is zero.
    pub fn z_score(value: f32, mean: f32, stddev: f32) -> f32;
    /// Rolling-window z-score. Empty window returns 0.
    /// Emits VizGraphSignals::ANOMALY_FLAG (abs z-score, method: "z_score") when monitoring is enabled.
    pub fn rolling_z_score(window: &[f32], current: f32, estate: &str, ts: f64) -> f32;
    /// Modified z-score using MAD. Returns 0 when MAD is zero.
    pub fn modified_z_score(value: f32, median: f32, mad: f32) -> f32;
    /// Rolling modified z-score. Computes median and MAD from sorted copies of the
    /// window; the caller's slice is not modified.
    /// Emits VizGraphSignals::ANOMALY_FLAG (abs modified z-score, method: "modified_z_score")
    /// when monitoring is enabled.
    pub fn rolling_modified_z_score(window: &[f32], current: f32, estate: &str, ts: f64) -> f32;
    /// No default threshold in Rust; caller must supply explicitly (Swift default: 3.0).
    pub fn is_anomalous(z_score: f32, threshold: f32) -> bool;
}

pub mod community_detection {
    pub struct CommunityDetection;
    impl CommunityDetection {
        /// Louvain phase 1 (local-move) — the per-level engine.
        pub fn detect(adjacency: &[Vec<(usize, f64)>], max_passes: usize,
                      estate: &str, ts: f64) -> Vec<usize>;

        /// Full Louvain: phase 1 + phase-2 aggregation loop, with a
        /// Reichardt–Bornholdt resolution parameter (1.0 = classical).
        pub fn detect_full(adjacency: &[Vec<(usize, f64)>],
                           max_levels: usize, max_passes: usize,
                           resolution: f64,
                           estate: &str, ts: f64) -> Vec<usize>;

        /// Renumber labels 0..K-1 in order of first appearance.
        pub fn canonicalize(labels: &[usize]) -> Vec<usize>;
    }
}

pub mod calibration { /* … */ }
```

### `Item`, `AssociationRule`, `MiningThresholds`, `mineAssociationRules`

SPEC § 5.20.

```swift
public struct Item: Hashable, Comparable, Sendable, Codable {
    public let field: UInt8
    public let value: UInt8
    public init(field: UInt8, value: UInt8)
    public var packed: UInt16      // (field << 8) | value; ordering basis
    public static func < (a: Item, b: Item) -> Bool
}

public struct AssociationRule: Equatable, Sendable, Codable {
    public let antecedent: Item
    public let consequent: Item
    public let support: Double
    public let confidence: Double
    public let lift: Double
    public let conviction: Double    // +infinity when confidence == 1.0
    public let leverage: Double
    public init(antecedent:consequent:support:confidence:lift:conviction:leverage:)
}

public struct MiningThresholds: Equatable, Sendable, Codable {
    public let minSupport: Double
    public let minConfidence: Double
    public init(minSupport: Double, minConfidence: Double)
}

/// Mines pairwise rules. Free function (no namespace wrapper).
public func mineAssociationRules(
    matrix: MatrixO,
    activeRowCount: Int64,
    thresholds: MiningThresholds
) -> [AssociationRule]
```

```rust
// In substrate_ml::association_rule_mining
pub struct Item { pub field: u8, pub value: u8 }
impl Item { pub fn new(field: u8, value: u8) -> Self; pub fn packed(&self) -> u16; }

pub struct AssociationRule {
    pub antecedent: Item, pub consequent: Item,
    pub support: f64, pub confidence: f64, pub lift: f64,
    pub conviction: f64, pub leverage: f64,
}

pub struct MiningThresholds { pub min_support: f64, pub min_confidence: f64 }
impl MiningThresholds { pub fn new(min_support: f64, min_confidence: f64) -> Self; }

pub fn mine_association_rules(
    matrix: &MatrixO,
    active_row_count: i64,
    thresholds: MiningThresholds,
) -> Vec<AssociationRule>
```

### `RowAuditValue`, `RowAuditEntry`, `RowAttributeView`

SPEC § 5.20a.

```swift
public enum RowAuditValue: Sendable, Equatable {
    case bitmap(UInt64)
    case integer(Int64)
    case null
}

/// One audit event, SubstrateML-native. GeniusLocusKit converts
/// `UnifiedAuditEntry` to this at the kit boundary.
public struct RowAuditEntry: Sendable, Equatable {
    public let rowID: UUID
    public let tier: String
    public let fieldPath: String
    public let hlc: HLC
    public let value: RowAuditValue
    public init(rowID: UUID, tier: String, fieldPath: String, hlc: HLC, value: RowAuditValue)
}

/// Row-replay shape: one (tier, rowID) pair, categorical attributes extracted.
public struct RowAttributeView: Sendable, Equatable, Hashable {
    public let rowID: UUID
    public let tier: String
    /// Sorted [(field: UInt8, value: UInt8)] attribute list. Bitmap fields
    /// expand to one item per set bit (value = bit position). Integer fields
    /// use low byte as value.
    public let attributes: [(field: UInt8, value: UInt8)]
    public init(rowID: UUID, tier: String, attributes: [(field: UInt8, value: UInt8)])

    /// Factory: convert audit entries to row-replay shapes.
    /// Builds a vocabulary (sorted fieldPaths, capped at 64), groups by
    /// (tier, rowID), deduplicates by latest HLC, extracts attributes.
    /// Output sorted by (tier, rowID.uuidString).
    public static func from(auditEntries: [RowAuditEntry]) -> [RowAttributeView]
}
```

```rust
// substrate_ml::row_attribute_view
pub enum RowAuditValue { Bitmap(u64), Integer(i64), Null }
pub struct RowAuditEntry { pub row_id: u128, pub tier: String, pub field_path: String,
                           pub hlc: HLC, pub value: RowAuditValue }
impl RowAuditEntry {
    pub fn new(row_id: u128, tier: impl Into<String>, field_path: impl Into<String>,
               hlc: HLC, value: RowAuditValue) -> Self;
}
pub struct RowAttributeView { pub row_id: u128, pub tier: String, pub attributes: Vec<(u8, u8)> }
impl RowAttributeView {
    pub fn new(row_id: u128, tier: impl Into<String>, attributes: Vec<(u8, u8)>) -> Self;
    // Same algorithm and the same (tier, row id UUID string) sort as Swift.
    pub fn from(audit_entries: &[RowAuditEntry]) -> Vec<RowAttributeView>;
}
```

### `AprioriThresholds`, `AprioriRule`, `AprioriMining`, `mineAprioriRules`

SPEC § 5.20b.

```swift
public struct AprioriThresholds: Equatable, Sendable, Codable {
    public let minSupport: Double
    public let minConfidence: Double
    public let minLift: Double
    public let maxK: Int              // minimum effective value: 2
    public init(minSupport: Double, minConfidence: Double,
                minLift: Double = 1.0, maxK: Int = 3)
}

public struct AprioriRule: Equatable, Sendable, Codable {
    public let antecedent: [Item]     // sorted ascending on packed key
    public let consequent: Item
    public let support: Double
    public let confidence: Double
    public let lift: Double
    public let conviction: Double     // +infinity when confidence == 1.0
    public let leverage: Double
    public let evidenceCount: Int     // raw row count: rows containing antecedent ∪ consequent
    public init(antecedent: [Item], consequent: Item, support: Double, confidence: Double,
                lift: Double, conviction: Double, leverage: Double, evidenceCount: Int)
}

public enum AprioriMining {
    /// Pure engine. Rows come from RowAttributeView.attributes.
    /// Output is a total order: sorted by lift ↓, confidence ↓,
    /// evidenceCount ↓, then lexicographic (antecedent packed keys ↑,
    /// consequent packed key ↑). Equal-metric ties resolve
    /// deterministically rather than by dictionary hash order, so
    /// Swift and Rust produce bit-identical output.
    public static func mine(
        rows: [RowAttributeView],
        thresholds: AprioriThresholds
    ) -> [AprioriRule]
}

/// Free function: thin wrapper around `AprioriMining.mine`.
public func mineAprioriRules(
    rows: [RowAttributeView],
    thresholds: AprioriThresholds
) -> [AprioriRule]
```

```rust
// In substrate_ml::apriori_mining  (re-uses association_rule_mining::Item)
pub struct AprioriThresholds { pub min_support: f64, pub min_confidence: f64,
                               pub min_lift: f64, pub max_k: usize }
impl AprioriThresholds { pub fn new(min_support, min_confidence, min_lift, max_k) -> Self; }

pub struct AprioriRule { pub antecedent: Vec<Item>, pub consequent: Item,
    pub support: f64, pub confidence: f64, pub lift: f64,
    pub conviction: f64, pub leverage: f64, pub evidence_count: usize }

pub fn mine_apriori_rules(rows: &[Vec<Item>], thresholds: &AprioriThresholds) -> Vec<AprioriRule>
```

### `FormalAttribute`, `FormalConcept`, `FormalContext`, `BoundedConceptMiner`, `StabilityEstimator`, `SeedMode`, `CoverDelta`, `ConceptCoverDeltas`

SPEC § 5.21.

```swift
public struct FormalAttribute: Hashable, Codable, Sendable, Comparable {
    public let namespace: String
    public let key: String
    public let value: String
    public init(namespace: String, key: String, value: String)
    public static func < (lhs: FormalAttribute, rhs: FormalAttribute) -> Bool
}

public struct FormalConcept: Hashable, Codable, Sendable {
    public let extent: [FormalContext.RowID]   // sorted ascending
    public let intent: [FormalAttribute]        // sorted ascending
    public let support: Int
    public let stability: Double?              // nil when stabilityBudget == 0 (default)
    public init(extent: [FormalContext.RowID], intent: [FormalAttribute], support: Int,
                stability: Double? = nil)
}

public enum SeedMode: Hashable, Codable, Sendable {
    case single  // v1 default — frequent single attributes only
    case multi   // additionally seeds from frequent 2-attribute pairs
}

public struct CoverDelta: Hashable, Codable, Sendable {
    public let lowerIntent: Set<FormalAttribute>
    public let addedAttributes: Set<FormalAttribute>
    public init(lowerIntent: Set<FormalAttribute>, addedAttributes: Set<FormalAttribute>)
}

public struct ConceptCoverDeltas: Sendable {
    public let coverDeltas: [CoverDelta]
    public init(coverDeltas: [CoverDelta])
    /// Cover-delta set over an emitted concept set — structural lens over
    /// the concept order. Not universally sound. See SPEC § 5.21.
    public static func covering(concepts: [FormalConcept]) -> ConceptCoverDeltas
}

public struct FormalContext: Sendable {
    public typealias RowID = UInt32
    public let attributes: [FormalAttribute]
    public let rowCount: Int
    public init(rows: [[FormalAttribute]])
    /// Build a context from RowAttributeView row data. Each (field, value)
    /// pair maps to FormalAttribute(namespace:"row", key:String(field),
    /// value:String(value)).
    public static func from(rowAttributeViews: [RowAttributeView]) -> FormalContext
    public func extent(of intent: [FormalAttribute]) -> [RowID]
    public func intent(of extent: [RowID]) -> [FormalAttribute]
    public func closure(of intent: [FormalAttribute]) -> [FormalAttribute]
}

public struct BoundedConceptMiner: Sendable {
    public let minSupport: Int
    public let maxIntentSize: Int
    public let maxConcepts: Int
    public let seedMode: SeedMode         // default .single
    public let maxSeeds: Int              // default Int.max; caps pair-seed pass
    public let stabilityBudget: Int       // default 0 — no stability estimation
    public let stabilitySeed: UInt64      // default 0xCAFEBABEDEADBEEF
    public init(minSupport: Int, maxIntentSize: Int, maxConcepts: Int,
                seedMode: SeedMode = .single, maxSeeds: Int = Int.max,
                stabilityBudget: Int = 0,
                stabilitySeed: UInt64 = 0xCAFEBABEDEADBEEF)
    public func mine(context: FormalContext) -> [FormalConcept]
}

/// Sampled Kuznetsov stability estimator. Bernoulli(p=0.5) sampling
/// over a concept's extent; hit when intent(subset) == concept.intent.
/// Per-concept seed: globalSeed XOR fnv64(canonicalKey(concept)).
/// Returns 0.0 when budget == 0 or extent is empty. See SPEC § 5.21.
public enum StabilityEstimator {
    public static func estimate(
        concept: FormalConcept, context: FormalContext,
        budget: Int, seed: UInt64
    ) -> Double
}

/// One sound logical implication from the D-G canonical basis.
/// `conclusion = closure_context(premise) \ premise`.
/// `premise` and `conclusion` are disjoint. See SPEC § 5.21 (FormalConceptAnalysis).
public struct Implication: Hashable, Codable, Sendable {
    public let premise: Set<FormalAttribute>
    public let conclusion: Set<FormalAttribute>
    public init(premise: Set<FormalAttribute>, conclusion: Set<FormalAttribute>)
}

/// Bounded Duquenne–Guigues canonical basis over a `FormalContext`.
/// Every emitted implication is sound. `isTruncated` is true when
/// `maxImplications` terminated enumeration early. See SPEC § 5.21 (FormalConceptAnalysis).
public struct ConceptImplications: Sendable {
    public let implications: [Implication]  // sorted: premise-size asc, lex premise, lex conclusion
    public let isTruncated: Bool
    public init(implications: [Implication], isTruncated: Bool)
    /// Compute the bounded D-G canonical basis for `context`.
    /// `over:` accepts the pre-mined concepts (may be empty).
    /// `maxImplications`: hard cap; set to `Int.max` for uncapped.
    /// `maxPremiseSize`: size filter; does not set `isTruncated`.
    public static func conceptImplications(
        over concepts: [FormalConcept],
        context: FormalContext,
        maxImplications: Int,
        maxPremiseSize: Int
    ) -> ConceptImplications
}
```

```rust
// In substrate_ml::formal_concept_analysis
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FormalAttribute { pub namespace: String, pub key: String, pub value: String }
impl FormalAttribute { pub fn new(namespace: &str, key: &str, value: &str) -> Self; }

pub type RowId = u32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeedMode { Single, Multi }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoverDelta {
    pub lower_intent: Vec<FormalAttribute>,     // sorted
    pub added_attributes: Vec<FormalAttribute>, // sorted, non-empty
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConceptCoverDeltas {
    pub cover_deltas: Vec<CoverDelta>,
}
impl ConceptCoverDeltas {
    pub fn covering(concepts: &[FormalConcept]) -> ConceptCoverDeltas;
}

// In substrate_ml::concept_implications
/// One sound logical implication from the D-G canonical basis.
/// `conclusion = closure_context(premise) \ premise`. See SPEC § 5.21 (FormalConceptAnalysis).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Implication {
    pub premise: Vec<FormalAttribute>,    // sorted ascending
    pub conclusion: Vec<FormalAttribute>, // sorted ascending
}

/// Bounded Duquenne–Guigues canonical basis over a `FormalContext`.
/// Every emitted implication is sound. `is_truncated` is true when
/// `max_implications` terminated enumeration early. See SPEC § 5.21 (FormalConceptAnalysis).
#[derive(Debug, Clone, PartialEq)]
pub struct ConceptImplications {
    pub implications: Vec<Implication>, // sorted: premise-size asc, lex premise, lex conclusion
    pub is_truncated: bool,
}
impl ConceptImplications {
    /// Compute the bounded D-G canonical basis for `context`.
    /// `max_implications`: hard cap; set to `usize::MAX` for uncapped.
    /// `max_premise_size`: size filter; does not set `is_truncated`.
    pub fn compute(
        context: &FormalContext,
        max_implications: usize,
        max_premise_size: usize,
    ) -> ConceptImplications;
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormalConcept {
    pub extent: Vec<RowId>,
    pub intent: Vec<FormalAttribute>,
    pub support: usize,
    pub stability: Option<f64>,   // None when stability_budget == 0 (default)
}

pub struct FormalContext { /* internal */ }
impl FormalContext {
    pub fn new(rows: &[Vec<FormalAttribute>]) -> Self;
    /// Build from (field, value) pair rows — mirrors Swift from(rowAttributeViews:).
    pub fn from_row_attribute_views(views: &[Vec<(u8, u8)>]) -> Self;
    pub fn attributes(&self) -> &[FormalAttribute];
    pub fn row_count(&self) -> usize;
    pub fn extent(&self, intent: &[FormalAttribute]) -> Vec<RowId>;
    pub fn intent(&self, extent: &[RowId]) -> Vec<FormalAttribute>;
    pub fn closure(&self, intent: &[FormalAttribute]) -> Vec<FormalAttribute>;
}

pub struct BoundedConceptMiner {
    pub min_support: usize,
    pub max_intent_size: usize,
    pub max_concepts: usize,
    pub seed_mode: SeedMode,        // default Single
    pub max_seeds: usize,           // default usize::MAX
    pub stability_budget: usize,    // default 0 — no stability estimation
    pub stability_seed: u64,        // default 0xCAFE_BABE_DEAD_BEEF
}
impl BoundedConceptMiner {
    pub fn new(min_support: usize, max_intent_size: usize, max_concepts: usize) -> Self;
    pub fn new_with_seed_mode(min_support: usize, max_intent_size: usize,
        max_concepts: usize, seed_mode: SeedMode, max_seeds: usize) -> Self;
    pub fn mine(&self, context: &FormalContext) -> Vec<FormalConcept>;
}

/// Sampled Kuznetsov stability estimator. Mirrors Swift StabilityEstimator.
/// Per-concept seed: seed XOR fnv::hash64(canonical_key(concept)).
pub struct StabilityEstimator;
impl StabilityEstimator {
    pub fn estimate(
        concept: &FormalConcept, context: &FormalContext,
        budget: usize, seed: u64
    ) -> f64;
}
```

### `TemporalFieldCoord`, `TemporalAuditEntry`, `TemporalCausalityKey`, `TemporalCausalityFold`

SPEC § 5.22. The temporal-causality fold scans capture/expunge audit
entries within a sliding window and emits directional, lag-bucketed
(source → target) coordinate-pair deltas for the T matrix.

```swift
public struct TemporalFieldCoord: Hashable, Sendable, Codable {
    public let fieldPath: String
    public let valueRepr: String           // e.g. "bitmap:42", "string:x", "integer:-1"
    public init(fieldPath: String, valueRepr: String)
}
public struct TemporalAuditEntry: Sendable {
    public let hlc: HLC
    public let fieldCoords: [TemporalFieldCoord]
    public init(hlc: HLC, fieldCoords: [TemporalFieldCoord])
}
public struct TemporalCausalityKey: Hashable, Sendable, Codable {
    public let source: TemporalFieldCoord
    public let target: TemporalFieldCoord
    public let lagBucket: Int              // one of {1, 2, 4, 8, 16, 32, 64, 128} minutes
    public init(source: TemporalFieldCoord, target: TemporalFieldCoord, lagBucket: Int)
}
/// Named result of a fold pass. Mirrors Rust `FoldResult`.
public struct FoldResult: Sendable {
    public let deltas: [(TemporalCausalityKey, Int64)]
    public let newWatermark: HLC
    // Decayed projection: per key, the sum of exp(-age·ln2/τ) with age from the
    // pair's newer entry to decayNowMs (clamped at 0). Empty without a decay clock.
    public let weightedDeltas: [TemporalCausalityKey: Double]
    public init(deltas: [(TemporalCausalityKey, Int64)], newWatermark: HLC,
                weightedDeltas: [TemporalCausalityKey: Double] = [:])
}
public enum TemporalCausalityFold {
    public static let lagBuckets: [Int]          // [1, 2, 4, 8, 16, 32, 64, 128] — log-spaced bucket boundaries (minutes)
    public static let defaultWindowMinutes: Int  // 256 — window cap for T (cookbook §6.4)
    public static let maxWindowOccupancy: Int    // 512 — pairing-buffer occupancy cap; bounds fold to O(n × cap)
    public static func lagBucket(forMinutes minutes: Int) -> Int
    public static func fold(
        entries: [TemporalAuditEntry],
        windowMinutes: Int = defaultWindowMinutes,
        startWatermark: HLC,
        decayNowMs: Int64? = nil,
        decayHalfLifeSeconds: Double = DecayHalfLives.temporalCausalitySeconds
    ) -> FoldResult
}
```

```rust
pub struct TemporalFieldCoord { pub field_path: String, pub value_repr: String }
impl TemporalFieldCoord { pub fn new(field_path: impl Into<String>, value_repr: impl Into<String>) -> Self; }
pub struct TemporalAuditEntry { pub hlc: HLC, pub field_coords: Vec<TemporalFieldCoord> }
impl TemporalAuditEntry { pub fn new(hlc: HLC, field_coords: Vec<TemporalFieldCoord>) -> Self; }
pub struct TemporalCausalityKey { pub source: TemporalFieldCoord, pub target: TemporalFieldCoord, pub lag_bucket: i32 }
impl TemporalCausalityKey { pub fn new(source: TemporalFieldCoord, target: TemporalFieldCoord, lag_bucket: i32) -> Self; }
/// Named result struct; Swift mirrors as `public struct FoldResult`.
pub struct FoldResult { pub deltas: Vec<(TemporalCausalityKey, i64)>, pub new_watermark: HLC,
                        pub weighted_deltas: HashMap<TemporalCausalityKey, f64> }
// Module-level items:
pub const LAG_BUCKETS: [i32; 8];             // [1, 2, 4, 8, 16, 32, 64, 128]
pub const DEFAULT_WINDOW_MINUTES: i32;       // 256
pub const MAX_WINDOW_OCCUPANCY: usize;       // 512
pub fn lag_bucket(minutes: i32) -> i32;
pub fn fold(entries: &[TemporalAuditEntry], window_minutes: i32, start_watermark: HLC) -> FoldResult;
// fold plus the decayed projection; mirrors the Swift decayNowMs / decayHalfLifeSeconds parameters.
pub fn fold_with_decay(entries: &[TemporalAuditEntry], window_minutes: i32, start_watermark: HLC,
                       decay_now_ms: Option<i64>, decay_half_life_seconds: f64) -> FoldResult;
pub struct TemporalCausalityFold;
impl TemporalCausalityFold {
    pub const LAG_BUCKETS: [i32; 8];         // re-exports the module const
    pub const DEFAULT_WINDOW_MINUTES: i32;   // re-exports the module const
    // MAX_WINDOW_OCCUPANCY is module-level only, not re-exported on the impl.
    pub fn lag_bucket(minutes: i32) -> i32;
    pub fn fold(entries: &[TemporalAuditEntry], window_minutes: i32, start_watermark: HLC) -> FoldResult;
}
```

### `SVDResult`, `JacobiSVD`

SPEC § 5.23.

One-sided cyclic Jacobi SVD for real matrices (m × n, m ≥ n). Bit-identical
output in Swift and Rust is guaranteed by a fixed sweep count, a fixed
round-robin tournament column-pair order (column-disjoint within each round,
enabling parallel sweeps), identical scalar Float32 arithmetic, and a
canonical sign convention (force the largest-magnitude component of each left
singular vector positive). Consumed by CorpusKit's `LsaProvider` for LSA
distributional embeddings. Default sweep count: 30 (pinned in both ports).

```swift
/// Result of a JacobiSVD decomposition: A ≈ U · diag(singularValues) · Vᵀ.
public struct SVDResult: Sendable {
    public let U: [[Float]]             // m × rank, row-major left singular vectors
    public let singularValues: [Float]  // rank values in non-increasing order (≥ 0)
    public let Vt: [[Float]]            // rank × n, row-major right singular vectors
    public let rank: Int                // requested truncation rank k
    public init(U: [[Float]], singularValues: [Float], Vt: [[Float]], rank: Int)
}
public enum JacobiSVD {
    // Preconditions: A non-empty, rectangular, m ≥ n, rank ≥ 1, sweeps ≥ 0.
    // rank is clamped to min(m, n). Violations trigger precondition (process-terminating).
    public static func decompose(A: [[Float]], rank: Int, sweeps: Int = 30) -> SVDResult
    // Cooperative cancellation (see "Security repair contract" below).
    public static func decompose(A: [[Float]], rank: Int, sweeps: Int = 30,
                                 shouldCancel: () -> Bool) throws -> SVDResult
    // Round-robin tournament schedule for n columns. Each round contains
    // column-disjoint (p, q) pairs so a full sweep covers every unordered
    // pair exactly once. Pairs within a round are sorted (p < q) for
    // determinism. Pure integer function of n — no floats, no drift.
    public static func tournamentRounds(_ n: Int) -> [[(p: Int, q: Int)]]
}
public struct JacobiSVDCancelled: Error, Sendable { public init() }
```

```rust
// substrate_ml::svd
pub struct SvdResult {
    pub u: Vec<Vec<f32>>,             // m × rank, row-major
    pub singular_values: Vec<f32>,    // non-increasing, all ≥ 0
    pub vt: Vec<Vec<f32>>,            // rank × n, row-major
    pub rank: usize,
}
pub struct JacobiSvd;
impl JacobiSvd {
    // Preconditions same as Swift; violations panic.
    pub fn decompose(a: &[Vec<f32>], rank: usize, sweeps: usize) -> SvdResult;
    pub fn decompose_cancellable(a: &[Vec<f32>], rank: usize, sweeps: usize,
                                 should_cancel: impl FnMut() -> bool)
        -> Result<SvdResult, JacobiSvdCancelled>;
    pub fn tournament_rounds(n: usize) -> Vec<Vec<(usize, usize)>>;
}
pub struct JacobiSvdCancelled;
```

### `DistillationFeatureType`, `TypedDecayWeighting`

SPEC § 5.24.

Feature type classification and type-specific exponential decay weighting for
the distillation pipeline. `DistillationFeatureType` carries the canonical
type tag (`ENT`, `REL`, `TMP`, `NUM`) and its associated λ. Higher λ means
faster staleness: NUM (version numbers) decays fastest; ENT (domain concepts)
persists longest.

```swift
public enum DistillationFeatureType: String, Sendable, Codable, CaseIterable {
    case entity    = "ENT"   // λ = 0.1
    case relation  = "REL"   // λ = 0.2
    case temporal  = "TMP"   // λ = 0.5
    case numerical = "NUM"   // λ = 0.8
    public var decayLambda: Float32 { get }
}
public enum TypedDecayWeighting {
    // w = exp(-λ × max(0, ageInUnits)). Returns 1.0 at age 0.
    public static func weight(featureType: DistillationFeatureType, ageInUnits: Float32) -> Float32
    // Weighted document frequency per SPEC § 5.24.1.
    // Returns 0 when allMemoryTimestamps is empty.
    public static func weightedDocFrequency(
        featureType: DistillationFeatureType,
        presenceTimestamps: [Date],
        allMemoryTimestamps: [Date],
        referenceDate: Date,
        timeUnit: Double = 86_400   // 1 day in seconds
    ) -> Float32
}
```

```rust
// substrate_ml::typed_decay_weighting
pub enum DistillationFeatureType { Entity, Relation, Temporal, Numerical }
impl DistillationFeatureType {
    pub fn as_str(&self) -> &'static str;   // "ENT" / "REL" / "TMP" / "NUM"
    pub fn decay_lambda(&self) -> f32;
}
pub struct TypedDecayWeighting;
impl TypedDecayWeighting {
    pub fn weight(feature_type: DistillationFeatureType, age_in_units: f32) -> f32;
    // Timestamps are epoch-second f64 in Rust (Rust has no Date type).
    pub fn weighted_doc_frequency(
        feature_type: DistillationFeatureType,
        presence_epoch_secs: &[f64],
        all_memory_epoch_secs: &[f64],
        reference_epoch_secs: f64,
        time_unit_secs: f64,
    ) -> f32;
}
```

### `DeltaType`, `DeltaAnalysis`, `DeltaFeatureExtractor`

SPEC § 5.24 (Stage 2.5).

Trajectory analysis for a feature's value sequence across a memory cluster.
Stage 2.5 of the distillation pipeline: rescues CONVERGENT features that would
otherwise fail the structural recurrence threshold.

```swift
public enum DeltaType: String, Sendable, Codable, Equatable {
    case `static`    = "STATIC"      // all values identical
    case convergent  = "CONVERGENT"  // categorical sequence converges to stable terminal
    case monotone    = "MONOTONE"    // numerical sequence trends monotonically
    case oscillating = "OSCILLATING" // categorical: period-2 on last 4 (A→B→A→B); numerical: strict sign alternation across all steps, any M ≥ 3
    case divergent   = "DIVERGENT"   // no classifiable pattern
}
public struct DeltaAnalysis: Sendable, Equatable {
    public let deltaType: DeltaType
    public let terminalValue: String    // most recent value. Numerical: Swift Double.description form (1.0, 1e+16), "0.0" when empty. Categorical: the value as given, "" when empty
    public let convergenceScore: Float32 // categorical CONVERGENT and DIVERGENT: k/M; MONOTONE/STATIC: 1.0; OSCILLATING and numerical DIVERGENT: 0.0
    public let slope: Float32?           // average per-step diff; non-nil for MONOTONE only
    public let confidence: Float32        // categorical CONVERGENT: C; MONOTONE: decayLambda; STATIC: 1.0; OSCILLATING and DIVERGENT: 0.0
    public init(deltaType: DeltaType, terminalValue: String,
                convergenceScore: Float32, slope: Float32?, confidence: Float32)
}
public enum DeltaFeatureExtractor {
    // sequence: chronologically ordered (value, timestamp) pairs, oldest first.
    // decayLambda: convergence threshold (default 0.5 for categorical, 0.8 for numerical).
    public static func analyzeCategorical(
        sequence: [(value: String, timestamp: Date)], decayLambda: Float32 = 0.5
    ) -> DeltaAnalysis
    public static func analyzeNumerical(
        sequence: [(value: Double, timestamp: Date)], decayLambda: Float32 = 0.8
    ) -> DeltaAnalysis
}
```

```rust
// substrate_ml::delta_feature_extractor
pub enum DeltaType { Static, Convergent, Monotone, Oscillating, Divergent }
impl DeltaType { pub fn as_str(&self) -> &'static str; }
pub struct DeltaAnalysis {
    pub delta_type: DeltaType,
    pub terminal_value: String,
    pub convergence_score: f32,
    pub slope: Option<f32>,
    pub confidence: f32,
}
pub struct DeltaFeatureExtractor;
impl DeltaFeatureExtractor {
    // Timestamps are (String, f64) / (f64, f64) epoch seconds in Rust.
    pub fn analyze_categorical(sequence: &[(String, f64)], decay_lambda: f32) -> DeltaAnalysis;
    pub fn analyze_numerical(sequence: &[(f64, f64)], decay_lambda: f32) -> DeltaAnalysis;
}
```

The Rust port classifies by the § 5.24.2 rules and returns the same field values
as Swift for the same input. Numerical OSCILLATING is strict sign alternation
across all steps for any M ≥ 3. Numerical STATIC has `confidence` 1.0. The empty
numerical sequence gives `terminal_value` `"0.0"`; the empty categorical sequence
gives `""`. Numerical `terminal_value` uses Swift's `Double.description` form, so
`1.0`, not `1`. Categorical DIVERGENT has `convergence_score` k/M and `confidence`
0.0. OSCILLATING and numerical DIVERGENT have `convergence_score` 0.0 and
`confidence` 0.0. The shared table `Tests/SharedVectors/delta_feature_shared_vectors.tsv`
is run by `rust/tests/delta_feature_shared_vectors.rs`.

### `ExtractedFeature`, `DistillationSNR`, `FeatureGraph`, `DistillationScorer`

SPEC § 5.24.

Core distillation scoring types and namespace. All methods are pure functions:
no I/O, no state, no randomness. Per SPEC § 5.24.3.

```swift
public struct ExtractedFeature: Sendable, Equatable {
    public let type: DistillationFeatureType
    public let value: String              // canonical stem; vocabulary dedup and fingerprint key
    public let display: String            // surface form for prose (defaults to value)
    public var docFrequency: Float32      // df(f) = count_present / M
    public var weightedDocFrequency: Float32
    public var structuralScore: Float32   // σ(f) = df × (1 − H(df)), set by computeStructuralScores
    public init(type: DistillationFeatureType, value: String, docFrequency: Float32,
                display: String? = nil)
}
public struct DistillationSNR: Sendable, Equatable {
    public let snr: Float32
    public let structuralSignal: Float32  // Σ df(f) for features with df ≥ τ
    public let episodicNoise: Float32     // Σ df(f) for features below threshold
    public let readyToDistill: Bool       // snr ≥ 2.0
}
public struct FeatureGraph: Sendable {
    public let nodes: [ExtractedFeature]
    public let pmiMatrix: [[Float32]]     // symmetric; diagonal 0; -∞ when joint = 0
    public let components: [[Int]]        // connected components, sorted by total weighted df desc
}
public enum DistillationScorer {
    public static func structuralThreshold(M: Int) -> Float32   // 2 / M
    public static func applyStructuralThreshold(features: [ExtractedFeature], M: Int)
        -> (passing: [ExtractedFeature], failing: [ExtractedFeature])
    public static func computeSNR(features: [ExtractedFeature], M: Int) -> DistillationSNR
    public static func computeStructuralScores(features: inout [ExtractedFeature])
    // Fewer than M rows or any row shorter than the threshold feature count retains nodes
    // but yields an empty matrix and components.
    public static func buildPMIGraph(thresholdFeatures: [ExtractedFeature],
                                     incidenceMatrix: [[Bool]], M: Int) -> FeatureGraph
    public static func selectDominantComponent(graph: FeatureGraph) -> [ExtractedFeature]
    public static func computeConfidence(selected: [ExtractedFeature],
                                         allThreshold: [ExtractedFeature]) -> Float32
}
```

```rust
// substrate_ml::distillation_scorer
pub struct ExtractedFeature {
    pub feature_type: DistillationFeatureType,
    pub value: String,
    pub display: String,
    pub doc_frequency: f32,
    pub weighted_doc_frequency: f32,
    pub structural_score: f32,
}
impl ExtractedFeature {
    pub fn new(feature_type: DistillationFeatureType, value: impl Into<String>,
               doc_frequency: f32) -> Self;
    pub fn new_with_display(feature_type: DistillationFeatureType, value: impl Into<String>,
                            display: impl Into<String>, doc_frequency: f32) -> Self;
}
pub struct DistillationSNR { pub snr: f32, pub structural_signal: f32,
                             pub episodic_noise: f32, pub ready_to_distill: bool }
pub struct FeatureGraph { pub nodes: Vec<ExtractedFeature>,
                          pub pmi_matrix: Vec<Vec<f32>>, pub components: Vec<Vec<usize>> }
pub struct DistillationScorer;
impl DistillationScorer {
    pub fn structural_threshold(m: usize) -> f32;
    pub fn apply_structural_threshold(features: &[ExtractedFeature], m: usize)
        -> (Vec<ExtractedFeature>, Vec<ExtractedFeature>);
    pub fn compute_snr(features: &[ExtractedFeature], m: usize) -> DistillationSNR;
    pub fn compute_structural_scores(features: &mut [ExtractedFeature]);
    // Fewer than m rows or any row shorter than threshold_features.len() retains nodes
    // but yields an empty matrix and components.
    pub fn build_pmi_graph(threshold_features: &[ExtractedFeature],
                           incidence_matrix: &[Vec<bool>], m: usize) -> FeatureGraph;
    pub fn select_dominant_component(graph: &FeatureGraph) -> Vec<ExtractedFeature>;
    pub fn compute_confidence(selected: &[ExtractedFeature],
                              all_threshold: &[ExtractedFeature]) -> f32;
}
```

### `DistillationInput`, `DistillationOutput`, `DistilledHeader`, `DistillationPipeline`

SPEC § 5.24.

Five-stage cold-path distillation pipeline, specified in SPEC § 5.24.4 (the
component math is in §§ 5.24.1–5.24.3). Feature extraction is injected via the
`FeatureExtractor` typealias so callers (NeuronKit) supply the EideticLib HMM
tagger or a test stub. `DistilledHeader.parse` is co-located with the pipeline
because the code that writes the format owns the parser.

As built, neither port defines `DistilledHeader` or its `parse`, and the
pipeline writes no `[DIST|` header. `DistillationOutput` carries the rendered
text in `distilledText` (Rust `distilled_text`): the complete source-ordered
content produced by ContextDistillLib, empty when rendering is disabled. The
`DistilledHeader` blocks and the `drawerContent` field below are kept as
written and marked; see the 1.13.0 changelog entry.

**Swift/Rust timestamp difference:** `DistillationInput.memoryTimestamps` is
`[Date]?` in Swift; Rust uses `Option<Vec<f64>>` (epoch seconds). Semantics
are identical; the port adapts at the boundary.

```swift
public struct DistillationInput: Sendable {
    public let memoryContents: [String]
    public let memoryTimestamps: [Date]?
    public let clusterID: String
    public let sourceIDs: [String]
    public var M: Int { get }   // memoryContents.count
    public init(memoryContents: [String], memoryTimestamps: [Date]? = nil,
                clusterID: String, sourceIDs: [String])
}
public struct DistillationOutput: Sendable {
    public let drawerContent: String    // "[DIST|conf=X.XX|src=N|snr=Y.YY|delta=Z] prose"
    // As built there is no drawerContent field. The code carries:
    public let distilledText: String    // complete source-ordered text; "" when renderLimits == nil
    public let confidence: Float32      // conf(F*) ∈ [0, 1]
    public let uncertain: Bool          // conf ∈ [0.4, 0.7)
    public let snr: Float32
    public let deltaType: DeltaType?    // non-nil when a delta feature was dominant
    public let succeeded: Bool          // conf ≥ 0.4 and SNR gate passed
    public let failureReason: String?
    public let featureFingerprint: Fingerprint256  // OR-reduce of featureHash(f.value)
}
// As built: no DistilledHeader type exists in either port.
public struct DistilledHeader: Sendable, Equatable {
    public let prose: String
    public let confidence: Float32
    public let sourceCount: Int
    public let snr: Float32
    public let deltaType: DeltaType?
    public let uncertain: Bool
    // Returns nil if content does not start with "[DIST|".
    public static func parse(_ content: String) -> DistilledHeader?
}
public enum DistillationPipeline {
    public typealias FeatureExtractor =
        @Sendable (String, DistillationFeatureType) -> [ExtractedFeature]
    // "DISTILLA" encoded as ASCII big-endian UInt64. Changing this invalidates all stored fingerprints.
    public static let featureSimHashSeed: UInt64  // 0x44495354494C4C41
    public static func featureHash(_ value: String) -> Fingerprint256
    public static func queryFingerprint(query: String,
                                        extractFeatures: FeatureExtractor) -> Fingerprint256
    public static let defaultExtractor: FeatureExtractor   // capitalization-heuristic stub
    public static func run(input: DistillationInput,
                           extractFeatures: FeatureExtractor,
                           intraItem: Bool = false,
                           renderLimits: ReferenceExpansionLimits?) -> DistillationOutput
    // renderLimits: the caller's ContextDistillLib ReferenceExpansionLimits; nil skips
    // rendering. No default: the engine holds no settings.
}
```

```rust
// substrate_ml::distillation_pipeline
// FeatureExtractor is a fn pointer in Rust (not a closure/Fn trait).
pub type FeatureExtractor = fn(&str, DistillationFeatureType) -> Vec<ExtractedFeature>;
pub struct DistillationInput {
    pub memory_contents: Vec<String>,
    pub memory_timestamps: Option<Vec<f64>>,   // epoch seconds; Swift uses [Date]?
    pub cluster_id: String,
    pub source_ids: Vec<String>,
}
impl DistillationInput {
    pub fn new(memory_contents: Vec<String>, memory_timestamps: Option<Vec<f64>>,
               cluster_id: String, source_ids: Vec<String>) -> Self;
    pub fn m(&self) -> usize;
}
pub struct DistillationOutput {
    pub drawer_content: String,
    // As built there is no drawer_content field. The code carries:
    pub distilled_text: String,
    pub confidence: f32,
    pub uncertain: bool,
    pub snr: f32,
    pub delta_type: Option<DeltaType>,
    pub succeeded: bool,
    pub failure_reason: Option<String>,
    pub feature_fingerprint: Fingerprint256,
}
// As built: no DistilledHeader type exists in either port.
pub struct DistilledHeader {
    pub prose: String, pub confidence: f32, pub source_count: usize,
    pub snr: f32, pub delta_type: Option<DeltaType>, pub uncertain: bool,
}
impl DistilledHeader { pub fn parse(content: &str) -> Option<DistilledHeader>; }
pub struct DistillationPipeline;
impl DistillationPipeline {
    pub const FEATURE_SIM_HASH_SEED: u64;  // 0x44495354494C4C41
    pub fn feature_hash(value: &str) -> Fingerprint256;
    pub fn query_fingerprint(query: &str, extract_features: FeatureExtractor) -> Fingerprint256;
    pub fn default_extractor(text: &str, feature_type: DistillationFeatureType) -> Vec<ExtractedFeature>;
    pub fn run(input: &DistillationInput, extract_features: FeatureExtractor,
               intra_item: bool, render_limits: ReferenceExpansionLimits) -> DistillationOutput;   // renders text
    pub fn run_with_rendering(input: &DistillationInput, extract_features: FeatureExtractor,
                              intra_item: bool,
                              render_limits: Option<ReferenceExpansionLimits>) -> DistillationOutput;
    // ReferenceExpansionLimits is context_distill_lib::complete_content::ReferenceExpansionLimits;
    // None skips rendering.
}
```

### `ConflictCueKind`, `ConflictCueResult`, `ConflictCue`

SPEC § 5.25.

Deterministic pairwise text-conflict screen backed by `ShingleSimilarity`
(already conformance-gated to f32 bit-identity). Three cues checked
strongest-first: `valueDivergence` (same token template, digit-bearing
positions differ), `negationAsymmetry` (negation cue on exactly one side over
substantially similar content), `markerRevision` (revision/supersession marker
over substantially similar content). Results are bit-identical across ports.
As built, a fourth and weakest cue, `wordExclusion` (shared leading anchor,
word-valued divergent tails), is checked last; its score is clamped to 0.69,
below `strongThreshold` (SPEC § 5.25).

**Rust note:** `ConflictCue` is not a named Rust type, `evaluate` is a free
function in the `conflict_cue` module (same pattern as `FloatSimHash`,
`FFT`, and other namespace-enum → free-fn mappings).

```swift
public enum ConflictCueKind: String, Sendable, Equatable {
    case valueDivergence   = "value_divergence"
    case negationAsymmetry = "negation_asymmetry"
    case markerRevision    = "marker_revision"
    case wordExclusion     = "word_exclusion"
    case none              = "none"
}
extension ConflictCueKind {
    // 3 for valueDivergence; 2 for negationAsymmetry, markerRevision, wordExclusion; nil for none.
    public var contradictionTier: Int? { get }
}
public struct ConflictCueResult: Sendable, Equatable {
    public let kind: ConflictCueKind
    public let score: Float   // confidence in [0, 1]; always 0 when kind == .none
    public init(kind: ConflictCueKind, score: Float)
}
public enum ConflictCue {
    public static let strongThreshold: Float      // 0.70 — auto-propose contradicts tunnel
    public static let borderlineThreshold: Float  // 0.45 — surface for BYOAI adjudication
    public static func evaluate(_ a: String, _ b: String) -> ConflictCueResult
}
```

```rust
// substrate_ml::conflict_cue
pub enum ConflictCueKind { ValueDivergence, NegationAsymmetry, MarkerRevision, WordExclusion, None }
impl ConflictCueKind {
    pub fn as_str(&self) -> &'static str;
    pub fn contradiction_tier(&self) -> Option<u8>;   // Swift returns Int?
}
pub struct ConflictCueResult { pub kind: ConflictCueKind, pub score: f32 }
pub const STRONG_THRESHOLD: f32;      // 0.70
pub const BORDERLINE_THRESHOLD: f32;  // 0.45
// No ConflictCue type in Rust — free function at module level.
pub fn evaluate(a: &str, b: &str) -> ConflictCueResult;
```

### `TypedConflictValue`, `TemporalBasis`, `ConflictSignature`, `ConflictRuleRegistry`, `ConflictEvaluator` (ConflictProjection)

SPEC § 5.27. The deterministic contradiction projection: pure value types and
pure functions, no database, clock, network, locale or randomness. Parity is
behavioral: the golden corpus requires byte-identical canonical values,
outcome classes, reason codes and stable identities in both ports.

```swift
public enum TypedConflictValue: Equatable, Sendable {
    case boolean(Bool)
    case integer(Int64)
    case decimal(mantissa: Int64, scale: UInt8)    // exact; never floating point
    case duration(seconds: Int64)
    case date(year: Int, month: Int, day: Int)
    case instant(Int64)                            // epoch seconds
    case version([Int])
    case enumToken(ruleID: String, token: String)
    case entityID(String)
    case string(String)
    public var canonicalBytes: String { get }      // identity serialization, SPEC § 5.27
    public func isEquivalent(to other: TypedConflictValue) -> Bool   // canonical-byte equality
}
public enum TemporalBasis: Equatable, Sendable {
    case point(epochSeconds: Int64)
    case interval(from: Int64, to: Int64)
    case unknown
    public var canonicalBytes: String { get }      // t:pt:<s> | t:iv:<a>:<b> | t:unknown
    public func overlaps(_ other: TemporalBasis) -> Bool?   // nil when either side is unknown
    public var isMalformed: Bool { get }           // interval with from > to
}
public enum ConflictClaimStatus: String, Equatable, Sendable {
    case asserted, proposed, withdrawn, rejected
}
public struct ConflictSignature: Equatable, Sendable {
    public let key: String
    public let dimension: String
    public let value: TypedConflictValue
    public let sourceDrawerID: String
    public let transactionTime: Int64
    public let validity: TemporalBasis
    public let status: ConflictClaimStatus
    public let ruleID: String
    public let ruleVersion: Int
    public let extractorID: String?
    public let evidenceLocator: String?
    public init(key: String, dimension: String, value: TypedConflictValue,
                sourceDrawerID: String, transactionTime: Int64,
                validity: TemporalBasis, status: ConflictClaimStatus,
                ruleID: String, ruleVersion: Int,
                extractorID: String? = nil, evidenceLocator: String? = nil)
    public var stableIDInput: String { get }       // "dcp1|<rule>@<ver>|<key>|<dim>|<value>|<drawer>|<basis>"
    public var stableID: String { get }            // SHA-256 of stableIDInput, lowercase hex
}
public enum ConflictReason: String, Equatable, Sendable, CaseIterable {
    case sameCoordinate = "same_coordinate", valueEquivalent = "value_equivalent",
         valuesExclusive = "values_exclusive", cardinalityMulti = "cardinality_multi",
         scopeMismatch = "scope_mismatch", scopeUnknown = "scope_unknown",
         validityOverlap = "validity_overlap", validityDisjoint = "validity_disjoint",
         validityUnknown = "validity_unknown", acceptedSupersession = "accepted_supersession",
         sourceBelowThreshold = "source_below_threshold", parseAmbiguous = "parse_ambiguous",
         ruleUnknown = "rule_unknown", bucketTruncated = "bucket_truncated"
}
public enum ConflictCardinality: Equatable, Sendable { case single, set, bag, unknown }
public struct ConflictRule: Sendable {
    public let ruleID: String
    public let version: Int
    public let dimension: String
    public let aliases: [String]
    public let cardinality: ConflictCardinality
    public let normalize: @Sendable (String) -> TypedConflictValue?   // nil: does not parse
    public init(ruleID: String, version: Int, dimension: String, aliases: [String] = [],
                cardinality: ConflictCardinality,
                normalize: @escaping @Sendable (String) -> TypedConflictValue?)
}
public struct ConflictRuleRegistry: Sendable {
    public static let unknownRuleID: String        // "dim.unknown"
    public init(rules: [ConflictRule])             // keyed by dimension and every alias
    public func rule(forDimension dimension: String) -> ConflictRule?   // nil means UnknownRule
    public static let v01: ConflictRuleRegistry    // the six v0.1 dimensions, SPEC § 5.27
}
public enum ConflictNormalize {
    public static func collapse(_ raw: String) -> String        // NFC, trim, single spaces
    public static func enumToken(_ raw: String) -> String       // collapse + lowercase
    public static func dimensionKey(_ raw: String) -> String    // collapse + lowercase
    public static func isoDate(_ raw: String) -> (Int, Int, Int)?        // YYYY-MM-DD only
    public static func usdDecimal(_ raw: String) -> TypedConflictValue?  // k / m exact; nil on overflow
    public static func duration(_ raw: String) -> TypedConflictValue?    // <n>min / <n>h / <n>s
}
public enum ConflictOutcomeKind: String, Equatable, Sendable {
    case invalidInput = "invalid_input", irrelevant = "irrelevant", agreement = "agreement",
         compatiblePlurality = "compatible_plurality",
         historicalSuccession = "historical_succession",
         provenContradiction = "proven_contradiction", candidateReview = "candidate_review"
}
public struct ConflictOutcome: Equatable, Sendable {   // no public initializer
    public let kind: ConflictOutcomeKind
    public let resultID: String                    // pair-order-invariant
    public let ruleID: String
    public let ruleVersion: Int
    public let key: String
    public let dimension: String
    public let sourceDrawerIDs: [String]           // sorted
    public let valueDigests: [String]              // sorted SHA-256 of "dcp1|value|<bytes>"
    public let temporalBases: [String]             // sorted canonical basis bytes
    public let reasons: [ConflictReason]
    public var coordinateDigest: String { get }    // SHA-256 of "dcp1|coord|<key>|<dimension>"
}
public enum ConflictEvaluator {
    public static func evaluate(_ a: ConflictSignature, _ b: ConflictSignature,
                                registry: ConflictRuleRegistry,
                                acceptedSupersession: Bool = false) -> ConflictOutcome
}
```

```rust
// substrate_ml::conflict_projection
pub enum TypedConflictValue {
    Boolean(bool), Integer(i64), Decimal { mantissa: i64, scale: u8 },
    Duration { seconds: i64 }, Date { year: i32, month: u8, day: u8 }, Instant(i64),
    Version(Vec<u32>), EnumToken { rule_id: String, token: String }, EntityId(String),
    NormalizedString(String),   // Swift `string`
}
impl TypedConflictValue {
    pub fn canonical_bytes(&self) -> String;
    pub fn is_equivalent(&self, other: &Self) -> bool;
}
pub enum TemporalBasis { Point { epoch_seconds: i64 }, Interval { from: i64, to: i64 }, Unknown }
impl TemporalBasis {
    pub fn canonical_bytes(&self) -> String;
    pub fn overlaps(&self, other: &Self) -> Option<bool>;
    pub fn is_malformed(&self) -> bool;
}
pub enum ConflictClaimStatus { Asserted, Proposed, Withdrawn, Rejected }
pub struct ConflictSignature {
    pub key: String, pub dimension: String, pub value: TypedConflictValue,
    pub source_drawer_id: String, pub transaction_time: i64, pub validity: TemporalBasis,
    pub status: ConflictClaimStatus, pub rule_id: String, pub rule_version: u32,
    pub extractor_id: Option<String>, pub evidence_locator: Option<String>,
}
impl ConflictSignature {
    pub fn stable_id_input(&self) -> String;
    pub fn stable_id(&self) -> String;
}
// Public in Rust; the Swift twins (ConflictIdentity.sha256Hex / pairID) are internal.
pub fn sha256_hex(input: &str) -> String;        // lowercase hex
pub fn pair_id(a: &str, b: &str) -> String;      // SHA-256 of "dcp1|pair|<lower>+<higher>"
pub enum ConflictReason { SameCoordinate, ValueEquivalent, ValuesExclusive, CardinalityMulti,
    ScopeMismatch, ScopeUnknown, ValidityOverlap, ValidityDisjoint, ValidityUnknown,
    AcceptedSupersession, SourceBelowThreshold, ParseAmbiguous, RuleUnknown, BucketTruncated }
impl ConflictReason { pub fn as_str(&self) -> &'static str; }   // Swift rawValue spellings
pub enum ConflictCardinality { Single, Set, Bag, Unknown }
pub struct ConflictRule {   // no aliases field in Rust
    pub rule_id: &'static str, pub version: u32, pub dimension: &'static str,
    pub cardinality: ConflictCardinality,
    pub normalize: fn(&str) -> Option<TypedConflictValue>,
}
pub const UNKNOWN_RULE_ID: &str = "dim.unknown";
pub struct ConflictRuleRegistry { /* private BTreeMap keyed by dimension */ }
impl ConflictRuleRegistry {
    pub fn new(rules: Vec<ConflictRule>) -> Self;
    pub fn rule_for_dimension(&self, dimension: &str) -> Option<&ConflictRule>;
    pub fn v01() -> Self;
}
pub mod normalize {
    pub fn collapse(raw: &str) -> String;
    pub fn enum_token(raw: &str) -> String;
    pub fn dimension_key(raw: &str) -> String;
    // One normalizer per v0.1 dimension, where Swift builds them as closures in `v01`:
    pub fn employer(raw: &str) -> Option<TypedConflictValue>;
    pub fn city(raw: &str) -> Option<TypedConflictValue>;
    pub fn role(raw: &str) -> Option<TypedConflictValue>;
    pub fn primary_language(raw: &str) -> Option<TypedConflictValue>;
    pub fn launch_date(raw: &str) -> Option<TypedConflictValue>;      // Swift isoDate + .date
    pub fn budget_ceiling(raw: &str) -> Option<TypedConflictValue>;   // Swift usdDecimal
    pub fn duration(raw: &str) -> Option<TypedConflictValue>;
}
pub enum ConflictOutcomeKind { InvalidInput, Irrelevant, Agreement, CompatiblePlurality,
    HistoricalSuccession, ProvenContradiction, CandidateReview }
impl ConflictOutcomeKind { pub fn as_str(&self) -> &'static str; }
pub struct ConflictOutcome {
    pub kind: ConflictOutcomeKind, pub result_id: String, pub rule_id: String,
    pub rule_version: u32, pub key: String, pub dimension: String,
    pub source_drawer_ids: Vec<String>, pub value_digests: Vec<String>,
    pub temporal_bases: Vec<String>, pub reasons: Vec<ConflictReason>,
}
impl ConflictOutcome { pub fn coordinate_digest(&self) -> String; }
// Free function; Swift ConflictEvaluator.evaluate. No default for accepted_supersession.
pub fn evaluate(a: &ConflictSignature, b: &ConflictSignature,
                registry: &ConflictRuleRegistry, accepted_supersession: bool) -> ConflictOutcome;
```

### `DecisionRejectReason`, `ExtractedDecision`, `RejectedDecisionLine`, `MeetingDecisionExtraction`, `MeetingDecisionExtractor`

SPEC § 5.28. The controlled-decision grammar over a transcript. Pure: no
clock, no I/O, no estate. The registry decides which dimensions exist and
which values parse; the extractor never asserts, it only proposes.

```swift
public let meetingDecisionExtractorID: String      // "dcp-meeting-v1"
public enum DecisionRejectReason: String, Equatable, Sendable {
    case pronounEntity = "pronoun_entity"
    case unregisteredDimension = "unregistered_dimension"
    case parseAmbiguous = "parse_ambiguous"
    case quotedSpan = "quoted_span"
    case hypotheticalMarker = "hypothetical_marker"
    case multipleEquals = "multiple_equals"
    case noGrammarMatch = "no_grammar_match"
}
public struct ExtractedDecision: Equatable, Sendable {   // no public initializer
    public let entity: String                      // as written
    public let dimension: String                   // the registered rule's spelling
    public let ruleID: String
    public let rawValue: String                    // as written
    public let normalizedValue: TypedConflictValue
    public let replacesID: String?                 // the "Replaces decision <id>:" form only
    public let line: Int                           // 1-based
}
public struct RejectedDecisionLine: Equatable, Sendable {
    public let line: Int
    public let reason: DecisionRejectReason
}
public struct MeetingDecisionExtraction: Equatable, Sendable {
    public let decisions: [ExtractedDecision]
    public let rejected: [RejectedDecisionLine]    // decision-shaped lines only, not prose
}
public enum MeetingDecisionExtractor {
    public static func extract(transcript: String,
                               registry: ConflictRuleRegistry) -> MeetingDecisionExtraction
}
```

```rust
// substrate_ml::meeting_decision_extractor
pub const MEETING_DECISION_EXTRACTOR_ID: &str = "dcp-meeting-v1";
pub enum DecisionRejectReason { PronounEntity, UnregisteredDimension, ParseAmbiguous,
    QuotedSpan, HypotheticalMarker, MultipleEquals, NoGrammarMatch }
impl DecisionRejectReason { pub fn as_str(&self) -> &'static str; }   // Swift rawValue spellings
pub struct ExtractedDecision {
    pub entity: String, pub dimension: String, pub rule_id: String, pub raw_value: String,
    pub normalized_value: TypedConflictValue, pub replaces_id: Option<String>,
    pub line: usize,
}
pub struct RejectedDecisionLine { pub line: usize, pub reason: DecisionRejectReason }
pub struct MeetingDecisionExtraction {
    pub decisions: Vec<ExtractedDecision>,
    pub rejected: Vec<RejectedDecisionLine>,
}
// Free function; Swift MeetingDecisionExtractor.extract.
pub fn extract(transcript: &str, registry: &ConflictRuleRegistry) -> MeetingDecisionExtraction;
```

### `TokenCompaction`

SPEC § 5.30. The fixed-table compaction transform and the integer token-count
estimator. Output is byte-identical across ports.

```swift
public enum TokenCompaction {
    // Pure; deterministic; empty or all-whitespace input -> "".
    public static func compact(_ text: String) -> String
    // (3·utf8Bytes + 16·words + 12) / 24 in integer division; 0 when there are no words.
    public static func estimateTokenCount(_ text: String) -> Int64
    // Internal to the package (not public): stopwords, phrases,
    // normalizeUnicodePunctuation(_:), lowercaseCore(of:), recapitalizeSentences(_:).
}
```

```rust
// substrate_ml::token_compaction (free functions; no type)
pub fn compact(text: &str) -> String;
pub fn estimate_token_count(text: &str) -> i64;
// Public in Rust only; the Swift twins are internal:
pub fn normalize_unicode_punctuation(text: &str) -> String;
pub fn recapitalize_sentences(text: &str) -> String;
```

## § 3: Public functions

`mineAssociationRules` / `mine_association_rules` is a free function in
this package (SPEC § 5.20). All other public function signatures appear
under their owning type in § 2.

As built, the complete set of top-level free functions and constants is:

- **Swift:** `mineAssociationRules(matrix:activeRowCount:thresholds:)`,
  `mineAprioriRules(rows:thresholds:)`, and the constant
  `meetingDecisionExtractorID`.
- **Rust:** `association_rule_mining::mine_association_rules`,
  `apriori_mining::mine_apriori_rules`, `fft::{forward, magnitude_spectrum,
  analyze, analyze_fingerprints}`, `float_simhash::{project, project_batch, planes}`,
  `sampling::{sample_normal, sample_gamma, sample_beta}`,
  `shingle_similarity::{shingles, similarity, similarity_sets}`,
  `content_fingerprint::{fingerprint, fingerprint_of_shingles}`,
  `decay::{apply, decay_factor, decay_and_add}`,
  `feature_extractors::encode_payload`, `conflict_cue::evaluate`,
  `conflict_projection::{evaluate, sha256_hex, pair_id}` and the
  `conflict_projection::normalize` functions,
  `meeting_decision_extractor::extract`,
  `temporal_causality_fold::{lag_bucket, fold, fold_with_decay}`,
  `token_compaction::{compact, estimate_token_count,
  normalize_unicode_punctuation, recapitalize_sentences}`,
  `ppmi::{neighbours, encode}`, and the crate constant `VERSION`. Each is
  listed under its owning section in § 2.

## § 4: Errors

Domain-enforcement preconditions terminate the process on programmer
error (the substrate convention); the table notes both forms.

| Error site | Trigger |
|---|---|
| `NMFAlternatingLeastSquares.factorize` precondition | non-rectangular, non-finite, or negative cell in `V` |
| `RandomWalks.walk` precondition | neighbor index outside `[0, N)`, or non-finite/negative weight |
| `RandomWalks.sampleWeighted` precondition | empty neighbor list |
| `FFT.forward` / `RhythmAnalysis.analyze` precondition | non-power-of-two signal length (or non-positive bucket duration) |
| `PairingHandshake.validate` returns `false` | signature mismatch |
| `PairingNonce.init(bytes:)` precondition (Rust: `[u8; 32]` type) | byte count other than 32. As built, neither port has `PairingHandshake.validate` |
| `BradleyTerryEstimator.init` precondition / `BradleyTerryEstimator::new` panic | `learningRate ≤ 0` or `l2 < 0` (observation weights are not checked) |
| `DecayingMatrix.init` precondition / `DecayingMatrix::new` panic | non-positive dimension or half-life |
| `DPParameters.init` precondition / `DPParameters::new` panic | `epsilon ≤ 0`, `delta` outside `[0, 1)`, `kAnonymity < 1` |
| `ActionOutcomeKey.init` precondition / `ActionOutcomeKey::new` panic | a field ≥ 64 |
| `LLMCalibrationCurve` precondition / panic | non-finite claimed confidence, bucket out of range, decay factor outside `[0, 1]` |
| `PartialStateRecall` precondition / panic | block index outside 0 to 3; Swift also `k < 0` |
| `CompositeDistance.distance` precondition / `assert!` | a component distance outside `[0, 1]` |
| `CohesionRoster.add` / `remove` precondition / `assert_eq!` | similarity count not equal to the member count |
| `Sampling.sampleGamma` / `sampleBeta` precondition / panic | non-positive shape, alpha or beta |
| `RandomWalks.walkWithRestart` precondition / panic | `steps < 1` or restart probability outside `[0, 1)` |
| `JacobiSVD.decompose` precondition / panic | A empty, ragged, m < n, or rank < 1 |

No other public surface raises errors; failure modes are non-error
returns (empty, `nil`, default-valued).

As built, two surfaces return typed errors: `PPMI.neighbours(request:)`
and `PPMI.encode(score:)` throw `PPMIError` (Rust `Result<_, PPMIError>`),
and `JacobiSVD.decompose(A:rank:sweeps:shouldCancel:)` throws
`JacobiSVDCancelled` (Rust `JacobiSvd::decompose_cancellable` returns
`Err(JacobiSvdCancelled)`).

## § 5: Conformance test entry points

- **Swift:** `Tests/SubstrateMLTests/`
  - `AuditLogFoldTests.swift`
  - `MatrixDecayTests.swift`
  - `BradleyTerryTests.swift`
  - `NMFTests.swift` (as built, the file is `NMFAlternatingLeastSquaresTests.swift`)
  - `FFTTests.swift`
  - `EigenvalueCentralityTests.swift`
  - `LatticeDistanceTests.swift`
  - `FeatureExtractorsTests.swift`
  - `FloatSimHashTests.swift`, `FloatSimHashBatchTests.swift`
  - `MomentSummaryTests.swift`
  - `PartialStateRecallTests.swift`
  - `PairingHandshakeTests.swift`
  - `TierContributionFingerprintTests.swift`
  - `TierAscendingQueryTests.swift`
  - `ActionOutcomeMatrixTests.swift`
  - `DPORReductionTests.swift`
  - `LLMCalibrationCurveTests.swift`
  - `InformationTheoryTests.swift`
  - `TemporalCompressionTests.swift`
  - `ConceptImplicationsTests.swift`
  - `JacobiSVDTests.swift`
  - `TypedDecayWeightingTests.swift`
  - `DeltaFeatureExtractorTests.swift`, `DeltaFeatureSharedVectorTests.swift`
  - `DistillationScorerTests.swift`
  - `DistillationPipelineTests.swift`
  - `DistillationConformanceTests.swift`
  - `ConflictCueTests.swift`
  - `ConflictProjectionGoldenTests.swift`, `ConflictProjectionOverflowTests.swift`
  - `MeetingDecisionExtractorTests.swift`
  - `TokenCompactionTests.swift`, `TokenCompactionConformanceTests.swift`
  - `PPMIConformanceTests.swift`
  - `CohesionRosterTests.swift`, `ContentFingerprintTests.swift`
  - `SamplingTests.swift`, `ShingleSimilarityTests.swift`
  - `VizGraphSignalsTests.swift`, `SEC03CancellationTests.swift`
  - The remaining suites are named in the § 7.1 bindings.
- **Rust:** per-module `#[cfg(test)] mod tests` blocks, plus
  `tests/` for cross-port conformance: `cohesion_roster_tests.rs`,
  `conflict_projection_golden.rs`, `conflict_projection_overflow.rs`,
  `content_fingerprint_tests.rs`, `delta_feature_shared_vectors.rs`,
  `distillation_conformance.rs`, `feature_extractor_narrowing.rs`,
  `float_simhash_batch.rs`, `float_simhash_kernel_equivalence.rs`,
  `ppmi_conformance.rs`, `token_compaction_conformance.rs`,
  `viz_graph_signals_tests.rs`.
  - `row_attribute_view::tests`: 15 tests for `RowAttributeView::from`, dedup, sort, extraction rules.
  - `tier_query::tests`: 10 tests for `TierAscendingQueryProtocol` (DP, combine, CI) and `PrivacyLedger`.
  - `temporal_causality_fold::tests`: 13 tests using canonical `substrate_types::HLC`.
- **Shared vectors:** `Tests/SharedVectors/delta_feature_shared_vectors.tsv` is read by both
  `DeltaFeatureSharedVectorTests.swift` and `rust/tests/delta_feature_shared_vectors.rs`. Each row
  runs through the public `DeltaFeatureExtractor` entry points; both ports must agree exactly.
  The table is described in SPEC § 5.24.5.

## § 6: Examples

```swift
import SubstrateTypes
import SubstrateKernel
import SubstrateML

// Project a row's state as of a specific HLC (events passed in any order).
let projection = AuditLogFold.projectStateAt(
    rowId: someRowId, nounType: .drawer, events: events, asOf: someHLC)

// Decay a matrix in place using the field-presence half-life.
var decaying = DecayingMatrix(rows: 36, cols: 6,
                              halfLifeSeconds: DecayHalfLives.fieldPresenceSeconds)
MatrixDecay.apply(to: &decaying, nowSeconds: nowSeconds)

// Train a Bradley-Terry estimator on preference observations.
var bt = BradleyTerryEstimator(learningRate: 0.05, l2: 0.001)
for obs in observations { bt.observe(obs) }
let s = bt.strength(of: someRowID)

// Build a tier-contribution wire record for federation.
let contrib = TierContributionFingerprint.build(
    estateUUID: myEstate, case: .household /*, … */)
```

```rust
use substrate_types::*;
use substrate_ml::{AuditLogFold, MatrixDecay, bradley_terry::BradleyTerryEstimator,
                   TierContributionFingerprint};
// As built, the crate root re-exports nothing and there is no Rust MatrixDecay
// type (decay is the `decay` module). The paths that resolve are:
use substrate_ml::audit_log_fold::AuditLogFold;
use substrate_ml::bradley_terry::BradleyTerryEstimator;
use substrate_ml::tier_contribution::{FederationCase, TierContributionFingerprint};

let projection = AuditLogFold::project_state_at(row_id, NounType::Drawer, &events, as_of);

let mut bt = BradleyTerryEstimator::new(0.05, 0.001);
for obs in &observations { bt.observe(obs); }
let s = bt.strength(some_row_id);

let contrib = TierContributionFingerprint::build(my_estate, FederationCase::Household /*, … */);
```

## § 7: Swift/Rust Concordance

This section enumerates the COMPLETE top-level public surface of SubstrateML
in both ports, one row per public concept. Every row is anchored to the
conformance test that proves the two ports agree.

Cross-cutting Rust idioms (do not constitute drift): snake_case identifiers,
`Vec<T>` for Swift arrays, `Option<T>` for Swift optionals, `u128` for Swift
`UUID`, unit-struct namespaces (`pub struct X;` + `impl X`) where Swift uses
`enum X { static func … }`, and Rust free functions / `pub mod` constants
where Swift attaches the same call to a namespace enum. These are sanctioned
per SPEC § 1 ("naming differs by port convention; results are bit-for-bit
identical for federation-affecting algorithms").

Test-binding convention below: `Foo.swift` denotes the Swift conformance
suite `Tests/SubstrateMLTests/Foo.swift`; `rust:<module>::tests` denotes the
inline `#[cfg(test)] mod tests` block in `rust/src/<module>.rs`. Bit-for-bit
cross-port agreement for the federation-affecting algorithms is asserted by
the Swift suites against the same canonical inputs the Rust module tests use.
`tests/<file>.rs` denotes an integration test under `rust/tests/`.

The Rust modules `cohesion_roster`, `content_fingerprint`, `ppmi` and
`viz_graph_signals` have no in-module test block; their tests are under
`rust/tests/`.

### § 7.1: Full concept table

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Test/vector binding | Status |
|---|---|---|---|---|---|---|
| Projected row state | `ProjectedRowState` | `ProjectedRowState` | public | identical (snake_case fields) | `AuditLogFoldTests.swift` / `rust:audit_log_fold::tests` | Confirmed |
| Audit-log fold namespace | `AuditLogFold` (enum) | `AuditLogFold` (unit struct) | public | Swift enum namespace / Rust unit-struct namespace | `AuditLogFoldTests.swift` / `rust:audit_log_fold::tests` | Confirmed |
| Decaying matrix | `DecayingMatrix` | `DecayingMatrix` | public | identical (f64 cells) | `MatrixDecayTests.swift` / `rust:decay::tests` | Confirmed |
| Matrix-decay namespace | `MatrixDecay` (enum) |(`decay::apply`/`decay_factor`/`decay_and_add` free fns) | public | Swift enum namespace / Rust free fn (no type) | `MatrixDecayTests.swift` / `rust:decay::tests` | Confirmed |
| Decay half-lives | `DecayHalfLives` (enum) | `decay::half_lives` (pub mod consts) | public | Swift enum-of-statics / Rust `pub mod` constants | `MatrixDecayTests.swift` / `rust:decay::tests` | Confirmed |
| Preference observation | `PreferenceObservation` | `PreferenceObservation` | public | identical | `BradleyTerryTests.swift` / `rust:bradley_terry::tests` | Confirmed |
| Bradley-Terry estimator | `BradleyTerryEstimator` | `BradleyTerryEstimator` | public | Swift `throws` / Rust `Result<…,&'static str>`. As built, neither port throws or returns `Result`: Swift `precondition` and Rust `assert!` at construction (`learningRate > 0`, `l2 ≥ 0`) | `BradleyTerryTests.swift` / `rust:bradley_terry::tests` | Confirmed |
| NMF factorization result | `NMFFactorization` | `NMFFactorization` | public | identical (W/H → w/h) | `NMFTests.swift`, `NMFDomainTests.swift` / `rust:nmf::tests` (as built, `NMFTests.swift` is `NMFAlternatingLeastSquaresTests.swift`) | Confirmed |
| NMF-ALS namespace | `NMFAlternatingLeastSquares` (enum) | `NMFAlternatingLeastSquares` (unit struct) | public | Swift enum namespace / Rust unit-struct namespace; Swift precondition / Rust panic; Rust also exposes `mat_mul`, `mat_mul_atb`, `mat_mul_abt`, which are internal in Swift | `NMFTests.swift` / `rust:nmf::tests` (as built, `NMFAlternatingLeastSquaresTests.swift`) | Confirmed |
| Shingle-similarity namespace | `ShingleSimilarity` (enum) | `shingle_similarity` (pub mod free fns) | public | Swift enum namespace / Rust free fns; identical f32 Jaccard (conformance CRC `0x8a5d8888`) | `ShingleSimilarityTests.swift` / `rust:shingle_similarity::tests` | Confirmed |
| Complex number | `Complex` | `Complex` | public | identical | `FFTTests.swift` / `rust:fft::tests` | Confirmed |
| FFT namespace | `FFT` (enum) |(`fft::forward`/`inverse` free fns; as built there is no `inverse` in either port, and Rust adds `fft::magnitude_spectrum`) | public | Swift enum namespace / Rust free fn (no type) | `FFTTests.swift` / `rust:fft::tests` | Confirmed |
| Rhythm result | `RhythmResult` | `RhythmResult` | public | identical | `FFTTests.swift` / `rust:fft::tests` | Confirmed |
| Rhythm-analysis namespace | `RhythmAnalysis` (enum) |(`fft::analyze` and `fft::analyze_fingerprints` free fns) | public | Swift enum namespace / Rust free fn (no type) | `FFTTests.swift` / `rust:fft::tests` | Confirmed |
| Eigenvalue centrality namespace | `EigenvalueCentrality` (enum) | `EigenvalueCentrality` (unit struct) | public | Swift enum namespace / Rust unit-struct namespace | `EigenvalueCentralityTests.swift`, `EigenvalueCentralityDirectedTests.swift` / `rust:eigenvalue_centrality::tests` | Confirmed |
| SplitMix64 RNG | `SplitMix64` | `SplitMix64` | public | identical (deterministic seed) | `RandomWalksTests.swift` / `rust:random_walks::tests` | Confirmed |
| Random-walks namespace | `RandomWalks` (enum) | `RandomWalks` (unit struct) | public | Swift enum namespace / Rust unit-struct namespace; Swift precondition / Rust panic | `RandomWalksTests.swift`, `RandomWalksDomainTests.swift` / `rust:random_walks::tests` | Confirmed |
| RowId walk (restart) | `RandomWalks.walkWithRestart(seed:steps:restartProbability:rngSeed:adjacency:)` → `[RowId:Int]` | `RandomWalks::walk_with_restart(seed, steps, restart_probability, rng_seed, adjacency)` → `HashMap<RowId,u64>` | public both | Swift `[RowId:[RowId]]` adjacency / Rust `&HashMap<RowId,Vec<RowId>>`; same SplitMix64 PRNG; visit counts: Swift `Int` / Rust `u64`; RNG seed derived by caller via FNV hash64 | `RandomWalksTests.swift` (WR-1..5) / `rust:random_walks::tests` (WR-1..5) | Confirmed |
| Lattice anchor (string) | `LatticeAnchorStr` | `LatticeAnchorStr` | public | identical | `LatticeDistanceTests.swift` / `rust:lattice_distance::tests` | Confirmed |
| UDC tree distance namespace | `UDCTreeDistance` (enum) | `UDCTreeDistance` (unit struct) | public | Swift enum namespace / Rust unit-struct namespace | `LatticeDistanceTests.swift` / `rust:lattice_distance::tests` | Confirmed |
| Wikidata adjacency provider | `WikidataAdjacencyProvider` (protocol) | `WikidataAdjacencyProvider` (trait) | public | Swift protocol / Rust trait | `LatticeDistanceTests.swift` / `rust:lattice_distance::tests` | Confirmed |
| Lattice distance namespace | `LatticeDistance` (enum) | `LatticeDistance` (unit struct) | public | Swift enum namespace / Rust unit-struct namespace; the hashed-anchor `distance(_:_:)` and `isInSubtree(_:of:)` are Swift-only | `LatticeDistanceTests.swift` / `rust:lattice_distance::tests` | Confirmed |
| Wikidata graph distance namespace | `WikidataGraphDistance` (enum) | `WikidataGraphDistance` (unit struct) | public | Swift enum namespace / Rust unit-struct namespace | `LatticeDistanceTests.swift` / `rust:lattice_distance::tests` | Confirmed |
| Composite distance namespace | `CompositeDistance` (enum) | `CompositeDistance` (unit struct) | public | Swift enum namespace / Rust unit-struct namespace | `CompositeDistanceTests.swift` / `rust:composite_distance::tests` | Confirmed |
| Stream-source flag | `StreamSourceFlag` (enum: UInt8) | `StreamSourceFlag` (enum) | public | identical (Rust drops explicit discriminants). As built, Rust keeps the same explicit single-bit discriminants; its variants are spelled `HealthKit`, `CoreLocation`, `EventKit`, `ScreenTime`, `SystemTelemetry`, `LatticeLookup` | `FeatureExtractorsTests.swift` / `rust:feature_extractors::tests` | Confirmed |
| Ambient sample row | `AmbientSampleRow` | `AmbientSampleRow` | public | snake_case fields; Swift `lattice: LatticeAnchor` / Rust `lattice_udc: String`; Swift `rowId: RowId` / Rust `row_id: u128`; Swift `payload: Data` / Rust `Vec<u8>` | `FeatureExtractorsTests.swift` / `rust:feature_extractors::tests` | Confirmed |
| HealthKit sample | `HealthKitSample` | `HealthKitSample` | public | identical | `FeatureExtractorsTests.swift` / `rust:feature_extractors::tests` | Confirmed |
| CoreLocation sample | `CoreLocationSample` | `CoreLocationSample` | public | identical | `FeatureExtractorsTests.swift` / `rust:feature_extractors::tests` | Confirmed |
| EventKit sample | `EventKitSample` | `EventKitSample` | public | identical | `FeatureExtractorsTests.swift` / `rust:feature_extractors::tests` | Confirmed |
| ScreenTime sample | `ScreenTimeSample` | `ScreenTimeSample` | public | identical | `FeatureExtractorsTests.swift` / `rust:feature_extractors::tests` | Confirmed |
| SystemTelemetry sample | `SystemTelemetrySample` | `SystemTelemetrySample` | public | identical | `FeatureExtractorsTests.swift` / `rust:feature_extractors::tests` | Confirmed |
| CoreLocation extractor | `CoreLocationExtractor` | `CoreLocationExtractor<'a>` | public | identical (Rust borrows via lifetime) | `FeatureExtractorsTests.swift` / `rust:feature_extractors::tests` | Confirmed |
| EventKit extractor | `EventKitExtractor` | `EventKitExtractor<'a>` | public | identical (Rust borrows via lifetime) | `FeatureExtractorsTests.swift` / `rust:feature_extractors::tests` | Confirmed |
| HealthKit extractor | `HealthKitExtractor` | `HealthKitExtractor<'a>` | public | identical (Rust borrows via lifetime) | `FeatureExtractorsTests.swift` / `rust:feature_extractors::tests` | Confirmed |
| ScreenTime extractor | `ScreenTimeExtractor` | `ScreenTimeExtractor<'a>` | public | identical (Rust borrows via lifetime) | `FeatureExtractorsTests.swift` / `rust:feature_extractors::tests` | Confirmed |
| SystemTelemetry extractor | `SystemTelemetryExtractor` | `SystemTelemetryExtractor<'a>` | public | identical (Rust borrows via lifetime) | `FeatureExtractorsTests.swift` / `rust:feature_extractors::tests` | Confirmed |
| Float SimHash namespace | `FloatSimHash` (enum) |(`float_simhash::project`, `float_simhash::project_batch` and `float_simhash::planes` free fns) | public | Swift enum namespace / Rust free fn (no type) | `FloatSimHashTests.swift`, `FloatSimHashBatchTests.swift` / `rust:float_simhash::tests`, `rust:tests/float_simhash_batch.rs` | Confirmed |
| Row-lite summary | `RowLite` | `RowLite` | public | identical | `MomentSummaryTests.swift` / `rust:moment_summary::tests` | Confirmed |
| Moment-summary namespace | `MomentSummary` (enum) | `MomentSummary` (unit struct) | public | Swift enum namespace / Rust unit-struct namespace | `MomentSummaryTests.swift` / `rust:moment_summary::tests` | Confirmed |
| Partial-state recall namespace | `PartialStateRecall` (enum) | `PartialStateRecall` (unit struct) | public | Swift enum namespace / Rust unit-struct namespace | `PartialStateRecallTests.swift`, `PartialStateRecallValidationTests.swift` / `rust:partial_state_recall::tests` | Confirmed |
| Pairing nonce | `PairingNonce` | `PairingNonce` | public | Swift `[UInt8]` with a 32-byte precondition / Rust `[u8; 32]`; estate ids `UUID` / `[u8; 16]` | `PairingHandshakeTests.swift` / `rust:pairing::tests` | Confirmed |
| Pairing record | `PairingRecord` | `PairingRecord` | public | same fields (`dissolvedAt`, `lastSyncAt`, `isActive` in both); `peerEstate: UUID` / `peer_estate: [u8; 16]` | `PairingHandshakeTests.swift` / `rust:pairing::tests` | Confirmed |
| Pairing-handshake namespace | `PairingHandshake` (enum) | `PairingHandshake` (unit struct) | public | Swift enum namespace / Rust unit-struct namespace | `PairingHandshakeTests.swift` / `rust:pairing::tests` | Confirmed |
| Pairing audit payload | `PairingAuditPayload` (top-level) | `PairingAuditPayload` (flat) | public | Both top-level. `peerEstate: UUID` (Swift) / `peer_estate: [u8; 16]` (Rust): byte-equivalent. | `PairingHandshakeTests.swift` / `rust:pairing::tests` | Confirmed |
| Federation case | `FederationCase` (enum: UInt32) | `FederationCase` (enum) | public | identical: `household`/`fleet`/`industry` = 1/2/3 in both ports | `TierContributionFingerprintTests.swift` / `rust:tier_contribution::tests` | Confirmed |
| Tier contribution | `TierContribution` | `TierContribution` | public | same fields; `estateUUID: UUID` / `estate_uuid: [u8; 16]`; `encode` returns `Data` / `[u8; 64]` | `TierContributionFingerprintTests.swift` / `rust:tier_contribution::tests` | Confirmed |
| Tier-contribution fingerprint namespace | `TierContributionFingerprint` (enum) | `TierContributionFingerprint` (unit struct) | public | Swift enum namespace / Rust unit-struct namespace | `TierContributionFingerprintTests.swift` / `rust:tier_contribution::tests` | Confirmed |
| Target tier | `TargetTier` (enum: String) | `TargetTier` (enum) | public | identical (Rust drops raw values) | `TierAscendingQueryTests.swift` / `rust:tier_query::tests` | Confirmed |
| Peer response | `PeerResponse` | `PeerResponse` | public | identical | `TierAscendingQueryTests.swift` / `rust:tier_query::tests` | Confirmed |
| Tier-ascending query | `TierAscendingQuery` | `TierAscendingQuery` | public | identical | `TierAscendingQueryTests.swift` / `rust:tier_query::tests` | Confirmed |
| Tier-ascending query protocol namespace | `TierAscendingQueryProtocol` (enum) | `TierAscendingQueryProtocol` (unit struct) | public | Swift enum namespace / Rust unit-struct namespace; `computeLocal(query:dispatch:)` exists in Swift only (Rust parity gap) | `TierAscendingQueryTests.swift` / `rust:tier_query::tests` | Confirmed |
| Privacy ledger (DP accounting) | `PrivacyLedger` | `PrivacyLedger` | public | identical | `TierAscendingQueryTests.swift` / `rust:tier_query::tests` | Confirmed |
| Action-outcome key | `ActionOutcomeKey` | `ActionOutcomeKey` | public | identical (6-bit fields, < 64) | `ActionOutcomeMatrixTests.swift` / `rust:action_outcome::tests` | Confirmed |
| Action-outcome cell | `ActionOutcomeCell` | `ActionOutcomeCell` | public | Swift stored `successRate`/`wilsonLowerBound` / Rust methods. As built, the Swift members are computed properties, not stored | `ActionOutcomeMatrixTests.swift` / `rust:action_outcome::tests` | Confirmed |
| Action-outcome matrix | `ActionOutcomeMatrix` | `ActionOutcomeMatrix` | public | identical (Wilson-ranked topActions) | `ActionOutcomeMatrixTests.swift` / `rust:action_outcome::tests` | Confirmed |
| DP parameters | `DPParameters` | `DPParameters` | public | identical | `DPORReductionTests.swift` / `rust:dp_or_reduce::tests` | Confirmed |
| DP-OR reduction namespace | `DPORReduction` (enum) | `DPORReduction` (unit struct) | public | Swift enum namespace / Rust unit-struct namespace | `DPORReductionTests.swift` / `rust:dp_or_reduce::tests` | Confirmed |
| LLM calibration curve | `LLMCalibrationCurve` | `LLMCalibrationCurve` (mod `calibration`) | public | identical (Rust in `calibration` module) | `LLMCalibrationCurveTests.swift` / `rust:calibration::tests` | Confirmed |
| Information-theory namespace | `InformationTheory` (enum) | `InformationTheory` (unit struct) | public | Swift enum namespace / Rust unit-struct namespace | `InformationTheoryTests.swift`, `NormalizedMutualInformationGuardTests.swift` / `rust:info_theory::tests` | Confirmed |
| Window level | `WindowLevel` (enum: Int) | `WindowLevel` (enum) | public | identical (Rust drops discriminants) | `TemporalCompressionTests.swift` / `rust:temporal_compression::tests` | Confirmed |
| Temporal window | `TemporalWindow` | `TemporalWindow` | public | identical | `TemporalCompressionTests.swift` / `rust:temporal_compression::tests` | Confirmed |
| Temporal-compression namespace | `TemporalCompression` (enum) | `TemporalCompression` (unit struct) | public | Swift enum namespace / Rust unit-struct namespace | `TemporalCompressionTests.swift` / `rust:temporal_compression::tests` | Confirmed |
| Anomaly-detection namespace | `AnomalyDetection` (enum) | `AnomalyDetection` (unit struct) | public | Swift enum namespace / Rust unit-struct namespace | `AnomalyDetectionTests.swift` / `rust:anomaly::tests` | Confirmed |
| Community-detection namespace | `CommunityDetection` (enum) | `CommunityDetection` (unit struct) | public | Swift enum namespace / Rust unit-struct namespace | `CommunityDetectionTests.swift` / `rust:community_detection::tests` | Confirmed |
| Association-rule item | `Item` | `Item` (mod `association_rule_mining`) | public | identical (packed UInt16/u16 key) | `AssociationRuleMiningTests.swift` / `rust:association_rule_mining::tests` | Confirmed |
| Association rule | `AssociationRule` | `AssociationRule` | public | identical | `AssociationRuleMiningTests.swift` / `rust:association_rule_mining::tests` | Confirmed |
| Mining thresholds | `MiningThresholds` | `MiningThresholds` | public | identical | `AssociationRuleMiningTests.swift` / `rust:association_rule_mining::tests` | Confirmed |
| Row-audit value | `RowAuditValue` (enum) | `RowAuditValue` (enum, mod `row_attribute_view`) | public | identical (`bitmap`/`integer`/`null` → `Bitmap`/`Integer`/`Null`) | `RowAttributeViewTests.swift` / `rust:row_attribute_view::tests` | Confirmed |
| Row-audit entry | `RowAuditEntry` | `RowAuditEntry` | public | Swift `UUID` / Rust `u128` row id | `RowAttributeViewTests.swift` / `rust:row_attribute_view::tests` | Confirmed |
| Row-attribute view | `RowAttributeView` | `RowAttributeView` | public | identical (vocab cap 64, latest-HLC dedup) | `RowAttributeViewTests.swift` / `rust:row_attribute_view::tests` | Confirmed |
| Apriori thresholds | `AprioriThresholds` | `AprioriThresholds` (mod `apriori_mining`) | public | identical | `AprioriMiningTests.swift` / `rust:apriori_mining::tests` | Confirmed |
| Apriori rule | `AprioriRule` | `AprioriRule` | public | identical (Swift `evidenceCount: Int` / Rust `evidence_count: usize`) | `AprioriMiningTests.swift`, `AprioriMiningTieBreakTests.swift` / `rust:apriori_mining::tests` | Confirmed |
| Apriori-mining namespace | `AprioriMining` (enum) |(`apriori_mining::mine_apriori_rules` free fn) | public | Swift enum namespace / Rust free fn (no type) | `AprioriMiningTests.swift`, `AprioriMiningTieBreakTests.swift` / `rust:apriori_mining::tests` | Confirmed |
| Formal attribute | `FormalAttribute` | `FormalAttribute` (mod `formal_concept_analysis`) | public | identical (Comparable/Ord) | `FormalConceptAnalysisTests.swift` / `rust:formal_concept_analysis::tests` | Confirmed |
| Formal concept | `FormalConcept` | `FormalConcept` | public | identical (`stability: Double?` / `Option<f64>`) | `FormalConceptAnalysisTests.swift`, `FormalConceptStabilityTests.swift` / `rust:formal_concept_analysis::tests` | Confirmed |
| Formal context | `FormalContext` | `FormalContext` | public | Swift nested `RowID` typealias / Rust flat `RowId` type | `FormalConceptAnalysisTests.swift`, `FormalContextFromRowAttributeViewTests.swift` / `rust:formal_concept_analysis::tests` | Confirmed |
| Formal-context row id | `FormalContext.RowID` (nested typealias = UInt32) | `RowId` (flat `pub type RowId = u32`) | public | Swift nested typealias / Rust flat type alias | `FormalConceptAnalysisTests.swift` / `rust:formal_concept_analysis::tests` | Confirmed |
| Bounded concept miner | `BoundedConceptMiner` | `BoundedConceptMiner` | public | identical (Swift default-arg init / Rust `new` + `new_with_seed_mode`) | `FormalConceptAnalysisTests.swift`, `FormalConceptAnalysisMultiSeedTests.swift` / `rust:formal_concept_analysis::tests` | Confirmed |
| Stability estimator namespace | `StabilityEstimator` (enum) | `StabilityEstimator` (unit struct) | public | Swift enum namespace / Rust unit-struct namespace | `FormalConceptStabilityTests.swift` / `rust:formal_concept_analysis::tests` | Confirmed |
| Seed mode | `SeedMode` (enum) | `SeedMode` (enum) | public | identical (`single`/`multi` → `Single`/`Multi`) | `FormalConceptAnalysisMultiSeedTests.swift` / `rust:formal_concept_analysis::tests` | Confirmed |
| Cover delta | `CoverDelta` | `CoverDelta` | public | Swift `Set<FormalAttribute>` / Rust sorted `Vec` | `FormalConceptAnalysisCoverDeltasTests.swift` / `rust:formal_concept_analysis::tests` | Confirmed |
| Concept cover deltas | `ConceptCoverDeltas` | `ConceptCoverDeltas` | public | identical | `FormalConceptAnalysisCoverDeltasTests.swift` / `rust:formal_concept_analysis::tests` | Confirmed |
| Implication | `Implication` | `Implication` (mod `concept_implications`) | public | Swift `Set<FormalAttribute>` / Rust sorted `Vec` | `ConceptImplicationsTests.swift` / `rust:concept_implications::tests` | Confirmed |
| Concept implications | `ConceptImplications` | `ConceptImplications` | public | Swift `conceptImplications(over:context:…)` static / Rust `compute(context:…)` (no pre-mined arg) | `ConceptImplicationsTests.swift` / `rust:concept_implications::tests` | Confirmed |
| Temporal field coordinate | `TemporalFieldCoord` | `TemporalFieldCoord` | public | identical | `TemporalCausalityFoldTests.swift` / `rust:temporal_causality_fold::tests` | Confirmed |
| Temporal audit entry | `TemporalAuditEntry` | `TemporalAuditEntry` | public | identical | `TemporalCausalityFoldTests.swift` / `rust:temporal_causality_fold::tests` | Confirmed |
| Temporal causality key | `TemporalCausalityKey` | `TemporalCausalityKey` | public | identical | `TemporalCausalityFoldTests.swift` / `rust:temporal_causality_fold::tests` | Confirmed |
| Temporal-causality fold namespace | `TemporalCausalityFold` (enum) | `TemporalCausalityFold` (unit struct) | public | Swift enum namespace / Rust unit-struct namespace | `TemporalCausalityFoldTests.swift` / `rust:temporal_causality_fold::tests` | Confirmed |
| Temporal-causality fold result | `FoldResult` (named struct) | `FoldResult` (flat struct) | public | Both named structs. Fields: `deltas: [(TemporalCausalityKey, Int64)]` / `Vec<(TemporalCausalityKey, i64)>`, `newWatermark: HLC` / `new_watermark: HLC`, and `weightedDeltas: [TemporalCausalityKey: Double]` / `weighted_deltas: HashMap<TemporalCausalityKey, f64>`. Rust carries the decayed fold as `fold_with_decay`; Swift as extra `fold` parameters. | `TemporalCausalityFoldTests.swift` / `rust:temporal_causality_fold::tests` | Confirmed |
| NMF-DF² factorization | `NMFDoubleFrobeniusSquaredFactorization` (struct) | `NMFDoubleFrobeniusSquaredFactorization` (struct) | public | identical: `w: [Double]` / `Vec<f64>` (rows × rank, row-major), `h: [Double]` / `Vec<f64>` (rank × cols, row-major), `reconstructionError: Double` / `reconstruction_error: f64` (raw Frobenius², NOT RMS); production-gated (SubstrateML exposes the type; caller decides enablement) | `NMFDoubleFrobeniusSquaredTests.swift` / `rust:nmf_double_frobenius_squared::tests` | Confirmed |
| NMF-DF² namespace | `NMFDoubleFrobeniusSquared` (enum) | `NMFDoubleFrobeniusSquared` (unit struct) | public | Swift enum namespace / Rust unit-struct namespace; delegates to canonical f32 NMF internally | `NMFDoubleFrobeniusSquaredTests.swift` / `rust:nmf_double_frobenius_squared::tests` | Confirmed |
| Sampling namespace | `Sampling` (enum) | `sampling` (pub mod, no type) | public | Swift caseless `enum` groups static fns; Rust `pub mod sampling` exposes free fns. No Rust type named `Sampling`: a Swift namespace enum without a Rust type mirror (see § 7.2). | `SamplingTests.swift` / `rust:sampling (inline tests)` | Confirmed |
| VizGraph signal names | `VizGraphSignals` (enum-of-statics) | `VizGraphSignals` (`pub mod` consts) | public | Swift caseless enum of `static let` metric-name strings / Rust `pub mod` of `pub const` strings: same five names (`community.assignment`, `centrality.score`, `nmf.factor`, `anomaly.flag`, `edge.decayed_weight`) | `VizGraphSignalsTests.swift` / `rust:viz_graph_signals_tests` | Confirmed |
| SVD result | `SVDResult` | `SvdResult` | public | Swift `U/Vt` (CamelCase) / Rust `u/vt` (snake_case); `[[Float]]`/`Vec<Vec<f32>>`, `[Float]`/`Vec<f32>`; identical field semantics | `JacobiSVDTests.swift` / `rust:svd::tests` | Confirmed |
| Jacobi SVD namespace | `JacobiSVD` (enum) | `JacobiSvd` (unit struct) | public | Swift enum namespace / Rust unit-struct namespace; `decompose` + `tournamentRounds` in both; Swift precondition / Rust panic; `sweeps` default 30 pinned in both | `JacobiSVDTests.swift` / `rust:svd::tests` | Confirmed |
| Distillation feature type | `DistillationFeatureType` (enum: String) | `DistillationFeatureType` (enum) | public | Identical cases (`entity/relation/temporal/numerical`); raw String values in Swift (`ENT`/`REL`/`TMP`/`NUM`); `decay_lambda()` method in both | `TypedDecayWeightingTests.swift` / `rust:typed_decay_weighting::tests` | Confirmed |
| Typed decay weighting namespace | `TypedDecayWeighting` (enum) | `TypedDecayWeighting` (unit struct) | public | Swift `[Date]` timestamps / Rust `&[f64]` epoch seconds (semantic equivalent); `weight` and `weightedDocFrequency`/`weighted_doc_frequency` in both | `TypedDecayWeightingTests.swift` / `rust:typed_decay_weighting::tests` | Confirmed |
| Delta type | `DeltaType` (enum: String) | `DeltaType` (enum) | public | Identical cases; raw String values (`STATIC`/`CONVERGENT`/`MONOTONE`/`OSCILLATING`/`DIVERGENT`) in Swift | `DeltaFeatureExtractorTests.swift` / `rust:delta_feature_extractor::tests` | Confirmed |
| Delta analysis | `DeltaAnalysis` | `DeltaAnalysis` | public | Identical fields (snake_case Rust); sequence timestamps `Date` (Swift) vs `f64` epoch seconds (Rust): boundary adaptation | `DeltaFeatureExtractorTests.swift` / `rust:delta_feature_extractor::tests` | Confirmed |
| Delta feature extractor namespace | `DeltaFeatureExtractor` (enum) | `DeltaFeatureExtractor` (unit struct) | public | Swift enum namespace / Rust unit-struct namespace; `analyzeCategorical`/`analyzeNumerical` in both; `Date` vs `f64` timestamp boundary (see § 7.2) | `DeltaFeatureExtractorTests.swift` / `rust:delta_feature_extractor::tests` | Confirmed |
| Extracted feature | `ExtractedFeature` | `ExtractedFeature` | public | Identical fields (Swift `type: DistillationFeatureType` / Rust `feature_type`); `display` defaults to `value` | `DistillationScorerTests.swift` / `rust:distillation_scorer::tests` | Confirmed |
| Distillation SNR | `DistillationSNR` | `DistillationSNR` | public | Identical fields (snake_case Rust); `readyToDistill`/`ready_to_distill` (snr ≥ 2.0) | `DistillationScorerTests.swift` / `rust:distillation_scorer::tests` | Confirmed |
| Feature graph | `FeatureGraph` | `FeatureGraph` | public | Identical fields; `components: [[Int]]` / `Vec<Vec<usize>>` sorted by total weighted df desc | `DistillationScorerTests.swift` / `rust:distillation_scorer::tests` | Confirmed |
| Distillation scorer namespace | `DistillationScorer` (enum) | `DistillationScorer` (unit struct) | public | Swift enum namespace / Rust unit-struct namespace; all seven public methods present in both | `DistillationScorerTests.swift` / `rust:distillation_scorer::tests` | Confirmed |
| Distillation input | `DistillationInput` | `DistillationInput` | public | `memoryTimestamps: [Date]?` (Swift) / `memory_timestamps: Option<Vec<f64>>` (Rust) epoch seconds: semantically equivalent; all other fields identical | `DistillationPipelineTests.swift` / `rust:distillation_pipeline::tests` | Confirmed |
| Distillation output | `DistillationOutput` | `DistillationOutput` | public | Identical fields (snake_case Rust); `featureFingerprint`/`feature_fingerprint: Fingerprint256`; the text field is `distilledText` / `distilled_text` (no `drawerContent`) | `DistillationPipelineTests.swift` / `rust:distillation_pipeline::tests` | Confirmed |
| Distilled header | `DistilledHeader` | `DistilledHeader` | public | Identical fields; `parse`/`parse` static method returns `Optional`/`Option`. As built, neither port defines this type | `DistillationConformanceTests.swift` / `rust:distillation_pipeline::tests` | Confirmed |
| Distillation pipeline namespace | `DistillationPipeline` (enum) | `DistillationPipeline` (unit struct) | public | Swift `FeatureExtractor` is `@Sendable` closure / Rust `FeatureExtractor` is fn pointer (see § 7.2); `featureSimHashSeed`/`FEATURE_SIM_HASH_SEED` identical; `run` in both; Swift `renderLimits:` parameter / Rust `run_with_rendering` and the `limits` argument of `run` | `DistillationPipelineTests.swift`, `DistillationConformanceTests.swift` / `rust:distillation_pipeline::tests` | Confirmed |
| Conflict cue kind | `ConflictCueKind` (enum: String) | `ConflictCueKind` (enum) | public | Identical cases (including `wordExclusion` / `WordExclusion`); `as_str()` method in Rust (Swift uses `rawValue`); `contradictionTier: Int?` / `contradiction_tier() -> Option<u8>` | `ConflictCueTests.swift` / `rust:conflict_cue::tests` | Confirmed |
| Conflict cue result | `ConflictCueResult` | `ConflictCueResult` | public | Identical fields | `ConflictCueTests.swift` / `rust:conflict_cue::tests` | Confirmed |
| Conflict cue namespace | `ConflictCue` (enum) |(free fns in `conflict_cue` mod) | public | Swift enum namespace / Rust free fn; `strongThreshold`/`STRONG_THRESHOLD` = 0.70, `borderlineThreshold`/`BORDERLINE_THRESHOLD` = 0.45; bit-identical `evaluate` results | `ConflictCueTests.swift` / `rust:conflict_cue::tests` | Confirmed |
| Directed pair count (PPMI) | `DirectedPairCount` | `DirectedPairCount` | public | identical (UInt64 / u64 count) | `PPMIConformanceTests.swift` / `tests/ppmi_conformance.rs` | Confirmed |
| PPMI request | `PPMIRequest` | `PPMIRequest` | public | identical (`workLimit` / `work_limit`) | `PPMIConformanceTests.swift` / `tests/ppmi_conformance.rs` | Confirmed |
| PPMI neighbour | `PPMINeighbour` | `PPMINeighbour` | public | identical | `PPMIConformanceTests.swift` / `tests/ppmi_conformance.rs` | Confirmed |
| PPMI result | `PPMIResult` | `PPMIResult` | public | identical | `PPMIConformanceTests.swift` / `tests/ppmi_conformance.rs` | Confirmed |
| PPMI error | `PPMIError` (Error) | `PPMIError` (enum) | public | Swift thrown / Rust `Result` error | `PPMIConformanceTests.swift` / `tests/ppmi_conformance.rs` | Confirmed |
| PPMI namespace | `PPMI` (enum) | (`ppmi::neighbours` / `ppmi::encode` free fns) | public | Swift enum namespace / Rust free fns | `PPMIConformanceTests.swift` / `tests/ppmi_conformance.rs` | Confirmed |
| Cohesion roster | `CohesionRoster` | `CohesionRoster` | public | Swift nested `CohesionRoster.Entry` / Rust flat `RosterEntry`; `scale` / `SCALE` = 1 << 24 | `CohesionRosterTests.swift` / `tests/cohesion_roster_tests.rs` | Confirmed |
| Content fingerprint | `ContentFingerprint` (enum) | (`content_fingerprint` pub mod free fns) | public | Swift enum namespace / Rust free fns; `blockSalts` / `BLOCK_SALTS` | `ContentFingerprintTests.swift` / `tests/content_fingerprint_tests.rs` | Confirmed |
| Jacobi SVD cancellation | `JacobiSVDCancelled` (Error) | `JacobiSvdCancelled` (unit struct) | public | Swift thrown / Rust `Err` | `SEC03CancellationTests.swift` / `rust:svd::tests` | Confirmed |
| ln 2 constant | `Double.ln2` (extension) | (uses `std::f64::consts::LN_2`) | public | Swift-only extension constant | exercised through `MatrixDecayTests.swift` | Confirmed |
| Crate version marker | (none) | `VERSION` (`pub const &str`) | public | Rust-only marker string `"1.0.0-skeleton"`; no Swift counterpart | (none) | Confirmed |
| Ambient payload encoder | `encodePayload(_:)` (internal) | `feature_extractors::encode_payload` | Rust public / Swift internal | visibility asymmetry | `FeatureExtractorsTests.swift` / `rust:feature_extractors::tests` (both through extractor payloads) | Confirmed |
| Typed conflict value | `TypedConflictValue` (enum) | `TypedConflictValue` (enum) | public | Swift `string` / Rust `NormalizedString`; date components `Int` / `i32`,`u8`; version `[Int]` / `Vec<u32>`; identical `canonicalBytes` | `ConflictProjectionGoldenTests.swift` / `tests/conflict_projection_golden.rs` | Confirmed |
| Temporal basis | `TemporalBasis` (enum) | `TemporalBasis` (enum) | public | identical (`overlaps` returns `Bool?` / `Option<bool>`) | `ConflictProjectionGoldenTests.swift` / `tests/conflict_projection_golden.rs` | Confirmed |
| Conflict claim status | `ConflictClaimStatus` (enum: String) | `ConflictClaimStatus` (enum) | public | identical cases | `ConflictProjectionGoldenTests.swift` / `tests/conflict_projection_golden.rs` | Confirmed |
| Conflict signature | `ConflictSignature` | `ConflictSignature` | public | identical fields; `ruleVersion: Int` / `rule_version: u32`; `stableID` property / `stable_id()` method | `ConflictProjectionGoldenTests.swift` / `tests/conflict_projection_golden.rs` | Confirmed |
| Conflict identity helpers | (internal `ConflictIdentity`) | `sha256_hex`, `pair_id` | Rust public / Swift internal | visibility asymmetry; same digests | `ConflictProjectionGoldenTests.swift` / `tests/conflict_projection_golden.rs` | Confirmed |
| Conflict reason | `ConflictReason` (enum: String) | `ConflictReason` (enum) | public | identical spellings (`rawValue` / `as_str()`) | `ConflictProjectionGoldenTests.swift` / `tests/conflict_projection_golden.rs` | Confirmed |
| Conflict cardinality | `ConflictCardinality` | `ConflictCardinality` | public | identical cases | `ConflictProjectionGoldenTests.swift` / `tests/conflict_projection_golden.rs` | Confirmed |
| Conflict rule | `ConflictRule` | `ConflictRule` | public | Swift has `aliases` and a closure normalizer / Rust has no `aliases` and a `fn` pointer | `ConflictProjectionGoldenTests.swift` / `tests/conflict_projection_golden.rs` | Confirmed |
| Conflict rule registry | `ConflictRuleRegistry` | `ConflictRuleRegistry` | public | `unknownRuleID` static / module `UNKNOWN_RULE_ID`; `v01` static / `v01()` | `ConflictProjectionGoldenTests.swift` / `tests/conflict_projection_golden.rs` | Confirmed |
| Conflict normalizers | `ConflictNormalize` (enum) | `normalize` (pub mod) | public | shared `collapse`/`enumToken`/`dimensionKey`/`duration`; Swift `isoDate`, `usdDecimal` / Rust one function per dimension | `ConflictProjectionOverflowTests.swift` / `tests/conflict_projection_overflow.rs` | Confirmed |
| Conflict outcome kind | `ConflictOutcomeKind` (enum: String) | `ConflictOutcomeKind` (enum) | public | identical spellings | `ConflictProjectionGoldenTests.swift` / `tests/conflict_projection_golden.rs` | Confirmed |
| Conflict outcome | `ConflictOutcome` | `ConflictOutcome` | public | identical fields; `coordinateDigest` property / `coordinate_digest()` method | `ConflictProjectionGoldenTests.swift` / `tests/conflict_projection_golden.rs` | Confirmed |
| Conflict evaluator | `ConflictEvaluator.evaluate` (enum static) | `conflict_projection::evaluate` (free fn) | public | Swift `acceptedSupersession` defaults to `false` / Rust explicit | `ConflictProjectionGoldenTests.swift` / `tests/conflict_projection_golden.rs` | Confirmed |
| Meeting-decision extractor id | `meetingDecisionExtractorID` | `MEETING_DECISION_EXTRACTOR_ID` | public | identical value `dcp-meeting-v1` | `MeetingDecisionExtractorTests.swift` / `rust:meeting_decision_extractor::tests` | Confirmed |
| Decision reject reason | `DecisionRejectReason` (enum: String) | `DecisionRejectReason` (enum) | public | identical spellings (`rawValue` / `as_str()`) | `MeetingDecisionExtractorTests.swift` / `rust:meeting_decision_extractor::tests` | Confirmed |
| Extracted decision | `ExtractedDecision` | `ExtractedDecision` | public | identical fields; `line: Int` / `usize` | `MeetingDecisionExtractorTests.swift` / `rust:meeting_decision_extractor::tests` | Confirmed |
| Rejected decision line | `RejectedDecisionLine` | `RejectedDecisionLine` | public | identical | `MeetingDecisionExtractorTests.swift` / `rust:meeting_decision_extractor::tests` | Confirmed |
| Meeting decision extraction | `MeetingDecisionExtraction` | `MeetingDecisionExtraction` | public | identical | `MeetingDecisionExtractorTests.swift` / `rust:meeting_decision_extractor::tests` | Confirmed |
| Meeting-decision extractor | `MeetingDecisionExtractor.extract` (enum static) | `meeting_decision_extractor::extract` (free fn) | public | Swift enum namespace / Rust free fn | `MeetingDecisionExtractorTests.swift` / `rust:meeting_decision_extractor::tests` | Confirmed |
| Token compaction | `TokenCompaction` (enum) | (`token_compaction` free fns) | public | `compact` and `estimateTokenCount` (`Int64` / `i64`) in both; Rust also exposes `normalize_unicode_punctuation` and `recapitalize_sentences`, internal in Swift | `TokenCompactionConformanceTests.swift`, `TokenCompactionTests.swift` / `tests/token_compaction_conformance.rs` | Confirmed |

### § 7.2: Notes on apparent asymmetries (verified non-drift)

- **Swift namespace enums with no Rust type** (`MatrixDecay`, `FFT`,
  `RhythmAnalysis`, `FloatSimHash`, `AprioriMining`):
  Swift groups the static functions under an empty `enum`; Rust exposes the
  same calls as module-level `pub fn`s (and `DecayHalfLives` as a `pub mod`
  of constants). No Rust top-level *type* is created. Behavior is bound by
  the shared conformance suites cited above: not drift. (The five
  ambient-source extractors are concrete structs in both ports: there is
  no `FeatureExtractors` Interface type.)
- **Rust unit-struct namespaces** (`AuditLogFold`, `NMFAlternatingLeastSquares`,
  `EigenvalueCentrality`, `RandomWalks`, `UDCTreeDistance`, `LatticeDistance`,
  `WikidataGraphDistance`, `CompositeDistance`, `MomentSummary`,
  `PartialStateRecall`, `PairingHandshake`, `TierContributionFingerprint`,
  `TierAscendingQueryProtocol`, `DPORReduction`, `InformationTheory`,
  `TemporalCompression`, `AnomalyDetection`, `CommunityDetection`,
  `StabilityEstimator`, `TemporalCausalityFold`): Rust names the namespace as
  `pub struct X;` with an `impl X`; Swift uses `enum X`. Same call surface.
- **Metric-name namespace as PascalCase `pub mod`** (`VizGraphSignals`):
  the VizGraph telemetry metric names ship as a Swift caseless `enum` of
  `static let` strings and a Rust `pub mod VizGraphSignals` of `pub const`
  strings. The Rust module is deliberately PascalCase (not the usual
  snake_case) so call sites read `VizGraphSignals::COMMUNITY_ASSIGNMENT`,
  mirroring Swift `VizGraphSignals.communityAssignment`. Same five names,
  same string values: a namespace-as-type concept, not drift. (This is the
  one PascalCase `pub mod` in the tree; the lowercase `decay::half_lives`
  above is the ordinary-module variant paired with Swift `DecayHalfLives`.)
- **`FoldResult`** is `public struct FoldResult` in both Swift and Rust:
  both named, both flat, same field set.
- **`PairingAuditPayload`** is top-level in both Swift and Rust.
  `peerEstate: UUID` (Swift) vs `peer_estate: [u8; 16]` (Rust) are
  byte-equivalent (UUID is 16-byte big-endian).
- **`RowId`** (FCA-local, `formal_concept_analysis.rs`): flat Rust `pub type RowId = u32`
  vs nested Swift `FormalContext.RowID = UInt32`. This is a scoping choice:
  Rust module-scoping already isolates the FCA-local index, while Swift must
  nest to avoid collision with LocusKit's module-level `RowID = String`. This
  is a scoping convention, not contract drift.
- **No platform-bound types** exist in SubstrateML. The package is pure
  cold-path math/CRDT with no Metal/BNNS/CoreML/CloudKit/Keychain surface;
  every concept has a real counterpart in both ports.
- **`ConflictCue` (Swift namespace enum) has no Rust named type.** `evaluate`
  is a free function at `conflict_cue` module level; the threshold constants
  are module-level `pub const`. This is the same pattern as `FloatSimHash`,
  `FFT`, `RhythmAnalysis`, and `AprioriMining`.
- **Timestamp types in distillation and delta-feature types:** Swift uses
  `Date` for `DistillationInput.memoryTimestamps`, `DeltaFeatureExtractor`
  sequence timestamps, and `TypedDecayWeighting.weightedDocFrequency`. The
  Rust ports use `f64` epoch seconds at those boundaries. Semantics are
  identical; the boundary adapter converts at the kit interface.
- **`DistillationPipeline.FeatureExtractor`** is `@Sendable (String,
  DistillationFeatureType) -> [ExtractedFeature]` in Swift (a closure type);
  in Rust it is `pub type FeatureExtractor = fn(&str, DistillationFeatureType)
  -> Vec<ExtractedFeature>` (a plain fn pointer). Behavior is equivalent for
  stateless extractors (the only kind the pipeline uses).
- **More Swift namespaces without a Rust type.** `ContentFingerprint`,
  `ShingleSimilarity`, `Sampling`, `PPMI`, `TokenCompaction`,
  `ConflictEvaluator`, `MeetingDecisionExtractor` and `ConflictNormalize`
  are caseless Swift enums; Rust exposes the same calls as module-level
  functions (`conflict_projection::evaluate`,
  `meeting_decision_extractor::extract`, `conflict_projection::normalize::*`
  and so on).
- **Estate and row identifiers.** The `u128`-for-`UUID` idiom holds for
  `RowAuditEntry`, `RowAttributeView` and the ambient extractors. The
  federation modules (`pairing`, `tier_contribution`, `tier_query`) carry
  estates as raw `[u8; 16]`, and `audit_log_fold`, `partial_state_recall`,
  `bradley_terry` and `random_walks` use the `substrate_types::RowId`
  newtype over `u128`. All are byte-equivalent to the Swift `UUID`.
- **Visibility asymmetries.** Some helpers are `pub` in Rust and internal in
  Swift: `token_compaction::{normalize_unicode_punctuation,
  recapitalize_sentences}`, `conflict_projection::{sha256_hex, pair_id}`,
  `DPORReduction::laplace_noise`, `feature_extractors::encode_payload`, and
  the `NMFAlternatingLeastSquares` matrix helpers. They are not part of the
  shared contract.
- **`SVDResult` / `SvdResult`** naming: Rust uses all-lowercase `u`, `vt`,
  `singular_values` while Swift uses `U`, `Vt`, `singularValues`. Both carry
  row-major `Float`/`f32` nested arrays for the singular-vector matrices.

### § 7.3: Cross-module type bindings

The following types are 1:1 across ports; Rust idioms differ (snake_case,
`Vec` for Swift arrays, `u128` for Swift `UUID`, `Option` for Swift
optionals).

#### Audit-projection types

| Swift | Rust module | Rust type/fn | Notes |
|---|---|---|---|
| `RowAuditValue` | `row_attribute_view` | `pub enum RowAuditValue` | `Bitmap(u64)`, `Integer(i64)`, `Null` |
| `RowAuditEntry` | `row_attribute_view` | `pub struct RowAuditEntry` | `row_id: u128` mirrors Swift `UUID`; `hlc: HLC` from `substrate_types` |
| `RowAttributeView` | `row_attribute_view` | `pub struct RowAttributeView` | `attributes: Vec<(u8, u8)>` sorted ascending |
| `RowAttributeView.from(auditEntries:)` | `row_attribute_view` | `RowAttributeView::from(audit_entries: &[RowAuditEntry])` | Same algorithm: vocab cap 64, latest-HLC dedup, sorted output by (tier, row_id UUID string) |

#### Recall vocabulary

`tier_query.rs` uses the canonical recall vocabulary from `substrate_types`,
which mirrors the Swift vocabulary in `SubstrateTypes/RecallTypes.swift`.

| Swift (SubstrateTypes) | Rust (`substrate_types`) | Notes |
|---|---|---|
| `RecallScore` | `RecallScore` | `row_id: RowId` (newtype `u128`), `score: f32` |
| `RecallResult` | `RecallResult` | `rows`, `breakdown: DistanceBreakdown`, `confidence_interval: Option<(f32,f32)>`, `primitive_name` |
| `DistanceBreakdown` | `DistanceBreakdown` | Four `f32` contributions; `ZERO` constant |
| `RowProjection` | `RowProjection` | `row_id`, `capture_hlc`, `fingerprint`, `lattice`, `bitmaps: (u64,u64,u64)`, `row_state: u8` |

`TierAscendingQuery`, `PeerResponse`, `TierAscendingQueryProtocol`, and
`PrivacyLedger` in `tier_query.rs` use `RecallResult` and `RecallScore`
from `substrate_types` throughout.

#### HLC

`temporal_causality_fold.rs` uses the canonical `substrate_types::HLC`
across module boundaries. The canonical `HLC` fields are
`physical_time: i64`, `logical_count: i32`, `node_id: i32`.

## § 8: VizGraph telemetry interface

SPEC § 8.

### `VizGraphSignals` (new)

Canonical metric name constants for the five VizGraph telemetry signals.
Both ports define the same string constants; use these at every call site
to prevent typos from producing orphaned metrics.

```swift
// VizGraphSignals.swift
public enum VizGraphSignals {
    public static let communityAssignment: String  // "community.assignment"
    public static let centralityScore: String       // "centrality.score"
    public static let nmfFactor: String             // "nmf.factor"
    public static let anomalyFlag: String           // "anomaly.flag"
    public static let edgeDecayedWeight: String     // "edge.decayed_weight"
}
```

```rust
// viz_graph_signals.rs
pub mod VizGraphSignals {
    pub const COMMUNITY_ASSIGNMENT: &str;   // "community.assignment"
    pub const CENTRALITY_SCORE: &str;       // "centrality.score"
    pub const NMF_FACTOR: &str;             // "nmf.factor"
    pub const ANOMALY_FLAG: &str;           // "anomaly.flag"
    pub const EDGE_DECAYED_WEIGHT: &str;    // "edge.decayed_weight"
}
```

### Updated algorithm signatures

The following algorithms gained two optional/trailing parameters for
VizGraph telemetry. The `estate` and `ts` parameters are forwarded
directly to the IntellectusLib emit; they do not alter the algorithm's
computation.

**Swift**: all parameters have default values (`estate: String = ""`,
`ts: Double = 0`), so existing callers require no changes. As built, that
holds for `NMFAlternatingLeastSquares.factorize`, both `AnomalyDetection`
rolling functions and `MatrixDecay.apply`; `CommunityDetection.detect`,
`CommunityDetection.detectFull` and `EigenvalueCentrality.compute` declare
`estate: String` and `ts: Double` with no default, so every caller passes
them.

**Rust**: parameters are positional (`estate: &str`, `ts: f64`).
Internal callers were updated to pass `"", 0.0`.

| Algorithm | New Swift parameters | New Rust parameters |
|---|---|---|
| `CommunityDetection.detect` | `estate: String = ""`, `ts: Double = 0`. As built: no default (CommunityDetection.swift:105-106) | `estate: &str`, `ts: f64` |
| `CommunityDetection.detectFull` | As built: `estate: String`, `ts: Double`, no default (CommunityDetection.swift:161-162) | `estate: &str`, `ts: f64` |
| `EigenvalueCentrality.compute` | `estate: String = ""`, `ts: Double = 0`. As built: no default (EigenvalueCentrality.swift:96-97) | `estate: &str`, `ts: f64` |
| `NMFAlternatingLeastSquares.factorize` | `estate: String = ""`, `ts: Double = 0` | `estate: &str`, `ts: f64` |
| `AnomalyDetection.rollingZScore` | `estate: String = ""`, `ts: Double = 0` | `estate: &str`, `ts: f64` |
| `AnomalyDetection.rollingModifiedZScore` | `estate: String = ""`, `ts: Double = 0` | `estate: &str`, `ts: f64` |
| `MatrixDecay.apply(to:nowSeconds:)` | `estate: String = ""`, `ts: Double = 0` | `estate: &str`, `ts: f64` |

### Dependency change

`Package.swift`: `IntellectusLib` added to SubstrateML target and test
target dependencies (authority: `the package-dependency rule`).

`Cargo.toml`: `intellectus-lib = { path = "../../IntellectusLib/rust" }` added.

## Security repair contract

### Cancellable Jacobi decomposition

Swift `JacobiSVD.decompose(A:rank:sweeps:shouldCancel:) throws -> SVDResult`
and Rust `JacobiSvd::decompose_cancellable(a, rank, sweeps, should_cancel)
-> Result<SvdResult, JacobiSvdCancelled>` check cancellation before allocation,
before each sweep, between tournament rounds, and before result construction.
Swift throws `JacobiSVDCancelled`. A cancelled operation returns no partial
factors. The existing non-cancellable entry points use the same arithmetic.
