---
title: CrossEncoder Interface
version: 1.10.3
status: accepted-1.1-target
date: 2026-12-23
description: "Public API surface of the retrieval-time cross encoder across CorpusKit, its providers and GeniusLocusKit, the signatures that satisfy CROSSENCODER_SPEC.md."
spec_type: encoder
authors: MOOTx01 maintainers
languages: [swift, rust]
relates_to:
  - docs/reference/CROSSENCODER_SPEC.md
---

# CrossEncoder Interface

## § 1: Package layout

**Swift:**

- `packages/kits/CorpusKit/Sources/CorpusKit/Encoder/CrossEncoderProfile.swift`, `CrossEncoderEffort.swift`, `PairScorer.swift`, `PairInference.swift`, `ProviderPairScorer.swift`, `RerankDirective.swift`, `ComputePlacement.swift`: contract
- `packages/kits/CorpusKit/Sources/CorpusKitProviders/Encoder/WordPieceTokenizer+Tokenize.swift` (`tokenizePair`), `CoreAIPairInference.swift`, `CoreAIEntrypointModel.swift`, `EngineLoadPolicy.swift` and `EngineLoadPolicy+Load.swift` (load policy), `ShapeLadder.swift` (`ShapeLadder`), `PairScorerFactory.swift`; `packages/kits/CorpusKit/Sources/CorpusKitProviders/ModelDirectoryResolver.swift` (profile entry): runtime
- `packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/RecallDirector/CrossEncoderStage.swift`, `GLKRecallRequest.swift`, `GLKRecallResult.swift`, `GeniusLocusKit+recall.swift` (insertion); `packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/GeniusLocusKit+CrossEncoderLimits.swift` (limits), `GeniusLocusKit+registerPairScorer.swift` (registry), `GeniusLocusKit+scoreCrossColumn.swift` (column scorer), `CrossEncoderLifecycle.swift` (lifecycle): stage
- Tests: `packages/kits/CorpusKit/Tests/CorpusKitTests/PairScorerTests.swift`, `CrossEncoderProfileTests.swift`, `RerankDirectiveTests.swift`, `PairTokenizerTests.swift`, `PairScorerFactoryTests.swift`, `CrossEncoderEffortTests.swift`; `packages/kits/GeniusLocusKit/Tests/GeniusLocusKitTests/CrossEncoderStageTests.swift`, `EncoderActivationTests.swift` (lifecycle), `CrossEncoderPoolPickTests.swift` (pool pick)

**Rust:**

- `packages/kits/CorpusKit/rust/src/encoder/cross_encoder_profile.rs` (+ `cross_encoder_profile/cross_encoder_profile_impl.rs`), `cross_encoder_profile/cross_encoder_effort.rs` (`CrossEncoderEffort`), `pair_scorer.rs` (+ `pair_scorer/pair_inference.rs`, `pair_scorer/provider_pair_scorer.rs`, `pair_scorer/default_pair_batch_size.rs`), `rerank_directive.rs` (+ `rerank_directive/`), `compute_placement.rs` (+ `compute_placement/`), `encoder_runtime.rs` (+ `encoder_runtime/`) (runtime choice)
- `packages/kits/CorpusKit/rust/providers/src/pair_scorer_factory.rs`; `onnx_pair_inference.rs` and `onnx_tokenizer.rs` (feature `onnx`); `shape_ladder.rs`; `model_directory_resolver.rs` (profile entry)
- `packages/kits/GeniusLocusKit/rust/src/cross_encoder_stage.rs`; `cross_encoder_lifecycle.rs` (lifecycle); `coordinator/provision_cross_encoder_limits.rs` and `coordinator/provisioned_cross_encoder_limits.rs` (limits), `coordinator/register_pair_scorer.rs` (registry), `coordinator/recall_scored.rs` and `coordinator/recall_union_best.rs` (insertion), `coordinator/score_cross_column.rs` (column scorer); `recall/glk_recall_request.rs` and `recall/glk_recall_result.rs` (fields)
- Tests: `packages/kits/CorpusKit/rust/tests/pair_scorer_tests.rs` (+ `pair_scorer_tests/`), `cross_encoder_effort_tests.rs`; `packages/kits/CorpusKit/rust/providers/tests/pair_scorer_factory_tests.rs`, `onnx_encoder_tests.rs`; `packages/kits/GeniusLocusKit/rust/tests/cross_encoder_stage_tests.rs`, `cross_encoder_lifecycle_tests.rs`, `recall_settings_tests.rs` (pool pick)

**Shared fixtures:** `packages/kits/SynapseKit/Tests/Fixtures/encoder/cross_encoder_tokenizer_parity.json` (pair ids), `cross_encoder_reference_logits.json` (float32 logits, tolerance 0.05), `cross_encoder_lifecycle.json` (timing values and retry schedule); `packages/kits/GeniusLocusKit/Tests/Conformance/cross_encoder_pool_pick_fixture.json` (pool order). The fusion fixture `cross_encoder_parity.json` retired with the fusion in 1.2.0.

**Packaging:** `tools/encoder-models/build-all.sh --profile minilm-cross`, `cross-encoder-models-apple.json`, `cross-encoder-models-linux.json`

## § 2: Public types

### `CrossEncoderProfile`

One packaged cross encoder and the limits the stage runs it under (SPEC § 5.1).

**Swift:**

```swift
public struct CrossEncoderProfile: Sendable, Equatable, Codable {
    public let modelID: String            // "model_id"
    public let modelVersion: String       // "model_version"
    public let tokenizerHash: String      // "tokenizer_hash"
    public let maxSequence: Int           // "max_sequence"
    public let pool: Int
    public let head: Int
    public let spans: Int
    public let rrfK: Int                  // "rrf_k"
    public init(modelID:modelVersion:tokenizerHash:maxSequence:pool:head:spans:rrfK:)
    public var artifactName: String       // "MsMarcoMinilmL6CrossV1"
    // tokenizerHash: "07eced375cec144d27c900241f3e339478dec958f92fddbc551f295c992038a3" (sha256(vocab.txt))
    // modelVersion: the full revision, equal to minilmL6Revision
    public static let minilmL6Revision: String   // "233902d25c440f23af6f7d6e94d2946bac0bee0a"
    public static let minilmL6: CrossEncoderProfile
}
/// The recall effort level: pool (taken) / head (scored) / spans.
/// low 50 / 30 / 3 (the profile's own), medium 100 / 60 / 3, high 150 / 100 / 3, ultra 512 / 300 / 3.
public enum CrossEncoderEffort: String, Sendable, Equatable, Hashable, CaseIterable, Codable {
    case low, medium, high, ultra
    public var pool: Int { get }
    public var head: Int { get }
    public var spans: Int { get }                 // 3 at every level
    public static let spelledList: String         // "low, medium, high or ultra"
}
```

**Rust:**

```rust
pub struct CrossEncoderProfile {
    pub model_id: String, pub model_version: String, pub tokenizer_hash: String,
    pub max_sequence: usize, pub pool: usize, pub head: usize, pub spans: usize, pub rrf_k: usize,
}
impl CrossEncoderProfile {
    pub const MINILM_L6_REVISION: &'static str;   // "233902d25c440f23af6f7d6e94d2946bac0bee0a"
    pub fn artifact_name(&self) -> String; pub fn minilm_l6() -> Self;
}
pub enum CrossEncoderEffort { Low, Medium, High, Ultra }
impl CrossEncoderEffort {
    pub const ALL: [CrossEncoderEffort; 4]; pub const SPELLED_LIST: &'static str;
    pub fn as_str(self) -> &'static str; pub fn parse(text: &str) -> Option<Self>;
    pub fn pool(self) -> usize; pub fn head(self) -> usize; pub fn spans(self) -> usize;
}
```

### `PairScorer`, `PairInference`, `ProviderPairScorer`

The pair-scoring contract (SPEC § 5.2).

**Swift:**

```swift
public protocol PairScorer: Sendable {
    var profile: CrossEncoderProfile { get }
    var backend: String { get }
    func score(query: String, spans: [String]) async throws -> [Float]
    func computePlacement() async -> ComputePlacement?   // default nil (CORPUSKIT_INTERFACE)
    func reattemptEngine() async                         // default no-op
}
public protocol PairInference: Sendable {
    var backend: String { get }
    /// The compiled fixed sequence length for this inference runtime, when
    /// the model has a static input shape; nil when the model accepts any length.
    /// `PairScorerFactory.make` reads this to clamp the tokenizer's `maxTokens`.
    var fixedLength: Int? { get }
    func logits(query: String, spans: [String]) async throws -> [Float]
    func computePlacement() async -> ComputePlacement?   // default nil
    func reattemptEngine() async                         // default no-op
}
public struct ProviderPairScorer: PairScorer {
    public let profile: CrossEncoderProfile
    public let inference: any PairInference
    public let batchSize: Int
    public var backend: String { inference.backend }
    public static let defaultBatchSize = 8
    public init(profile: CrossEncoderProfile, inference: any PairInference, batchSize: Int = 8)
    public func computePlacement() async -> ComputePlacement?   // the seam's
    public func reattemptEngine() async                         // forwarded to the seam
}
```

**Rust:**

```rust
pub trait PairScorer: Send + Sync {
    fn profile(&self) -> &CrossEncoderProfile;
    fn backend(&self) -> &str;
    fn score(&self, query: &str, spans: &[&str]) -> Result<Vec<f32>, EncoderError>;
    fn compute_placement(&self) -> Option<ComputePlacement> { None }
}
pub trait PairInference: Send + Sync {
    fn backend(&self) -> &str;
    fn logits(&self, query: &str, spans: &[&str]) -> Result<Vec<f32>, EncoderError>;
    fn compute_placement(&self) -> Option<ComputePlacement> { None }
}
// Rust has no reattempt_engine and no fixed_length on the traits; the
// ONNX Runtime seam truncates at the profile.
pub struct ProviderPairScorer;   // new(profile, Box<dyn PairInference>, batch_size), batch_size()
pub const DEFAULT_PAIR_BATCH_SIZE: usize = 8;
```

### `RerankDirective`

The cross-encoder portion of a recall strategy decision (SPEC § 5.8).

**Swift:**

```swift
public struct RerankDirective: Sendable, Equatable, Codable {
    public enum Requirement: String, Sendable, Equatable, Codable {
        case generic = "best_effort", strictTranscript = "strict_transcript"
    }
    public enum Action: String, Sendable, Equatable, Codable { case bypass, apply }
    public let action: Action
    public let profileID: String          // "profile_id"
    public let reason: String?
    public let requirement: Requirement   // "requirement"; omitted when generic, absent decodes as generic
    public init(action: Action, profileID: String, reason: String? = nil, requirement: Requirement = .generic)
    public static func apply(reason: String? = nil) -> RerankDirective    // minilmL6
    public static func bypass(reason: String? = nil) -> RerankDirective
    public static func strictTranscript() -> RerankDirective              // apply, minilmL6, .strictTranscript
}
```

**Rust:**

```rust
pub enum RerankAction { Bypass, Apply }                    // serde "bypass" | "apply"
pub enum RerankRequirement { BestEffort, StrictTranscript } // serde "best_effort" | "strict_transcript"; Default BestEffort
pub struct RerankDirective {
    pub action: RerankAction, pub profile_id: String, pub reason: Option<String>,
    pub requirement: RerankRequirement,                    // skipped when BestEffort
}
impl RerankDirective {
    pub fn apply(reason: Option<&str>) -> Self; pub fn bypass(reason: Option<&str>) -> Self;
    pub fn strict_transcript(reason: Option<&str>) -> Self; pub fn is_strict_transcript(&self) -> bool;
}
```

### `PairTokens` (Swift providers)

```swift
public struct PairTokens: Sendable, Equatable { public let ids: [Int32]; public let tokenTypeIDs: [Int32] }
extension WordPieceTokenizer { public func tokenizePair(_ query: String, _ span: String) -> PairTokens }
```

### `CrossEncoderLimits`, `CrossEncoderReport` (GeniusLocusKit)

**Swift:**

```swift
public struct CrossEncoderLimits: Sendable, Equatable {
    public static let poolCeiling = 512                  // the ultra pool; no level or manifest key exceeds it
    public let pool: Int, head: Int, spans: Int          // head clamped to pool
    public init(pool: Int, head: Int, spans: Int)
    public init(profile: CrossEncoderProfile)
    public init(effort: CrossEncoderEffort)              // the level's pool / head / spans
}
public struct CrossEncoderReport: Sendable, Equatable {
    public enum Status: String, Sendable { case applied, bypassed, degraded }
    public let status: Status, requested: Bool, reason: String?, profileID: String
    public let modelVersion: String?, backend: String?
    public let pool: Int, head: Int, spans: Int, scored: Int
    public let coldLoad: Bool, stageMillis: Int?
    public let strictTranscript: StrictTranscriptRerankOutcome?
    public let effort: CrossEncoderEffort?               // set when the limits came from the server setting
    public let candidatePick: CrossEncoderCandidatePick? // set alongside effort
    public var summaryLine: String                       // effort= / pick= only away from low / legacy
    public init(status: Status, requested: Bool, reason: String?, profileID: String,
                modelVersion: String?, backend: String?,
                pool: Int, head: Int, spans: Int, scored: Int,
                coldLoad: Bool, stageMillis: Int?,
                strictTranscript: StrictTranscriptRerankOutcome? = nil,
                effort: CrossEncoderEffort? = nil, candidatePick: CrossEncoderCandidatePick? = nil)
}
/// Evidence of a strict_transcript directive (status applied | unavailable,
/// a Reason, the active span encoder and classifier receipts, the validated
/// recipe limits, the serving generation, freshnessVerified, policyVersion
/// "transcript_strict_v1").
public struct StrictTranscriptRerankOutcome: Sendable, Equatable { /* see CrossEncoderStage.swift */ }
```

**Rust:**

```rust
pub struct CrossEncoderLimits { pub pool: usize, pub head: usize, pub spans: usize }
impl CrossEncoderLimits { pub const POOL_CEILING: usize = 512; pub fn new(pool, head, spans) -> Self; pub fn from_profile(&CrossEncoderProfile) -> Self; pub fn from_effort(CrossEncoderEffort) -> Self; }
pub enum CrossEncoderStatus { Applied, Bypassed, Degraded }      // raw_value()
pub struct CrossEncoderReport { /* same fields, snake_case; stage_millis: Option<u64>; strict_transcript: Option<StrictTranscriptEvidence>; effort: Option<CrossEncoderEffort>, candidate_pick: Option<CandidatePick> */ }
pub struct StrictTranscriptEvidence { /* available: bool, reason: Option<String>, the receipts and validated limits, freshness_verified; unavailable(reason) */ }
impl CrossEncoderReport { pub fn bypassed(&RerankDirective) -> Self; pub fn degraded(&RerankDirective, &str, Option<CrossEncoderLimits>) -> Self; pub fn with_setting(self, CrossEncoderEffort, CandidatePick) -> Self; pub fn summary_line(&self) -> String; }
```

## § 3: Public functions

### Stage (pure), GeniusLocusKit

**Swift:**

```swift
public enum CrossEncoderStage {
    public enum Reason { capabilityOff, profileUnknown, modelUnavailable, temporarilyUnavailable, noQueryText, scorerFailed, laneUnsupported }   // String constants
    public static let degradedStage = "recall.cross_encoder_degraded"
    public static func selectSpans(content: String, rows: [SpanRerankVector]?, queryVector: [Float]?,
                                   limit: Int, windowWords: Int, overlapDivisor: Int) -> [String]
    /// One frame-admissible buffer row: lane ranks (1-based, keyed by laneRankKeys) and the raw score.
    public struct PoolRow: Sendable, Equatable {
        public let id: String, laneRanks: [String: Int], raw: Float
        public init(id: String, laneRanks: [String: Int], raw: Float)
        public var bestLaneRank: Int                     // Int.max when no lane listed the row
    }
    /// The pool's order under `pick` (score: raw descending, NaN last, ties by id; legacy: best lane rank, ties by id).
    public static func poolOrder(_ rows: [PoolRow], pick: CrossEncoderCandidatePick) -> [String]
}
```

**Rust:**

```rust
pub mod cross_encoder_stage {
    pub mod reason { CAPABILITY_OFF, PROFILE_UNKNOWN, MODEL_UNAVAILABLE, TEMPORARILY_UNAVAILABLE, NO_QUERY_TEXT, SCORER_FAILED, LANE_UNSUPPORTED,
                     /* strict transcript: */ STRICT_SOURCE_UNAVAILABLE, STRICT_PROFILE_MISMATCH, STRICT_QUERY_INVALID, STRICT_TRANSCRIPT_INELIGIBLE,
                     STRICT_SPANS_UNAVAILABLE, STRICT_SPANS_STALE, STRICT_PARTIAL_CLASSIFIER, SERVING_STATE_CHANGED }
    pub const DEGRADED_STAGE: &str = "recall.cross_encoder_degraded";
    pub fn select_spans(content: &str, rows: Option<&[SpanRerankVector]>, query_vector: Option<&[f32]>,
                        limit: usize, window_words: usize, overlap_divisor: usize) -> Vec<String>;
    pub struct PoolRow { pub id: String, pub lane_ranks: HashMap<String, usize>, pub raw: f32 }   // best_lane_rank() -> usize
    pub fn pool_order(rows: &[PoolRow], pick: CandidatePick) -> Vec<String>;
}
```

### Request and result fields, GeniusLocusKit

**Swift:** `GLKRecallRequest.rerankDirective: RerankDirective?` (defaulted init parameter `rerankDirective: RerankDirective? = nil`, before `chestDiversity:`); `GLKRecallResult.degradedStages: [String]` (the stage appends `CrossEncoderStage.degradedStage` on degrade; `replacing(request:hits:degradedStages:withheldBySensitivity:crossEncoder:route:)`); `GLKRecallResult.crossEncoder: CrossEncoderReport?` (defaulted init parameter).

**Rust:** `GLKRecallRequest.rerank_directive: Option<RerankDirective>` (`new()` sets `None`; builder `with_rerank_directive(RerankDirective) -> Self`); `GLKRecallResult.degraded_stages: Vec<String>`; `GLKRecallResult.cross_encoder: Option<CrossEncoderReport>`.

### Lifecycle and limits, GeniusLocusKit

**Swift:**

```swift
extension GeniusLocusKit {
    static var crossEncoderPoolMetaKey: String      // "cross_encoder_pool"
    static var crossEncoderHeadMetaKey: String      // "cross_encoder_head"
    static var crossEncoderSpansMetaKey: String     // "cross_encoder_spans"
    static var crossEncoderProfileMetaKey: String   // "cross_encoder_profile"
    static var packagedCrossEncoderProfiles: [String: CrossEncoderProfile]
    func registerPairScorer(_ scorer: any PairScorer, for handle: EstateHandle)
    func isPairScorerRegistered(for handle: EstateHandle) -> Bool
    func provisionCrossEncoderLimits(pool: Int, head: Int, spans: Int, for handle: EstateHandle) async throws
    // the level's values, each replaced by its manifest key; pool / head clamped to 512, spans to the profile
    func provisionedCrossEncoderLimits(profile: CrossEncoderProfile, effort: CrossEncoderEffort, for handle: EstateHandle) async -> CrossEncoderLimits
    // internal: the recall lane's scorer on encoder.compute_unit at `now`; `holding` counts the
    // call as a use until endCrossEncoderUse(for:). The bulk lane (whole-pool scoring under the
    // developer signal log) shares it while encoder.bulk_compute_unit matches, otherwise gets its
    // own scorer on its unit, built on first bulk use and held until close.
    func pairScorer(profile: CrossEncoderProfile, for handle: EstateHandle, now: Date,
                    holding: Bool = false, lane: EncoderLane = .recall) async -> PairScorerLoad
    // public: the lane-state line the check logs, nil before a check
    public func crossEncoderLaneLine(for handle: EstateHandle) -> String?
}
```

**Rust:**

```rust
impl EstateCoordinator {
    pub const CROSS_ENCODER_POOL_META_KEY / HEAD_META_KEY / SPANS_META_KEY / PROFILE_META_KEY: &str;
    pub fn packaged_cross_encoder_profile(profile_id: &str) -> Option<CrossEncoderProfile>;
    pub fn register_pair_scorer(&mut self, handle: &EstateHandle, scorer: Arc<dyn PairScorer>);
    pub fn is_pair_scorer_registered(&self, handle: &EstateHandle) -> bool;
    pub fn provision_cross_encoder_limits(&self, handle: &EstateHandle, pool: usize, head: usize, spans: usize) -> Result<(), VerbDispatchError>;
    pub fn provisioned_cross_encoder_limits(&self, handle: &EstateHandle, profile: &CrossEncoderProfile, effort: CrossEncoderEffort) -> CrossEncoderLimits;
    /// The scorer for `lane` at `now_millis`, loading it when it is not resident;
    /// the bool is `cold_load`. The recall lane's scorer is the lifecycle's; the bulk
    /// lane shares it while the units match, otherwise its own on
    /// encoder.bulk_compute_unit, held until close. Err is a `cross_encoder_stage::reason`
    /// value (`model_unavailable` when the lane is off, `temporarily_unavailable` while a
    /// load failure's retry wait runs).
    pub fn pair_scorer_for(&self, handle: &EstateHandle, now_millis: i64, lane: EncoderLane) -> Result<(Arc<dyn PairScorer>, bool), String>;
    /// Check the model's files and record the lane state; loads nothing.
    pub fn activate_cross_encoder(&self, handle: &EstateHandle);
    /// Release every idle scorer older than the idle time at `now_millis`.
    pub fn release_idle_cross_encoders(&self, now_millis: i64);
    pub fn cross_encoder_lane_state(&self, handle: &EstateHandle) -> Option<CrossEncoderLaneState>; // On | Off | TemporarilyUnavailable
    #[cfg(any(test, feature = "test-seams"))]
    pub fn set_cross_encoder_timings(&self, timings: CrossEncoderTimings);
    pub fn install_pair_scorer_maker(&self, maker: Option<PairScorerMaker>);
}
// pair_scorer_maker.rs:
pub type PairScorerMaker =
    Box<dyn Fn(&CrossEncoderProfile, PlacementUnit, &Path) -> Result<Arc<dyn PairScorer>, EncoderError> + Send + Sync>;
// cross_encoder_lifecycle.rs, head of file:
pub const CROSS_ENCODER_IDLE_UNLOAD_MILLIS: i64;  // 15 minutes
pub const CROSS_ENCODER_RETRY_START_MILLIS: i64;  // 30 seconds
pub const CROSS_ENCODER_RETRY_CAP_MILLIS: i64;    // 30 minutes
```

Swift twin (internal to GeniusLocusKit): `CrossEncoderLifecycle.idleUnloadSeconds /
retryStartSeconds / retryCapSeconds`, `activateCrossEncoder(for:)`,
`pairScorer(profile:for:now:holding:lane:)`, `endCrossEncoderUse(for:)`,
`releaseIdleCrossEncoders(now:)`, `crossEncoderLaneState(for:)`,
`setCrossEncoderTimings(_:)` (under `MOOTX01_CROSS_ENCODER`), and the public
`installPairScorerMaker(_:)` taking a `PairScorerMaker?` (profile, unit,
directory; GENIUSLOCUSKIT_INTERFACE, Encoder and scorer makers). Swift `CrossEncoderLaneState` raw values are `on`,
`off`, `temporarily-unavailable`. Rust has no `cross_encoder_lane_line`; its
check prints the same line on stderr. Lifecycle:
`CROSSENCODER_SPEC.md` § 5.9.

### Runtime factories, providers

**Swift:**

```swift
public enum PairScorerFactory {
    /// Production API. No seam parameter; see `#if DEBUG` overload below.
    /// Loads on `computeUnit` (the estate's encoder.compute_unit or encoder.bulk_compute_unit),
    /// falling back neural-engine, gpu, cpu with a report (CORPUSKIT_SPEC § 12.2).
    public static func make(
        profile: CrossEncoderProfile,
        modelDirectory: URL,
        batchSize: Int = 8,
        runtimeAccounting: RuntimeModelAccountingContext? = nil,
        computeUnit: ComputePlacement.Unit = .neuralEngine
    ) async throws -> any PairScorer
}

// Test seam — `#if DEBUG` only, not product API.
// Matches the Rust port: the Rust factory carries no unconditional public seam.
// An injected inference brings its own tokenizer; the directory and vocabulary
// guards are bypassed. The seam takes precedence over the resolver.
#if DEBUG
extension PairScorerFactory {
    public static func make(
        profile: CrossEncoderProfile,
        modelDirectory: URL,
        batchSize: Int = 8,
        computeUnit: ComputePlacement.Unit = .neuralEngine,
        // each call receives the computeUnit the production path hands the Core AI seam
        makeInference: @escaping (URL, WordPieceTokenizer, ComputePlacement.Unit) throws -> any PairInference
    ) async throws -> any PairScorer
}
#endif
public final class CoreAIPairInference: PairInference {
    // entrypoints r<B>_l<L>: input_ids, token_type_ids [B, L] Int16, attention_mask [B, L] Float16;
    // output logits [B] Float16 read as Float; pairs sorted by length, one inference per chunk on the
    // entrypoint of its padded InferenceShape, each logit returned at its span's index.
    public init(modelDirectory: URL, modelID: String, tokenizer: WordPieceTokenizer,
                computeUnit: ComputePlacement.Unit) async throws   // no default: the factory chooses
    public let backend: String            // "coreai"
    public let tokenizer: WordPieceTokenizer
    // fixedLength: the asset's longest entrypoint length (512 for the packaged export, the
    // profile's maxSequence), so the factory's clamp fires only for a shorter export.
    // In Rust, ONNX Runtime truncates at the profile.
    public var fixedLength: Int? { get }
    public func logits(query: String, spans: [String]) async throws -> [Float]
    // .on(requested), or .fallback(unit, reason:) on the next unit of neural-engine, gpu, cpu
    // with the requested unit's refusal
    public func computePlacement() async -> ComputePlacement?
    public func reattemptEngine() async   // only when the engine was requested and is not held
}
```

**Rust:**

```rust
pub struct PairScorerFactory;
impl PairScorerFactory {
    pub fn make(profile: &CrossEncoderProfile, model_dir: &Path) -> Result<Box<dyn PairScorer>, EncoderError>;   // the engine
    pub fn make_with_batch(profile: &CrossEncoderProfile, model_dir: &Path, batch_size: usize, unit: PlacementUnit) -> Result<Box<dyn PairScorer>, EncoderError>;
    pub fn make_with_runtime(profile: &CrossEncoderProfile, model_dir: &Path, batch_size: usize, runtime: EncoderRuntime) -> Result<Box<dyn PairScorer>, EncoderError>;   // the engine
    pub fn make_with_runtime_accounting(profile: &CrossEncoderProfile, model_dir: &Path, accounting: &RuntimeModelAccountingContext, unit: PlacementUnit) -> Result<Box<dyn PairScorer>, EncoderError>;
    pub fn make_with_batch_and_runtime_accounting(profile: &CrossEncoderProfile, model_dir: &Path, batch_size: usize, accounting: &RuntimeModelAccountingContext, unit: PlacementUnit) -> Result<Box<dyn PairScorer>, EncoderError>;
}
// feature "onnx" (the only Rust pair runtime; MOOTX01_ENCODER_RUNTIME=candle is ModelUnavailable): provider lists
// from the requested unit on (CORPUSKIT_SPEC § 12.5a). backend() is "onnx".
impl OnnxPairInference {
    pub fn load(profile: &CrossEncoderProfile, model_dir: &Path, unit: PlacementUnit) -> Result<Self, EncoderError>;   // graphs under model_dir/<artifact>/
    pub fn shapes(&self) -> &[InferenceShape];
    pub fn encode_pair(&self, query: &str, span: &str) -> Result<PairTokens, EncoderError>;   // onnx_tokenizer::PairTokens { ids, type_ids }
}
pub const CROSS_ENCODER_MODEL_ID: &str;   // model_directory_resolver
```

## § 4: Errors

`EncoderError` (CorpusKit) for factory and scorer failures; the stage never
raises: see SPEC § 6 for the degrade vocabulary.

## § 5: Conformance test entry points

- Pool order: the `Cross-encoder pool pick` suite (`CrossEncoderPoolPickTests.swift`) and `recall_settings_tests.rs` over `cross_encoder_pool_pick_fixture.json`.
- Pair ids: `PairTokenizerTests` (Swift, shared fixture), `reference_pairs` (Rust, `onnx_encoder_tests/tokenizer.rs`, the shared fixture over the in-repo `vocab.txt`).
- Native logits: `PackagedCrossEncoderTests` (Swift, within 0.1, and the shared reference vector within its tolerance; reads `MOOT_CROSS_ENCODER_ASSETS` and skips when unset). `the_minilm_graphs_reproduce_the_shared_reference_vector` (Rust ONNX Runtime, `onnx_encoder_tests/live_graphs.rs`, `MOOT_ONNX_ENCODER_ASSETS` and `ORT_DYLIB_PATH`).
- Lifecycle: `EncoderActivationTests.swift` and `cross_encoder_lifecycle_tests.rs` over `cross_encoder_lifecycle.json`.
- Stage in recall: `CrossEncoderStageDirectorTests` (Swift; the packaged case needs `--traits CrossEncoder`), `cross_encoder_stage_tests.rs` (Rust; the packaged case needs `--features cross-encoder`).

## § 6: Examples (optional)

```swift
let request = GLKRecallRequest(frame: frame, mode: .unionBest, scoring: .matrixAware, limit: 20,
                               fallback: .failClosed, queryText: query, origin: .internal,
                               rerankDirective: .apply(reason: "explicit"))
let result = try await kit.recall(handle, request)
print(result.crossEncoder?.summaryLine ?? "")
// with the default recall settings (effort low, pick score):
// cross_encoder: applied profile=ms-marco-minilm-l6-cross-v1 reason=explicit backend=coreai pick=score pool=50 head=30 scored=30 cold_load ms=412
```
