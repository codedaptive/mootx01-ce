---
title: ModelRuntimeKit Interface
version: 21.0.0
status: current
date: 2026-12-28
description: "Implemented Swift/Rust native runtime descriptors, leases, backend seams and memory preference API."
implementation_status: implemented
authors: MOOTx01 maintainers
languages: [swift, rust]
spec_type: kit
---

# ModelRuntimeKit interface

The [specification](MODELRUNTIMEKIT_SPEC.md) governs these implemented types.
Swift uses an actor manager and async backend calls; Rust uses synchronized
manager state and native traits. Rust names use snake_case. Swift dates correspond
to explicit millisecond time fields in Rust; the handles are not sync payloads.

## Values

| Type | Implemented content |
|---|---|
| `ModelAsset` | name, path, sha256, bytes |
| `ModelPackageDescriptor` | packageID, checkpointRevision, assets, tokenizerHash, architecture, precision, backendABI, adapterVersion, supportedTaskKinds, languages, inputLimit, outputLimit, installedBytes, estimatedPeakBytes |
| `RuntimeHostPolicy` / `RuntimePriority` | inline/worker; foreground/background. Producer usage: `worker` is passed by the product in both ports (Swift `ProcessModelRuntime.hostPolicy`, Rust `process_model_runtime.rs`); `inline` is passed only by tests (ModelRuntimeKit, FactExtractionKit and the ModelRuntimeKit providers' llmlingua test), so the case is kept and has no product producer |
| `RuntimeCapability` | packageID, taskKind, supported, eligibilityReason, configured, lazyReady |
| `RuntimeReserveRequest` | ownerID, packageID, priority, requestBytes, deadline |
| `RuntimeReservation` | leaseID, ownerID, packageID, priority, reservedBytes, deadline |
| `RuntimeSession` | sessionID, packageID, host |
| `RuntimeStatus` | loadedPackages, physicalCopies, reservedBytes, observedResidentBytes, observedWorkerBytes, unobservedBackends (Rust `unobserved_backends`: loaded backends with no observation, busy and unloading ones included), queuedRequests, activeRequests; external estimated/observed bytes and sample time |
| `ExternalRuntimeAllocation` | id, ownerID, estimatedPeakBytes, optional observedResidentBytes/observedWorkerBytes/sample time, workerIncluded |
| `RuntimeMemorySample` | optional residentBytes and workerBytes, sampledAt |
| `InstalledModelPackage` (Rust `InstalledModelPackage`) | id, kind, runtime, archiveSHA256 (`archive_sha256`), weightsID (`weights_id`), files: `File` / `PinnedFile` (path, sha256, bytes), sorted by path |
| `InstalledModelPackageError` (Rust: `String`) | the reason a record or a directory was refused |

`RuntimeFailure` cases are unsupportedPackage, assetMismatch, unavailableBackend,
resourceDenied, cancelled, deadlineExceeded, inferenceFailed, requestLimitExceeded,
malformedOutput and reservedMarker (Rust uses PascalCase variants, and its `Display` prints the wire name, the same text as `runtime_failure_name` and Swift's `String(describing:)`; `Debug` keeps the PascalCase variant; 1.8.0 retires engineRefused, a
refused engine now being a recorded rung of the loader's compute ladder). `session(packageID:reservation:)`
rethrows a `RuntimeFailure` that the factory's load threw, unchanged, in both ports. A load error that is neither a
`RuntimeFailure` nor a `ModelEngineRefusal` is `unavailableBackend`, since it carries no typed reason (a
`ModelComputeLadder.NoRung` among them; the Swift classifier wire's `classifierFailure` classes it the same way); a
`ModelEngineRefusal` is `resourceDenied` (MODELRUNTIMEKIT_SPEC § The compute ladder) (Swift only: the Rust factory's
`load` returns `RuntimeFailure`, so Rust has no untyped load error); a file changed during the load is
`assetMismatch`. Failure is not an empty
generation result. Reservations/sessions are opaque process-local handles.

## LLMLingua loaders and the compute ladder (1.8.0)

```swift
// ModelRuntimeKitProviders (macOS/iOS with Core AI)
public struct LLMLinguaCoreAIBackendFactory: ModelRuntimeBackendFactory {
    public let options: SpecializationOptions?     // nil: the form's preference
    public init(modelURL: URL, tokenizerURL: URL, options: SpecializationOptions? = nil)
    public static func prefersNeuralEngine(precision: String) -> Bool?   // fp16 true, w8a16/fp32 false, else nil
}
```

```rust
// model_runtime_kit_providers::llmlingua_onnx
pub type EngineCheck = Arc<dyn Fn(Instant, &Path, &Path) -> Option<String> + Send + Sync>;
pub struct LLMLinguaPlacement { pub requested_unit: &'static str, pub unit: &'static str,
    pub fallback_reason: Option<String> }        // Display: "llmlingua: requested <u>, loaded on <u> (fallback: <r>)"
impl LLMLinguaOnnxBackendFactory {
    pub fn with_engine_check(self, check: EngineCheck) -> Self;
    pub fn with_intra_threads(self, threads: usize) -> Self;   // 1.9.0: intra-op threads per session (0 is 1; default 1)
    pub fn load_placed(&self, descriptor: &ModelPackageDescriptor)
        -> Result<(Box<dyn ModelRuntimeBackend>, LLMLinguaPlacement), RuntimeFailure>;
}
```

Behaviour: MODELRUNTIMEKIT_SPEC § The compute ladder.

## Token-id split

```swift
// ModelRuntimeKit
public enum TokenIDSplit: Equatable, Sendable {
    case hiLo      // [hi, lo], id = hi*256 + lo, 0...524_287 (Core AI)
    case base64    // [high, mid, low], id = (high*64 + mid)*64 + low, 0...8_388_607 (ONNX)
    public func digits(_ ids: [Int]) throws -> [[UInt16]]   // planes most significant first; out of range: RuntimeFailure.inferenceFailed
    public func float16Planes(_ ids: [Int]) throws -> [[Float16]]   // digits as Float16, converted by value; same order and throw (TokenIDSplit+Float16Planes.swift)
}
```

```rust
// model_runtime_kit
pub enum TokenIdSplit { HiLo, Base64 }   // Clone, Copy, Debug, PartialEq, Eq
impl TokenIdSplit { pub fn digits(self, ids: &[i64]) -> Result<Vec<Vec<u16>>, RuntimeFailure>; }
pub fn check_xlm_tokenizer_pin(tokenizer_path: &Path) -> Result<(), String>;   // the pinned XLM-R tokenizer.json check; run by the XLM-R scorer. Ok(()) only for the pinned asset; Err carries the Swift refusal message, or a read or parse message. Loads no tokenizer and no weights
// model_runtime_kit_providers
pub trait TokenIdSplitF16Planes { fn f16_planes(self, ids: &[i64]) -> Result<Vec<Vec<half::f16>>, RuntimeFailure>; }   // impl for TokenIdSplit; digits as f16 by value
```

Behaviour: MODELRUNTIMEKIT_SPEC § The compute ladder, "Token ids on the engine"; for `check_xlm_tokenizer_pin`, "XLM-R tokenizer pin".

## LLMLingua-2 compression providers (1.13.0)

The token scorers run LLMLingua-2 through the manager (`reserve`, `session`, `generate`, `release`) and answer
ContextDistillLib's `TokenScorer`; they are not a manager operation. Both ports' `LLMLinguaRuntimeTokenScorer.score` return `recipeID` / `recipe_id` `llmlingua2-word-mean-v2`.

```swift
// ModelRuntimeKit (Swift only; the Rust product selects a package by its descriptor architecture)
public enum LLMLinguaProfile: String, Sendable, CaseIterable {
    case mbert, xlmr
    public var coreAIArchitecture: String                     // "llmlingua2-<profile>-coreai"
    public static func automatic(physicalMemoryBytes: UInt64, isIOS: Bool) -> Self?   // iOS mbert; ≤16 GiB nil; ≤24 GiB mbert; else xlmr
}
// ModelRuntimeKitProviders
public struct LLMLinguaRuntimeTokenScorer: TokenScorer {      // architectures llmlingua2-mbert-coreai, llmlingua2-xlmr-coreai
    public let packageID: String
    public init(manager: ModelRuntimeManager, descriptor: ModelPackageDescriptor, vocabularyURL: URL, ownerID: String) throws
    public init(manager: ModelRuntimeManager, descriptor: ModelPackageDescriptor, tokenizerURL: URL, ownerID: String,
                wordBudgetCounter: (@Sendable (String) throws -> Int)? = nil) throws   // an exact cl100k counter: word-weighted selection
    public func score(_ request: TokenScoreRequest) async throws -> TokenScoreResult
    public func countBudgetTokens(_ text: String) async throws -> Int?
    public func scoreLLMLingua(_ request: TokenScoreRequest) async throws -> LLMLinguaScoreResult?
}
public struct LLMLinguaWordPiece: Sendable {                  // the mBERT tokenizer, with source spans
    public init(vocabularyURL: URL) throws
    public func encode(_ text: String) throws -> (ids: [Int32], spans: [EvidenceSpan])
    public func encodeDetailed(_ text: String, addedTokens: [String: Int32] = [:]) throws -> (ids: [Int32], spans: [EvidenceSpan], tokens: [String])
}
public struct LLMLinguaXLMTokenizer: Sendable {               // the XLM-R tokenizer, with source spans
    public enum TokenizerError: Error { case invalidAsset(String) }
    public init(tokenizerURL: URL) throws
    public func encode(_ text: String, addedTokens: [String: Int32] = [:]) throws -> (ids: [Int32], spans: [EvidenceSpan], tokens: [String])
}
public final class LLMLinguaBudgetTokenizer: @unchecked Sendable {   // cl100k_base counts; the ranks file is digest-pinned
    public enum Failure: Error { case invalidRanks(String), specialToken(String), incompleteCoverage }
    public init(ranksURL: URL) throws
    public func count(_ text: String) throws -> Int
}
```

```rust
// model_runtime_kit_providers
pub struct LLMLinguaRuntimeTokenScorer;   // TokenScorer; architectures llmlingua2-mbert-onnx, llmlingua2-xlmr-onnx
impl LLMLinguaRuntimeTokenScorer {
    pub fn new(manager: Arc<ModelRuntimeManager>, descriptor: ModelPackageDescriptor, tokenizer_path: &Path,
               owner_id: impl Into<String>) -> Result<Self, RuntimeFailure>;
    pub fn new_with_budget(manager: Arc<ModelRuntimeManager>, descriptor: ModelPackageDescriptor, tokenizer_path: &Path,
               budget_path: &Path, owner_id: impl Into<String>) -> Result<Self, RuntimeFailure>;
}
impl LLMLinguaOnnxBackendFactory { pub fn with_runtime_library(path: impl Into<PathBuf>) -> Self; }   // default: no explicit library
// model_runtime_kit_providers::llmlingua_budget
pub struct LLMLinguaBudgetTokenizer;
impl LLMLinguaBudgetTokenizer { pub fn load(path: impl AsRef<Path>) -> Result<Self, String>;
                                pub fn count(&self, text: &str) -> Result<usize, String>; }
```

## The model host and process policy (1.9.0; 1.10.0: the SDK)

Behaviour: MODELRUNTIMEKIT_SPEC § The model worker program and § The mootai child. Wire: MODELRUNTIMEKIT_SPEC § The mootai wire: worker protocol 6 (its `slots`, `loadState` and `textKind` are the types below; the envelope, wire, child and registration are § The mootai transport, below).

```swift
// ModelRuntimeKit (1.10.0)
public enum ModelProcessPolicy {                     // process-wide, set before the first load; mootx01 keeps the defaults
    public enum EngineRefusalRule: String, Sendable, Equatable { case fallBack = "fall-back", wait }
    public static var engineRefusalRule: EngineRefusalRule { get set }   // .fallBack
    public static func isEngineRefusal(_ error: any Error) -> Bool       // a ModelEngineRefusal, or Core AI's transient refusal
    public static var gpuFirstModels: Set<String> { get set }            // model ids / fact-model load labels; empty
    public static func noteEngineRefusal()                               // a ladder under .wait, as it stops
    public static var engineRefusedInProcess: Bool { get }               // then every GPU rung is refused under .wait
    public static let gpuLoadBarredReason: String
    public static func gpuBarred(rule: EngineRefusalRule, unit: ModelComputeUnit, refusedInProcess: Bool) -> Bool   // the GPU unit, under .wait, after an engine refusal in this process
    @discardableResult public static func noteIfWaiting(rule: EngineRefusalRule, noteRefusal: () -> Void) -> Bool   // under .wait: calls noteRefusal, true; else false
    public static var startUnit: ModelComputeUnit? { get set }           // the --start-unit floor; nil
    public static func startingUnit(preferring: ModelComputeUnit, startUnit: ModelComputeUnit?) -> ModelComputeUnit   // startUnit when at or below preferring, else preferring
}
public struct ModelEngineRefusal: Error, Equatable, Sendable { public let model: String; public let reason: String }
public enum ModelComputeUnit: String, Codable, CaseIterable { case neuralEngine = "neural-engine", gpu, cpu }
extension ModelComputeUnit { public var unitBelow: ModelComputeUnit? }   // neuralEngine: gpu; gpu: cpu; cpu: nil
public struct HostedPlacement: Sendable, Equatable { public let unit: ModelComputeUnit; public let fallbackReason: String? }
public enum HostedTextKind: String, Codable { case query, span }
public protocol HostedSpanEncoder: Sendable {
    func encode(_ texts: [String], as kind: HostedTextKind) async throws -> [[Float]]
    func hostedPlacement() async -> HostedPlacement?
    func isDead() async -> Bool          // true: the encoder has marked itself dead
}
extension HostedSpanEncoder { public func isDead() async -> Bool }   // default: false
public protocol HostedPairScorer: Sendable {
    func score(query: String, passages: [String]) async throws -> [Float]
    func hostedPlacement() async -> HostedPlacement?
    func isDead() async -> Bool          // true: the scorer has marked itself dead
}
extension HostedPairScorer { public func isDead() async -> Bool }    // default: false
public enum ModelLoadState: String, Codable { case running, runningLower, waiting, off }
public struct ModelLoadStatus: Codable, Equatable { model, state, unit: ModelComputeUnit?, reason: String?
    public var gpuFirstValue: String? { get }   // the --gpu-first value a waiting reason names; nil when not waiting, or when the reason lacks the hint, its closing quote or a value (1.14.0)
}
public struct ChipSlotCount: Codable, Equatable { neuralEngine, gpu, cpu: Int }
public enum ModelHostError: Error, Equatable { case notHosted(String), unavailable(model: String, state: ModelLoadState, reason: String?), unloaded(String), hostedAsAnotherType(String) }   // unloaded: 1.16.0; hostedAsAnotherType: 1.17.0, description "<model>: hosted as another type"; Rust has no variant for it, see Failed below
public struct ModelHostLoaders: Sendable {
    public var spanEncoders: [String: SpanEncoderLoader]      // (model, start unit) async throws -> any HostedSpanEncoder
    public var pairScorers: [String: PairScorerLoader]
    public var backends: BackendLoader?                       // (descriptor, judge digest) async throws -> (backend, placement)
}
public final class ChipLanes: Sendable {
    public static let slotsPerChip: Int                       // 2: one running, one waiting
    public func submit<T: Sendable>(on: ModelComputeUnit, _ work: @escaping @Sendable () async -> T,
                                    then: @escaping @Sendable (T) async -> Void) -> Bool   // false: both slots held
    public func free() -> ChipSlotCount
    public func finish() async
}
public actor ModelHost {
    public nonisolated let lanes: ChipLanes
    public init(loaders: ModelHostLoaders, lanes: ChipLanes = ChipLanes())
    public static func adoptProcessRules(gpuFirst: Set<String>)   // engineRefusalRule = .wait, gpuFirstModels
    public static func adoptStartUnit(_ unit: ModelComputeUnit?)    // ModelProcessPolicy.startUnit
    public nonisolated func startingUnit(for model: String, preferring: ModelComputeUnit = .neuralEngine,
                                         startUnit: ModelComputeUnit? = ModelProcessPolicy.startUnit) -> ModelComputeUnit
    public func unit(for model: String, preferring: ModelComputeUnit = .neuralEngine) -> ModelComputeUnit?   // nil: waiting / off
    public func loadStates() -> [ModelLoadStatus]
    public func encode(model: String, kind: HostedTextKind, texts: [String]) async throws -> [[Float]]
    public func score(model: String, query: String, passages: [String]) async throws -> [Float]
    public func loadBackend(_: ModelPackageDescriptor, judgeTemplateSHA256: String?) async throws -> any ModelRuntimeBackend
    public func backend(_ packageID: String) -> (any ModelRuntimeBackend)?    // lent, never removed
    // unloadBackend: unloads the package's stored backend, forgets its state, and discards its backend load in flight
    // as unloadAll(within:) does (stores nothing, unloads what it built, leader and joiners get .unloaded(packageID));
    // returns without waiting for that load; other packages untouched (1.17.0)
    public func unloadBackend(_ packageID: String) async
    public func classify(packageID: String, _: ClassificationRequest) async throws -> RuntimeClassification
    public func hostedModel<M: Sendable>(_ model: String, make: @escaping @Sendable () async throws -> M) async throws -> M
    public func record(_ model: String, placement: HostedPlacement?, startUnit: ModelComputeUnit? = ModelProcessPolicy.startUnit)
    public func isDead(model: String) async -> Bool   // the model's loaded encoder or scorer has marked itself dead; false when neither is loaded
    public func record(_ model: String, failure: any Error)       // ModelCompileAhead.Waiting: waiting with its reason, marked as a compile wait; a ModelEngineRefusal: waiting; a ModelComputeLadder.NoRung: off with its reason; else off
    // the after-compile recheck clears only a model marked as a compile wait; a refusal wait never clears
    // encode / score: a ModelEngineRefusal on a run drops the hosted model, which then waits
    // classify / generate: a ModelEngineRefusal on a run drops and unloads the backend that ran, and the package waits;
    // a refusal from a backend since replaced or unloaded drops and records nothing
    // encode / score / loadBackend / hostedModel: concurrent first calls of one kind and key share one load (1.15.0);
    // hostedModel holds one value per model (1.17.0): a request for another type (exact type: the M the stored or
    // in-flight value was first requested as, equal to this M) fails with hostedAsAnotherType(model) when the value is stored, and when it joins
    // a load in flight that succeeds; make is not called, nothing is recorded, the stored value is kept. A joiner of
    // another type whose in-flight load fails gets that load's own error.
    // unloadAll(within:): unloads every stored backend and forgets its state; a backend load in flight when it is called is
    // discarded (stores nothing, unloads what it produced, its callers get .unloaded(packageID)); waits for those
    // loads for at most `within` from the call (monotonic clock) and returns the package ids still loading then,
    // abandoned, sorted ascending (empty when all ended); a cancelled caller stops waiting at once and reports every
    // load still running; an abandoned load stays discarded; a call that joins a
    // discarded load before it ends gets .unloaded too (1.16.0; within and report 1.17.0)
    public func unloadAll(within: Duration) async -> [String]
}
```

```swift
// ModelRuntimeKit (1.11.0): the bench workload
public struct ModelBenchStackSample: Codable, Equatable { public var neuralEngineFrames: Int; public var gpuFrames: Int }
public struct ModelBenchReport: Codable, Equatable {   // model, kind, inputs, repeats, loadSeconds?, items, msPerItemMedian?,
    // msPerItemP95?, failures, firstFailure?, loadState; set by the executable: peakResidentBytes?, stackSample? (macOS only), stressProcess?
}
public enum ModelBench {
    public static func run(model: String, kind: String, inputs: Int, repeats: Int, host: ModelHost,
                           now: @Sendable () -> ContinuousClock.Instant, minimumSeconds: Double = 0,
                           afterLoad: () async -> Void = {},
                           first: () async throws -> Void, item: (Int) async throws -> Void) async -> ModelBenchReport
                           // items: inputs × repeats, or more until they have run minimumSeconds; no inputs is one failure
    public static func percentile(_ values: [Double], _ fraction: Double) -> Double?   // nearest rank
    public static func encoder(host:model:texts:repeats:now:minimumSeconds:afterLoad:) async -> ModelBenchReport
    public static func pair(host:model:pairs:repeats:now:minimumSeconds:afterLoad:) async -> ModelBenchReport
    public static func classifier(host:descriptor:judgeTemplateSHA256:requests:repeats:now:minimumSeconds:afterLoad:) async -> ModelBenchReport
}
```

```rust
// model_runtime_kit::model_bench (1.11.0): the Swift types above, Rust semantics; JSON keys are Swift's
pub struct ModelBenchStackSample { pub neural_engine_frames: usize, pub gpu_frames: usize }
pub struct ModelBenchReport { /* as Swift */ }
pub type AfterLoad<'a> = &'a mut dyn FnMut();
pub struct BenchPlan { pub repeats: usize, pub minimum_seconds: f64 }   // Swift's repeats + minimumSeconds
impl BenchPlan { pub fn repeats(repeats: usize) -> Self; }           // no minimum duration
pub fn run(model, kind, inputs, plan: BenchPlan, host: &ModelHost, now: &dyn Fn() -> Instant, after_load: AfterLoad<'_>,
           first: &mut dyn FnMut() -> Result<(), String>, item: &mut dyn FnMut(usize) -> Result<(), String>) -> ModelBenchReport;
pub fn percentile(values: &[f64], fraction: f64) -> Option<f64>;
pub fn encoder(host, model, texts: &[String], plan: BenchPlan, now, after_load) -> ModelBenchReport;
pub fn pair(host, model, pairs: &[(String, String)], plan: BenchPlan, now, after_load) -> ModelBenchReport;
pub fn classifier(host, descriptor: &ModelPackageDescriptor, judge_template_sha256: Option<&str>, requests: &[ClassificationRequest], plan: BenchPlan, now, after_load) -> ModelBenchReport;
```

```rust
// model_runtime_kit::process_policy (1.10.0; moved from corpus_kit_providers)
pub enum EngineRefusalRule { FallBack, Wait }
pub fn engine_refusal_rule() -> EngineRefusalRule;   pub fn set_engine_refusal_rule(rule: EngineRefusalRule);
pub fn gpu_first_models() -> BTreeSet<String>;       pub fn set_gpu_first_models(models: BTreeSet<String>);
pub fn onnx_intra_op_threads() -> usize;             pub fn set_onnx_intra_op_threads(threads: usize);   // 1 unless set; 0 is 1
pub fn note_engine_refusal();                        pub fn engine_refused_in_process() -> bool;
pub fn gpu_barred(rule: EngineRefusalRule, unit: ModelComputeUnit, refused_in_process: bool) -> bool;   // Swift twin: gpuBarred
pub fn note_if_waiting(rule: EngineRefusalRule, note_refusal: fn()) -> bool;   // Swift twin: noteIfWaiting
pub fn start_unit() -> Option<ModelComputeUnit>;     pub fn set_start_unit(unit: Option<ModelComputeUnit>);   // the --start-unit floor; None
pub fn starting_unit(preferring: ModelComputeUnit, start_unit: Option<ModelComputeUnit>) -> ModelComputeUnit;   // the later of the two in neural-engine, gpu, cpu
pub fn start_unit_for(model: &str, package_id: Option<&str>, preferring: ModelComputeUnit) -> ModelComputeUnit;
    // the GPU for an engine preference whose model or package id is in gpu_first_models(), then starting_unit with start_unit()
pub fn is_coreml_contention(error: &str) -> bool;    // Core ML's "Failed to create MLModel" … "execution plan": an engine refusal (1.13.0)
pub const GPU_LOAD_BARRED: &str;                     // the refusal of a GPU rung under Wait after a refusal in this process
pub const LLMLINGUA_LOAD_LABEL: &str;                // "llmlingua": LLMLingua's --gpu-first value in both ports
// model_runtime_kit (1.10.0): the Swift types above, Rust semantics
pub enum ModelComputeUnit { NeuralEngine, Gpu, Cpu }                 // serde "neural-engine", "gpu", "cpu"
pub struct HostedPlacement { pub unit: ModelComputeUnit, pub fallback_reason: Option<String> }
pub enum HostedTextKind { Query, Span }
pub trait HostedSpanEncoder: Send + Sync { fn encode(&self, texts: &[String], kind: HostedTextKind) -> Result<Vec<Vec<f32>>, ModelHostError>;
                                           fn hosted_placement(&self) -> Option<HostedPlacement>;
                                           fn is_dead(&self) -> bool { false } }   // EngineRefused on a run: waiting
pub trait HostedPairScorer: Send + Sync { fn score(&self, query: &str, passages: &[String]) -> Result<Vec<f32>, ModelHostError>;
                                          fn hosted_placement(&self) -> Option<HostedPlacement>;
                                          fn is_dead(&self) -> bool { false } }   // is_dead: as Swift isDead
pub enum ModelLoadState { Running, RunningLower, Waiting, Off }
pub struct ModelLoadStatus { pub model: String, pub state: ModelLoadState, pub unit: Option<ModelComputeUnit>, pub reason: Option<String> }
impl ModelLoadStatus { pub fn gpu_first_value(&self) -> Option<String>; }   // the --gpu-first value a waiting reason names; None when not waiting, or when the reason lacks the hint, its closing quote or a value (1.14.0)
pub struct ChipSlotCount { pub neural_engine: u8, pub gpu: u8, pub cpu: u8 }
pub enum ModelHostError { NotHosted(String), Unavailable { model, state, reason }, EngineRefused { model, reason }, Failed(String),
                      Unloaded(String) }   // Unloaded: a backend load discarded by `unload_all_within` (1.17.0) or `unload_backend` (1.17.0).
                                           // A hosted-type mismatch is Failed("<model>: hosted as another type") (1.17.0), not a variant.
                                           // A loader's error reaches an in-process caller of load_registered_backend, and the classifier wire, as a RuntimeFailure (see § One loader per model).
pub type SpanEncoderLoader; pub type PairScorerLoader; pub type BackendLoader;   // boxed Fn, Send + Sync
pub struct ModelHostLoaders { pub span_encoders: BTreeMap<String, SpanEncoderLoader>,
                              pub pair_scorers: BTreeMap<String, PairScorerLoader>, pub backends: Option<BackendLoader> }
pub const SLOTS_PER_CHIP: usize = 2;
impl ChipLanes { pub fn new() -> Self; pub fn submit<T>(&self, unit, work, deliver) -> bool; pub fn free(&self) -> ChipSlotCount;
                 pub fn finish(&self); }          // one thread per chip
impl ModelHost {
    pub fn new(loaders: ModelHostLoaders) -> Self;   pub fn adopt_process_rules(gpu_first: impl IntoIterator<Item = String>);
    pub fn adopt_start_unit(unit: Option<ModelComputeUnit>);   // process_policy::set_start_unit
    pub fn starting_unit(&self, model: &str, preferring: ModelComputeUnit) -> ModelComputeUnit;   // floored by process_policy::start_unit()
    pub fn unit_for(&self, model: &str, preferring: ModelComputeUnit) -> Option<ModelComputeUnit>;
    pub fn load_states(&self) -> Vec<ModelLoadStatus>;
    // Concurrent first calls of one kind and key share one load in both ports (1.15.0): a caller that finds the load
    // in flight waits for its result and runs no loader; a waiter does not hold the state lock while it waits.
    pub fn encode(&self, model: &str, kind: HostedTextKind, texts: &[String]) -> Result<Vec<Vec<f32>>, ModelHostError>;
    pub fn score(&self, model: &str, query: &str, passages: &[String]) -> Result<Vec<f32>, ModelHostError>;
    pub fn load_backend(&self, descriptor: &ModelPackageDescriptor, judge_template_sha256: Option<&str>) -> Result<(), ModelHostError>;
    pub fn with_backend<R>(&self, package_id: &str, run: impl FnOnce(&mut dyn ModelRuntimeBackend) -> R) -> Option<R>;   // lent under its lock
    // unload_backend: as Swift unloadBackend (1.17.0); discards the package's load in flight without waiting for it.
    pub fn unload_backend(&self, package_id: &str);
    // Concurrent first calls share one `make` run (1.15.0). One hosted value per model (1.17.0): a caller whose M is not
    // the stored or in-flight value's exact type (`downcast`) fails with `Failed("<model>: hosted as another type")`,
    // without running `make` and without recording anything, when the value is stored or when it joins a load in flight
    // that succeeds. A joiner of another type whose in-flight load fails gets that load's error.
    pub fn hosted_model<M: Send + Sync + 'static>(&self, model: &str, make: impl FnOnce() -> Result<M, ModelHostError>)
        -> Result<Arc<M>, ModelHostError>;
    pub fn record_placement(&self, model: &str, placement: Option<HostedPlacement>);
    pub fn record_failure(&self, model: &str, failure: &ModelHostError);
    pub fn is_dead(&self, model: &str) -> bool;   // as Swift isDead(model:)
    // unload_all_within: as Swift unloadAll(within:) (1.17.0); blocks until the discarded loads end or `deadline` passes
    // (`Instant`; a deadline it cannot represent waits without bound), and returns the abandoned package ids, sorted;
    // their callers get `Unloaded(package_id)`.
    pub fn unload_all_within(&self, deadline: std::time::Duration) -> Vec<String>;
}
```

## The mootai transport

Behaviour: MODELRUNTIMEKIT_SPEC § The mootai child, § The mootai wire and § Receipts beside a model asset. Swift lives
in `ModelRuntimeKit` unless a block says `ModelRuntimeKitProviders`; Rust in the `model-runtime-kit` core crate (its
modules are named per block) unless a block says `model_runtime_kit_providers`. Neither manifest depends on a kit.

### 1. Placements and the ladder

Swift (`ModelRuntimeKit`):
```swift
extension ModelComputeUnit { public var fallbackOrder: [ModelComputeUnit] }          // self, then every later unit
public struct ModelPlacement: Sendable, Equatable, Codable, CustomStringConvertible {
    public let model: String; public let requestedUnit: ModelComputeUnit
    public let unit: ModelComputeUnit; public let fallbackReason: String?
    public init(model:requestedUnit:unit:fallbackReason:)
    public var fellBack: Bool
    public var description: String  // "<model>: requested <unit>, loaded on <unit>[ (fallback: <reason>)]"
}
public final class ModelPlacements: @unchecked Sendable {
    public static let shared: ModelPlacements
    public init()
    public func record(_ placement: ModelPlacement, startUnit: ModelComputeUnit? = nil)   // neuralEngine is keyed as nil
    public func all() -> [ModelPlacement]          // latest per (model, start unit), sorted by model, then unit: nil, gpu, cpu
    public func takeUnsent() -> [ModelPlacement]   // oldest first, at most 64 kept
}
public enum ModelComputeLadder {
    public struct NoRung: Error, Sendable, Equatable, CustomStringConvertible {   // twin of Rust WalkFailure::NoRung
        public let reason: String; public init(reason: String)                   // description: the reason
    }
    public static func reason(_ error: any Error) -> String
    public static func load<T>(model: String, preferring: ModelComputeUnit,
        recordingIn: ModelPlacements = .shared, stoppingAt: (@Sendable (any Error) -> Bool)? = nil, excluding: Set<ModelComputeUnit> = [],
        isolation: isolated (any Actor)? = #isolation, entry: (ModelComputeUnit) -> ModelCompiledEntry = { _ in .none },
        _ attempt: (ModelComputeUnit) async throws -> T) async throws -> (value: T, placement: ModelPlacement)
    // throws ModelEngineRefusal (the ModelProcessPolicy type) when the engine rung was refused and `stoppingAt` says so,
    // or when `attempt` throws one; a walk not pinned skips each Missing rung as the Rust walk below does, and one that
    // loads nothing after a skip throws, inside a compile-ahead capture, ModelCompileAhead.Waiting (§ 1a), and outside
    // any capture, when no rung failed, NoRung with the walk's reasons joined by "; "; else the last unit's error.
    // A pinned walk that loads records its placement as the Rust pinned walk does
    // The walk skips the units in `excluding` entirely (no reason, no attempt); a pin on an excluded unit compiles nothing (NothingToCompile)
    // When the excluded units leave no rung, the walk throws NoRung naming each excluded unit as "<unit>: not tried for a resident base", inside or outside a capture
}
```
Rust (`model_runtime_kit`, root):
```rust
impl ModelComputeUnit { pub fn named(name: &str) -> Option<Self>; pub fn fallback_order(self) -> Vec<ModelComputeUnit>;
                        pub fn unit_below(self) -> Option<ModelComputeUnit> }   // Swift twin: unitBelow
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)] #[serde(rename_all = "camelCase")]
pub struct ModelPlacement { pub model: String, pub requested_unit: ModelComputeUnit, pub unit: ModelComputeUnit,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub fallback_reason: Option<String> }
impl ModelPlacement { pub fn fell_back(&self) -> bool }  // + Display, same text as Swift
pub struct ModelPlacements;  // pub fn shared() -> &'static ModelPlacements; record; all; take_unsent
impl ModelPlacements { pub fn record_for(&self, placement: ModelPlacement, start_unit: Option<ModelComputeUnit>) }
    // Swift twin: record(_:startUnit:); record(p) is record_for(p, None); Some(NeuralEngine) is keyed as None
pub fn rung_reason(error: &impl fmt::Display) -> String;   // the error text's first line
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum ModelCompiledEntry { InPlace, Missing, Unreadable, None }
// Swift twin: ModelCompiledEntry { inPlace, missing, unreadable, none }. Unreadable: the unit keeps a compiled entry but the
// read cannot tell whether it is in place; every walk attempts it, a capture walk never skips or queues it, and a pinned
// compile compiles it as it does Missing
#[derive(Clone, Debug, PartialEq, Eq)] pub enum RungFailure<E> { Absent(E), Refused(E), Failed(E), Asset(E) }   // one rung's outcome
// Asset is a failed rung with an asset-class refusal: ONNX Runtime NoSuchFile, InvalidProtobuf or InvalidGraph.
#[derive(Clone, Debug, PartialEq, Eq)] pub enum WalkFailure<E> { Refused(String), Failed(E), NoRung(String) }
pub fn walk_under_rule<T, E: fmt::Display>(model: &str, package_id: Option<&str>, preferred: ModelComputeUnit,
    absent: &[ModelComputeUnit], placements: &ModelPlacements, rule: process_policy::EngineRefusalRule,
    refused_in_process: fn() -> bool, note_refusal: fn(),
    entry: impl Fn(ModelComputeUnit) -> ModelCompiledEntry,
    attempt: impl FnMut(ModelComputeUnit) -> Result<T, RungFailure<E>>) -> Result<(T, ModelPlacement), WalkFailure<E>>;
// starts at process_policy::start_unit_for(model, package_id, preferred) and walks its fallback order; a unit in
// `absent` is never attempted ("<unit>: no <unit> backend in this port"); every walk not pinned skips a rung whose
// entry is Missing: inside a compile-ahead capture with "<unit>: compiled entry missing; compiling ahead"
// (COMPILING_AHEAD_REASON), and the capture queues that unit; outside any capture with "<unit>: compiled entry missing;
// not compiled at use" (NOT_COMPILED_AT_USE_REASON), and nothing is queued; an Unreadable entry is always tried; under
// Wait only, a GPU rung after an
// engine refusal in the process ends the walk WalkFailure::Refused, and so does a Refused neural-engine rung, which
// first calls note_refusal; otherwise Absent, Refused, Failed and Asset rungs add "<unit>: <rung_reason>" to the fallback reason, joined by "; "; the
// placement is recorded in `placements`; a walk that loads nothing ends Failed with the last Refused, Failed or Asset rung's
// error, else NoRung with the walk's reasons joined by "; " (so a walk outside any capture that skipped and tried no
// rung ends NoRung), which a capture notes as Captured::no_rung; inside a capture only, a walk that skipped a Missing
// entry also notes the model waiting (§ 1a) when a rung failed or no absent rung was tried: with the bare reason when no
// rung failed, else with every rung's reason in walk order joined by "; "; except that a captured walk that skipped a
// Missing entry and then meets an Asset rung failure (an ONNX Runtime refusal of class NoSuchFile, InvalidProtobuf or
// InvalidGraph) ends Failed with that rung's error, tries no lower rung, notes each lower Missing unit and notes no
// waiting; while compile-ahead pins a unit, the walk tries that unit only, and one that loads records its placement,
// requested at the walk's start unit, with the fallback reason "<requested>: pinned compile of <unit>" when the two
// differ and none when they are the same; a pinned walk with nothing to compile on that unit, or whose rung is Absent,
// ends NoRung, which the capture notes
pub fn runtime_failure_for_walk<E>(failure: WalkFailure<E>, failed: impl FnOnce(E) -> RuntimeFailure) -> RuntimeFailure;
// a walk's ending as a load error, for the Rust loaders that answer in RuntimeFailure: Refused is ResourceDenied, NoRung
// is UnavailableBackend (its reasons are not carried), and Failed(e) is failed(e); CorpusKit's span encoder and pair
// scorer answer in EncoderError and map the walk themselves; a loader that answers its host in ModelHostError maps
// the walk through host_error_for_walk; Swift has no twin, its ladder throws the ending itself
pub fn host_error_for_walk<E: std::fmt::Display>(failure: WalkFailure<E>, refused: impl FnOnce(String) -> ModelHostError)
    -> ModelHostError;
// a walk's ending as a loader's ModelHostError: NoRung is Failed with the walk's reasons (the model off),
// Failed(e) is Failed with e's text, Refused(reason) is refused(reason) (the caller's refusal rule decides); inside a
// compile-ahead capture, mootai_wire::walk_backend_loader uses it when no compile ahead is waiting, and answers
// Unavailable, waiting, as compile_ahead::host_error_for_captured does, when one is; Swift has no twin
```
Rust (`model_runtime_kit_providers`, root): the outcome and compiled-entry reads every Rust ONNX loader shares.
```rust
pub fn rung_error_to_rung_failure(unit: ModelComputeUnit, error: onnx_runtime_lib::RungError, cache_dir: Option<&Path>,
    graph: &Path) -> RungFailure<String>;
// Gap and Providers are Absent; Failed is Refused on macOS's neural-engine rung when one of its refusals is Core ML
// contention (process_policy::is_coreml_contention), and a Refused outcome first removes `graph`'s cached Core ML
// entry from `cache_dir` through onnx_runtime_lib::remove_cached_graph (none when `cache_dir` is None), and its
// reason gains the clear's result: `; the plan was discarded and <n> cache entries removed`, or when the clear fails
// `; the plan was discarded; its cache entries could not be removed: <error>` (OnnxRuntimeLib's error text, never a
// count); with no `cache_dir` the reason is unchanged; else Asset when any refusal is of class NoSuchFile,
// InvalidProtobuf or InvalidGraph; else Failed (a refusal of class Other); pass the cache_dir the rung was opened with
pub fn coreml_entry(cache: &Path, onnx: &Path) -> ModelCompiledEntry;
// InPlace when a plan folder of `cache` for `onnx` (onnx_runtime_lib::cached_graph_entries) holds a
// <digits>_static_mlprogram/model partition; Missing when every such plan folder and partition model can be read and
// none holds the partition, or `cache` does not exist; Unreadable when `cache` cannot be listed, or, unless another
// partition or plan folder holds a compiled model, a plan folder of it for `onnx` cannot be listed, one of its entries
// cannot be read, or one of its compiled partitions' `model` cannot be read (any error other than not-found, a
// partition that is a regular file included)
pub fn onnx_compiled_entry(unit: ModelComputeUnit, cache: Result<Option<&Path>, OnnxRuntimeError>, model: &Path)
    -> ModelCompiledEntry;
// the one entry read for a Rust ONNX rung (ADR 0096); takes the rung's resolved cache
// (onnx_runtime_lib::rung_cache_dir_from_default): on macOS the neural-engine and GPU units read Unreadable when `cache`
// is Err, Missing when it is Ok(None), coreml_entry(cache, model) otherwise; the CPU and every unit off macOS read None
pub fn onnx_compiled_entry_from_default(unit: ModelComputeUnit, default: &Result<PathBuf, OnnxRuntimeError>,
    model: &Path) -> ModelCompiledEntry;
// a unit's compiled entry for a model read from the loader's default cache directory: onnx_compiled_entry over
// unit_cache_dir_from_default(unit, default); the caller supplies the default, and the function never reads it itself
pub fn unit_cache_dir_from_default(unit: ModelComputeUnit, default: &Result<PathBuf, OnnxRuntimeError>)
    -> Result<Option<&Path>, OnnxRuntimeError>;
// a model unit's ONNX compiled-entry cache directory from the default cache directory:
// onnx_runtime_lib::rung_cache_dir_from_default(rung_unit(unit), default); ONNX only, so Swift has no twin
pub fn assets_compiled_entry(entries: &[ModelCompiledEntry]) -> ModelCompiledEntry;
// a model's entry for one unit from its assets' entries: Unreadable if any is; otherwise None if all are (an empty
// slice included); otherwise InPlace if all are; otherwise Missing. Rust twin of
// CoreAIModelLoad.unitEntry(_:assets:cacheRoot:)
pub fn rung_unit(unit: ModelComputeUnit) -> onnx_runtime_lib::ComputeUnit;
// maps each model compute unit to the ONNX Runtime library's unit of the same name (NeuralEngine, Gpu, Cpu)
pub fn refusal_clear_ending(cleared: &Result<usize, OnnxRuntimeError>) -> String;
// the one place the refused reason's ending is built: "; the plan was discarded and {n} cache entries removed" for
// Ok(n), "; the plan was discarded; its cache entries could not be removed: {error}" for Err; callers append it to
// their refusal reason
```
The wire keys are `model`, `requestedUnit`, `unit` and `fallbackReason`, so the `placements` field on the pipe is these
records. Each port also has an internal capture scope, `ModelPlacements.capturing` (Swift task-local, Rust
thread-local): `record` hands the placement to the current scope, and `MootAIWire.backendLoader` /
`mootai_wire::backend_loader` use it to read a load's own placement.
`record(_:startUnit:)` / `record_for` keeps the latest placement per (model, start unit), so a model that runs in
several children (one per requested start unit) has one row per lane. `all()` lists them by model, then by unit:
no unit first, then `gpu`, then `cpu`. A `neural-engine` start unit is keyed as no unit. The mootai child records each
placement its child sends under the child's requested start unit. `takeUnsent()` is not keyed: it returns every
placement recorded since the last call.

### 1a. Compile ahead (ADR 0058, 0062, 0080, 0082, 0107)

Swift (`ModelRuntimeKit`):
```swift
public enum ModelCompileAhead {
    public struct Waiting: Error, Sendable, Equatable { public let model: String; public let reason: String
        public init(model: String) }                       // reason: compilingAheadReason
    // reason: compilingAheadReason when every rung was skipped; else every rung's reason in walk order, joined by "; "
    // no Waiting when a rung after a skip fails with RuntimeFailure.assetMismatch: the walk ends off with that error
    public static let compilingAheadReason: String     // "compiled entry missing; compiling ahead"
    public static let notCompiledAtUseReason: String   // "compiled entry missing; not compiled at use": a skip outside any capture
    public static func compile(_ descriptor: ModelPackageDescriptor, loaders: ModelHostLoaders,
        units: [ModelComputeUnit] = ModelComputeUnit.allCases, judgeTemplateSHA256: String? = nil,
        announce: @escaping @Sendable (_ model: String, _ unit: ModelComputeUnit) -> Void) async -> [ModelUnitCompile]
    public static func compile(model: String, loaders: ModelHostLoaders,
        units: [ModelComputeUnit] = ModelComputeUnit.allCases,
        announce: @escaping @Sendable (_ model: String, _ unit: ModelComputeUnit) -> Void) async -> [ModelUnitCompile]
        // span encoders and pair scorers, by registered model name, through the overload below; a name with neither
        // is failed("not hosted") on every unit
    public static func compile(model: String, units: [ModelComputeUnit] = ModelComputeUnit.allCases,
        announce: @escaping @Sendable (_ model: String, _ unit: ModelComputeUnit) -> Void,
        _ load: (ModelComputeUnit) async throws -> Void) async -> [ModelUnitCompile]
        // a model by name with the caller's load of one unit (the Tiny, from the serving child's start options):
        // the same pinned compile of each unit, with the same outcomes, as the descriptor compile
    public static var pinnedUnit: ModelComputeUnit? { get }
    public static var isCapturingMissing: Bool { get }
    public static func noteMissing(_ unit: ModelComputeUnit)
    public static func capturingMissing<T>(_ body: () async throws -> T) async rethrows
        -> (value: T, missing: [ModelComputeUnit])
    public static func loadAtUse<T>(model: String, queue: ModelCompileAheadQueue = .shared, _ load: () async throws -> T,
        compile: @escaping @Sendable (_ model: String, _ unit: ModelComputeUnit) async -> [ModelUnitCompile]) async throws -> T
        // runs `load` inside a capture, enqueues compile(model, unit) on `queue` for each unit it skipped as Missing
        // except a unit whose key a failed or barred compile has refused in this queue,
        // then returns its value or rethrows its error
}
public struct ModelUnitCompile: Sendable, Equatable {
    public enum Outcome: Sendable, Equatable { case compiled, alreadyCompiled, nothingToCompile, failed(String),
                                               barredByEngineRefusal }
    public let model: String; public let unit: ModelComputeUnit; public let outcome: Outcome
    public init(model: String, unit: ModelComputeUnit, outcome: Outcome)
}
public actor ModelCompileAheadQueue {
    public static let shared: ModelCompileAheadQueue
    public init()
    public typealias CompiledHook = @Sendable (_ model: String, _ unit: ModelComputeUnit,
                                               _ compiles: [ModelUnitCompile]) async -> Void
    public func enqueue(model: String, unit: ModelComputeUnit, _ job: @escaping @Sendable () async -> [ModelUnitCompile])
    public nonisolated func onCompiled(_ hook: @escaping CompiledHook) -> UInt64
    public nonisolated func removeOnCompiled(_ id: UInt64)
    public func queued() -> [String]
    public func holdsJob(for model: String) -> Bool
    public func whenIdle() async
}
extension ModelHost {
    public func recheckAfterCompile(model: String, unit: ModelComputeUnit, compiles: [ModelUnitCompile],
                                    queueHoldsMore: Bool)
    public nonisolated func recheckingAfterCompiles(on queue: ModelCompileAheadQueue)
}
```
Rust (`model_runtime_kit::compile_ahead`; the two `ModelHost` methods are on the root `ModelHost`):
```rust
pub const COMPILING_AHEAD_REASON: &str = "compiled entry missing; compiling ahead";
pub const NOT_COMPILED_AT_USE_REASON: &str = "compiled entry missing; not compiled at use";   // a skip outside any capture
pub struct Waiting { pub model: String, pub reason: String }
// reason: COMPILING_AHEAD_REASON when every rung was skipped; else every rung's reason in walk order, joined by "; "
// no Waiting when a rung after a skip ends in an Asset rung failure (an ONNX Runtime refusal of class NoSuchFile,
// InvalidProtobuf or InvalidGraph): the walk ends off with that failure
pub fn compile(descriptor: &ModelPackageDescriptor, loaders: &ModelHostLoaders, units: &[ModelComputeUnit],
    judge_template_sha256: Option<&str>, announce: impl Fn(&str, ModelComputeUnit) + 'static) -> Vec<ModelUnitCompile>;
pub fn compile_model(model: &str, loaders: &ModelHostLoaders, units: &[ModelComputeUnit],
    announce: impl Fn(&str, ModelComputeUnit) + 'static) -> Vec<ModelUnitCompile>;   // Swift twin: compile(model:...)
pub fn compile_by_model(model: &str, units: &[ModelComputeUnit], announce: impl Fn(&str, ModelComputeUnit) + 'static,
    load: impl Fn(ModelComputeUnit) -> Result<(), ModelHostError>) -> Vec<ModelUnitCompile>;
// compiles a model by name through the caller's load of one unit, each unit pinned, under the process engine-refusal
// policy; Swift twin: compile(model:units:announce:_:); compile_model and compile run through it
pub enum CompileOutcome { Compiled, AlreadyCompiled, NothingToCompile, BarredByEngineRefusal, Failed(String) }
pub struct ModelUnitCompile { pub model: String, pub unit: ModelComputeUnit, pub outcome: CompileOutcome }
pub struct CompileAheadQueue;
impl CompileAheadQueue {
    pub fn new() -> Self; pub fn shared() -> Arc<CompileAheadQueue>;
    pub fn enqueue(&self, model: &str, unit: ModelComputeUnit, job: Box<dyn FnOnce() -> Vec<ModelUnitCompile> + Send>);
    pub fn on_compiled(&self, hook: impl Fn(&str, ModelComputeUnit, &[ModelUnitCompile]) + Send + Sync + 'static) -> u64;
    pub fn remove_on_compiled(&self, id: u64);
    pub fn queued(&self) -> Vec<String>;
    pub fn holds_job_for(&self, model: &str) -> bool;    // Swift twin: holdsJob(for:)
    pub fn wait_idle(&self);                              // blocks; Swift twin: whenIdle() async
}
pub fn pinned_unit() -> Option<ModelComputeUnit>;
pub fn is_capturing_missing() -> bool;
pub fn note_missing(unit: ModelComputeUnit);
pub fn capturing_missing<T>(body: impl FnOnce() -> T) -> (T, Vec<ModelComputeUnit>);
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Captured { pub missing: Vec<ModelComputeUnit>, pub waiting: Option<Waiting>, pub no_rung: Option<String> }
// what one capture saw: the units skipped as Missing, the waiting a walk noted, and a NoRung walk's reasons
pub fn load_at_use<T>(model: &str, queue: &CompileAheadQueue, load: impl FnOnce() -> T,
    compile: impl Fn(&str, ModelComputeUnit) -> Vec<ModelUnitCompile> + Send + Sync + 'static) -> (T, Captured);
// runs `load` inside a capture and enqueues compile(model, unit) on `queue` for each unit in Captured::missing
// except a unit whose key a failed or barred compile has refused in this queue;
// Swift twin: loadAtUse, which rethrows instead of returning Captured
pub fn host_error_for_captured(model: &str, captured: Captured, lost: RuntimeFailure,
    failed: impl FnOnce(RuntimeFailure) -> ModelHostError) -> ModelHostError;
// a load-at-use failure as the host's ModelHostError: Unavailable, waiting, with the queued compile's reason when the
// capture noted a waiting; Failed with the walk's reasons when it noted no rung and `lost` is UnavailableBackend;
// otherwise failed(lost); mootai_wire::backend_loader uses it, and mootai_wire::walk_backend_loader for a failed asset
// check; Swift has no twin, loadAtUse rethrows
impl ModelHost {
    pub fn recheck_after_compile(&self, model: &str, unit: ModelComputeUnit, compiles: &[ModelUnitCompile],
                                 queue_holds_more: bool);
    pub fn recheck_after_compiles_on(&self, queue: &Arc<CompileAheadQueue>);
}
```
A queue key is `<model>@<unit>`: `enqueue` drops a job whose key is already waiting or running, `queued` lists the
running key first, and the hooks run after each job in the order they were added. The compile walk's announce and
outcome records are internal to ModelRuntimeKit and have no rows.

### 2. Registration (loaders and operations)

`ModelHostLoaders` keeps `spanEncoders`, `pairScorers` and `backends`; `backends` is the catch-all, used when no
registration matches. The registrations and operations are two more members, empty by default (Rust: `Default`, so a
struct literal takes `..Default::default()`).

Swift:
```swift
public struct ModelBackendRegistration: Sendable {
    public let name: String                                          // e.g. "llmlingua2-coreai", "fact-judge"
    public let matches: @Sendable (ModelPackageDescriptor) -> Bool
    public let load: ModelHostLoaders.BackendLoader
    public init(name:matches:load:)
}
public struct MootAIOperation: Sendable {                            // an envelope operation another kit serves
    public let name: String                                          // e.g. "extraction"
    public let serves: @Sendable (MootAIProtocol.Request) -> Bool
    public let unit: @Sendable (MootAIProtocol.Request, ModelHost) async -> ModelComputeUnit?
    public let answer: @Sendable (MootAIProtocol.Request, ModelHost) async -> MootAIProtocol.Response
    public init(name:serves:unit:answer:)
}
extension ModelHostLoaders {
    public var backendRegistrations: [ModelBackendRegistration]      // stored, init default []
    public var operations: [MootAIOperation]                         // stored, init default []
    public mutating func register(_ registration: ModelBackendRegistration)
    public mutating func register(_ operation: MootAIOperation)
    public func backendLoader(for descriptor: ModelPackageDescriptor) -> BackendLoader?  // the one match, else backends; 2+ → nil
    public func operation(for request: MootAIProtocol.Request) -> MootAIOperation?       // first that serves
}
extension ModelHost { public nonisolated let loaders: ModelHostLoaders }
```
Rust:
```rust
pub struct BackendRegistration { pub name: String,
    pub matches: Box<dyn Fn(&ModelPackageDescriptor) -> bool + Send + Sync>, pub load: BackendLoader }
pub struct MootAIOperation { pub name: String,
    pub serves: Box<dyn Fn(&WorkerRequest) -> bool + Send + Sync>,
    pub unit: Box<dyn Fn(&WorkerRequest, &ModelHost) -> Option<ModelComputeUnit> + Send + Sync>,
    pub answer: Box<dyn Fn(&WorkerRequest, &ModelHost) -> WorkerResponse + Send + Sync> }
// ModelHostLoaders: pub backend_registrations: Vec<BackendRegistration>, pub operations: Vec<MootAIOperation>
impl ModelHostLoaders {
    pub fn register_backend(&mut self, registration: BackendRegistration);
    pub fn register_operation(&mut self, operation: MootAIOperation);
    pub fn backend_loader_for(&self, descriptor: &ModelPackageDescriptor) -> Option<&BackendLoader>;
    pub fn operation_for(&self, request: &WorkerRequest) -> Option<&MootAIOperation>;
}
pub fn load_registered_backend(registrations: &[BackendRegistration], catch_all: Option<&BackendLoader>,
    descriptor: &ModelPackageDescriptor, judge_template_sha256: Option<&str>)
    -> Option<Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure>>;
impl ModelHost { pub fn loaders(&self) -> &ModelHostLoaders }
```
`ModelHost.loadBackend` / `load_backend` picks its loader with `backendLoader(for:)` / `backend_loader_for`; no loader at
all is `notHosted`. `WorkerRequest` lives in `model_runtime_kit::protocol`, in the same crate as the operation type.

**One loader per model (MODELRUNTIMEKIT_SPEC § The model worker program).** When no registration matches,
`backendLoader(for:)` / `backend_loader_for` falls back to `backends`. When more than one matches, it returns none,
which is `notHosted`, and so the model is `off`: no model is served by two loaders.

Rust `load_registered_backend` loads a package in the caller's own process under the same rule, from a caller-held
registration slice. One match loads through that registration and
returns its backend. None matching loads through `catch_all`, or gives
`None` when there is no catch-all, so the caller can fall through to its own loaders. Two or more give
`UnsupportedPackage`, and nothing loads. A loader's `ModelHostError` reaches the caller as a `RuntimeFailure`, and the
classifier wire's load answer uses the same mapping: `Failed(name)` is the failure that name stands for, or
`UnavailableBackend` for a name no failure has; `EngineRefused` is `ResourceDenied`; `NotHosted` is
`UnsupportedPackage`; anything else is `UnavailableBackend`. An unknown name on the classifier wire is
`unavailableBackend`. Swift has no twin: Swift applies the one-match rule only in `backendLoader(for:)`, which
`ModelHost.loadBackend` calls, and Swift's `ModelHostError` has no `failed` case.

### 3. The envelope (worker protocol 6)

The payloads a kit owns cross as opaque JSON (`MootAIPayload`): `extraction`, `shapedPrompt` and `result`. The
envelope needs none of that kit's types, so several kits can register operations on one wire. In Rust,
`MootAIPayload` wraps serde_json's `RawValue`, so a kit's payload bytes go onto the pipe exactly as the kit serialized
them. In Swift it is a JSON value; the pipe carries the same JSON value (Swift's JSONEncoder fixes no key order).

Swift:
```swift
public enum MootAIProtocol {
    public static let version: UInt32 = 6
    public static let maximumFrameBytes = 16 * 1_024 * 1_024
    public struct Request: Codable, Equatable, Sendable {             // fields public let
        protocolVersion, requestID ("requestId"), extraction: MootAIPayload?, shapedPrompt: MootAIPayload?,
        classifierLoad: ClassifierLoad?, classify: ClassifierRequest?, generate: GenerateRequest?,
        classifierUnload: ClassifierUnload?, encode: EncodeRequest?, score: ScoreRequest?, health: HealthRequest?
        public init(protocolVersion:requestID:extraction:shapedPrompt:classifierLoad:classify:generate:
                    classifierUnload:encode:score:health:)              // all payloads default nil
        public var operationCount: Int; public var isModelOperation: Bool; public var isClassifierOperation: Bool
    }
    public struct Response: Codable, Equatable, Sendable {            // fields public
        protocolVersion, requestID, result: MootAIPayload?, rawOutput: String?, error: String?, errorCode: String?,
        classification: ClassifierOutput?, generation: GenerationOutput?, acknowledgedPackageID ("acknowledgedPackageId"),
        runtimeFailure: String?, placements: [ModelPlacement]?, encoding: EncodeOutput?, scoring: ScoreOutput?,
        slots: ChipSlotCount?, loadState: [ModelLoadStatus]?
        public init(protocolVersion:requestID:result:rawOutput:error:)
        public func carryingPlacements(from: ModelPlacements) -> Response
        public static func rawSuccess(requestID:output:) -> Response
        public static func failure(requestID:error:errorCode:) -> Response
        public static func acknowledgement(requestID:packageID:) -> Response
        public static func classifierFailure(requestID:_ error:) -> Response   // RuntimeFailure by case, a ModelEngineRefusal as resourceDenied, a ModelComputeLadder.NoRung as unavailableBackend, else text
    }
    // public payload structs with public memberwise inits:
    ClassifierLoad, ClassifierLabel, ClassifierRequest, ClassifierUnload, GenerateRequest, GenerationOutput,
    ClassifierScore, ClassifierOutput, EncodeRequest, EncodeOutput, ScoreRequest, ScoreOutput, HealthRequest
    public static func runtimeFailureName(_ failure: RuntimeFailure) -> String
    public static func runtimeFailure(named: String) -> RuntimeFailure?
    public enum ProtocolError: Error, CustomStringConvertible { invalidFrameLength(Int), unexpectedEOF, decode(String) }
    public static func write<T: Encodable>(_ value: T, to handle: FileHandle) throws
    public static func read<T: Decodable>(_ type: T.Type, from handle: FileHandle, allowCleanEOF: Bool = false) throws -> T?
    public enum RequestFrame: Equatable, Sendable { case request(Request), refusedClassifierLoad(RefusedClassifierLoad) }
    public struct RefusedClassifierLoad: Sendable, Equatable {        // a classifierLoad refused at decode
        public let protocolVersion: UInt32; public let requestID: UInt64; public let packageID: String
    }
    public static func readRequest(from handle: FileHandle, allowCleanEOF: Bool = false) throws -> RequestFrame?
        // a classifierLoad whose descriptor has a non-ASCII task kind or language is refusedClassifierLoad, at any
        // protocol version and operation count, when the rest of the frame decodes; every other decode failure
        // throws ProtocolError.decode
}
public enum MootAIPayload: Codable, Equatable, Sendable {             // a JSON value
    case null, bool(Bool), integer(Int64), double(Double), string(String), array([MootAIPayload]), object([String: MootAIPayload])
    public init<T: Encodable>(encoding value: T) throws
    public func decode<T: Decodable>(_ type: T.Type) throws -> T
}
```
`classifierFailure` names a `RuntimeFailure` by case, a `ModelEngineRefusal` as `resourceDenied` and a
`ModelComputeLadder.NoRung` as `unavailableBackend`, each beside its text.
For any other error it gives the text, with `errorCode` set when
the error conforms to `public protocol MootAIWireCoded: Error { var wireCode: String { get } }`, so an error that
conforms keeps its `wireCode` as `errorCode` through the classifier worker loop (`CoreAIClassifierWorkerLoop.answer`).
On the mootai child a failed classifier load answers with the package's load-state code instead (`waiting` or
`modelOff`, else none). A classify or generate the engine refused answers `runtimeFailure` `resourceDenied` with
`errorCode` `waiting` when the package is waiting, and no `errorCode` otherwise. A classify or generate for a package
the child holds no backend for answers `unsupportedPackage` with no `errorCode` and restarts nothing. The Rust classifier path answers only `RuntimeFailure`s, so it has no twin.

Rust (`model_runtime_kit::protocol`):
```rust
pub const PROTOCOL_VERSION: u32 = 6; pub const MAXIMUM_FRAME_BYTES: usize = 16 * 1024 * 1024;
pub struct WorkerRequest { /* the fields of Swift's Request, snake_case, with */ pub extraction: Option<MootAIPayload>, pub shaped_prompt: Option<MootAIPayload>, .. }
impl WorkerRequest { pub fn empty(request_id: u64) -> Self; operation_count; is_model_operation; is_classifier_operation }
pub struct WorkerResponse { /* the fields of Swift's Response, snake_case, with */ pub result: Option<MootAIPayload>, pub placements: Option<Vec<ModelPlacement>>, .. }
impl WorkerResponse { empty, carrying_placements(&ModelPlacements), failure, runtime_failure, acknowledgement,
    classification, generation, raw_success }
#[derive(Clone, Debug)] pub struct MootAIPayload(Box<serde_json::value::RawValue>);  // PartialEq/Eq by its text
impl MootAIPayload { pub fn encoding<T: Serialize>(value: &T) -> Result<Self, String>;
    pub fn decode<T: DeserializeOwned>(&self) -> Result<T, String>; pub fn as_str(&self) -> &str }
// ClassifierLoad, ClassifierLabel, ClassifierRequest, GenerateRequest, GenerationOutput, ClassifierUnload,
// ClassifierScore, ClassifierOutput, EncodeRequest, EncodeOutput, ScoreRequest, ScoreOutput, HealthRequest
pub fn runtime_failure_name(&RuntimeFailure) -> &'static str; pub fn runtime_failure_named(&str) -> Option<RuntimeFailure>; // RuntimeFailure's Display is runtime_failure_name: the same camelCase wire name
pub fn read_frame; pub fn read_frame_or_eof; pub fn read_frame_or_fault; pub enum FrameFault; pub fn write_frame;
```
The Tiny extractor's payload types and helpers (`NuExtractArchitecture`, `ShapedPromptRequest`, `WorkerRequest::tiny_refusal`,
`WorkerResponse::success` / `extraction_failure`, and Swift's `ShapedPrompt` and `Response.success`) belong to
FactExtractionKit, which builds them on `MootAIPayload`.

### 4. The classifier worker loop

Swift: `public enum CoreAIClassifierWorkerLoop { public typealias Load = @Sendable (ModelPackageDescriptor, String?) async throws -> any ModelRuntimeBackend;
public static func serve(input:output:load:placements: ModelPlacements = .shared) async throws;
public static func answer(_:backends: inout [String: any ModelRuntimeBackend], load:) async -> MootAIProtocol.Response }`
(MODELRUNTIMEKIT_SPEC § The mootai child, The classifier worker loop).
Rust (`model_runtime_kit::classifier_worker`): `ClassifierLoader<'a>`, `serve_classifier`, `answer_classifier`,
`run_on_backend`.

### 5. The wire

Swift `public enum MootAIWire`:
```swift
public typealias Request = MootAIProtocol.Request; public typealias Response = MootAIProtocol.Response
public static func backendLoader(_ load: @escaping @Sendable (ModelPackageDescriptor, String?) async throws
    -> any ModelRuntimeBackend) -> ModelHostLoaders.BackendLoader
    // validateAssets() first (spec: the child hashes every listed file before the loader builds), then `load` inside ModelPlacements.capturing, then the placement that load recorded on its task (the last one when it recorded several, none when none), as a HostedPlacement; a ModelEngineRefusal passes through
public static func unit(for request: Request, host: ModelHost) async -> ModelComputeUnit?
public static func noSlot(_ request: Request, on unit: ModelComputeUnit) -> Response
public static func decorate(_ response: Response, host: ModelHost) async -> Response
public static func answer(_ request: Request, host: ModelHost) async -> Response
public static func refusedLoadAnswer(_ refused: MootAIProtocol.RefusedClassifierLoad, host: ModelHost) async -> Response
    // the answer to a refused classifierLoad: the protocol version check, the operation count check, then the host's
    // load order: a loaded package is acknowledged and a load in flight is joined; otherwise the loader and load-state
    // checks of loadBackend run, then unsupportedPackage is recorded and answered
public static func hosted(_ placement: ModelPlacement?) -> HostedPlacement?
public static func failure(_ id: UInt64, model: String, _ error: any Error, host: ModelHost) async -> Response // dead when host.isDead(model:), else the waiting/modelOff code
```
Rust (`model_runtime_kit::mootai_wire`): `backend_loader(load: impl Fn(&ModelPackageDescriptor, Option<&str>) ->
Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure>)` (validate_assets, load inside ModelPlacements::capturing, then the placement that load recorded on its thread: the last one when several, none when none; a failure mapped through
`compile_ahead::host_error_for_captured`, its fallback `Failed(<wire name>)`),
`backend_loader_with_refusal(label: &'static str, load)` (the same, but a `ResourceDenied` maps through
`engine_refused_by_rule(label, <the process rule at that failure>)`: under Wait it becomes
`EngineRefused { model: label, reason: LOAD_STOPPED_BY_REFUSAL_RULE }`, the host's waiting, otherwise `Failed(<wire name>)`),
`walk_backend_loader<E: std::fmt::Display + 'static>(label: &'static str, rule: EngineRefusalRule, load: impl Fn(&ModelPackageDescriptor, Option<&str>) ->
Result<Box<dyn ModelRuntimeBackend>, WalkFailure<E>>) -> BackendLoader` (a loader from a load that returns
`WalkFailure<E>`; every load runs inside `compile_ahead::load_at_use`'s capture, the same as `backend_loader`; a failed
asset check answers as `backend_loader` does; a walk that fails while a compile ahead is waiting answers
`Unavailable { Waiting }`, as `host_error_for_captured`; any other walk failure answers through `host_error_for_walk`:
`NoRung(text)` is `Failed(text)` with the text kept (for example ONNX Runtime's initialisation status), `Failed(e)` is
`Failed(<e's text>)`, and `Refused(reason)` is `engine_refused_by_rule(label, rule)` under the rule the caller passes,
otherwise `Failed(reason)`; the caller passes the same rule its walk runs under, read when it builds the loader;
`backend_loader` stays the loader for loads typed `RuntimeFailure`),
`engine_refused_by_rule(model: &str, rule: EngineRefusalRule) -> Option<ModelHostError>` (the one rule-aware mapping of
an engine refusal: under Wait `Some(EngineRefused { model, reason: LOAD_STOPPED_BY_REFUSAL_RULE })`, under FallBack
`None`, so the caller keeps its own fallback answer), `unit_for(&WorkerRequest, &ModelHost)`, `no_slot`,
`decorate`, `answer(&WorkerRequest, &ModelHost)`, `hosted(Option<ModelPlacement>)`,
`failure(id, model, &ModelHostError, &ModelHost)` (code `dead` when `host.is_dead(model)`, as Swift),
`LOAD_STOPPED_BY_REFUSAL_RULE`.

How dispatch works: `health`, `encode`, `score` and the classifier operations are the wire's own. Any other request
goes to `host.loaders.operation(for:)`. If no operation serves it, the answer is
`failure("mootai serves no operation for this request", errorCode: "modelOff")`, and `unit(for:)` is nil. The wire
takes no extractor: a kit registers its operation (the Tiny extractor's extraction and shaped prompt) as a
`MootAIOperation`. The judge (`BACKEND_ABI`) and LLMLingua are separate registrations, not branches inside the wire.

### 6. The child client

Swift (`ModelRuntimeKit`):
```swift
public struct MootAIChildLimits   // idleSeconds, maximumRequests
public struct MootAIHosting: Sendable, Equatable {
    public var spanEncoder: URL?; public var pairScorer: URL?
    public var workerArguments: [String]?    // the options `mootai serve` takes after `--`
    public init(spanEncoder:pairScorer:workerArguments:); public var isEmpty: Bool
    public func arguments(gpuFirst: Set<String>, startUnit: ModelComputeUnit?) -> [String]
        // span, pair, each --gpu-first <v> sorted, --start-unit <unit> when set, then -- and the worker options
}
public enum MootAIFailure: Error, Sendable, Equatable, CustomStringConvertible {
    case previousChildNotExited(processID: Int32, waitedSeconds: TimeInterval)
    case unavailable(String)          // the child cannot start ("mootai executable is unavailable", "start <name>: ...")
    case inferenceFailed(String)      // "mootai child died twice on one request: <reason>"
    case malformedResponse(String)    // "mootai answered out of protocol: <reason>", and an answer missing its payload
    case timedOut(String)             // "mootai request deadline exceeded": classify, generate, extraction, and an encode or score past modelRunTimeout; a load or unload never times out
    case answered(code: String?, message: String)   // the child's own error answer: its wire code (waiting, modelOff,
                                                    // unavailable, ...) and text, for each kit's client to map
}
// A RuntimeFailure the answer names is thrown as that RuntimeFailure (an unknown name is malformedResponse).
public actor MootAIChild {
    public static let maximumDeathsInARow: Int; public static let cooldownSeconds: TimeInterval
    public static let exchangeGraceSeconds: TimeInterval   // 10
    public static func exchangeTimeout(deadline: Int64?, fallback: TimeInterval, now: Date = Date()) -> TimeInterval
    public static let predictionBoundSeconds: TimeInterval   // 30
    public static func modelRunTimeout(predictions: Int) -> TimeInterval
        // min(86_400, 30 × max(1, predictions)) + exchangeGraceSeconds: the encode / score watchdog
    public init(executableURL:argumentsPrefix:limits:uptime:onChildDeath:) throws   // throws MootAIFailure.unavailable
    public func childLaunches() async -> UInt64; public func host(_ change: (inout MootAIHosting) -> Void) async
    public func currentHosting() -> MootAIHosting; public func health() async -> MootAIHealth?
    public func backend(descriptor:judgeTemplateSHA256:) async throws -> MootAIBackend
    public func exchange(model: String?, startUnit: ModelComputeUnit? = nil, packageID: String? = nil,
        timeoutSeconds: TimeInterval, answersWork: Bool,
        _ build: @Sendable (UInt64) -> MootAIProtocol.Request) async throws -> MootAIProtocol.Response
    public nonisolated func addMemoryOwner(_:); public nonisolated func removeMemoryOwner(_:)
    public nonisolated func residentBytes(owner:) -> Int64?; public func stopIfUnused() async -> Bool
}
public struct MootAIHealth; public struct MootAIBackend: ModelRuntimeBackend
```
`MootAIChild` supervises `mootai serve` children, keyed by package id or by model name and requested start unit;
`host`, `childLaunches` and `stopIfUnused` are async; a child death during a load or run restarts that model's child
one unit lower; a death on the CPU fails with `inferenceFailed("mootai child died on its last unit (cpu): <reason>")`.
Rust does the same (`InferenceFailed`).

**Start unit.** `exchange` takes an optional start unit (Rust `exchange_on_unit`). A model's child is keyed by the model
and that unit: none (or `neural-engine`) starts the child without `--start-unit`, and `gpu` or `cpu` starts it with
`--start-unit gpu` or `--start-unit cpu`. Two calls naming the same model and unit share one child; different units
run separate children of the same model, under the same wire name. A request routed by package ignores the unit. The
requested unit is a ceiling: the child moves up only as far as that unit, and a move-up above it is dropped. Idle exit
clears the GPU-first set and returns the start to the requested unit.

**Watchdogs.** `encode` and `score` take no watchdog from the caller: their `timeoutSeconds` / `timeout` is not used.
The request that runs the lazy load (the model not yet loaded in that child) has no watchdog. After the load, each
request waits `modelRunTimeout(predictions:)` / `model_run_timeout`: 30 s per text (encode) or passage (score), capped
at a day, plus the 10 s grace. Every other request keeps the caller's timeout.

**Dead mark.** An answer whose code is `dead` (the child's encoder or scorer has marked itself dead) ends that child as
a watchdog expiry does: no move-down, counted toward the breaker, and its other requests resent once on the same unit.
The call fails `inferenceFailed` with the child's error text. The caller never sees the `dead` code.

`MootAIBackend.classify`/`generate` throw `ModelEngineRefusal` when the child's final answer (after any GPU-first restart and
resend) is `resourceDenied` beside errorCode `waiting`; `resourceDenied` with no errorCode stays `RuntimeFailure.resourceDenied`.
Rust (`model_runtime_kit::mootai_child`): `MootAIChild` (`new`, `with_clock`, `child_launches`,
`requests_in_flight`, `is_running`, `host`, `current_hosting`, `health`, `add_memory_owner`,
`remove_memory_owner`, `resident_bytes`, `backend`, `load_backend`, `stop_if_unused`, `exchange`, and
`exchange_on_unit(&self, model: Option<&str>, start_unit: Option<ModelComputeUnit>, package_id: Option<&str>,
timeout: Duration, answers_work: bool, build: &dyn Fn(u64) -> WorkerRequest, cancelled: &AtomicBool) ->
Result<(WorkerResponse, u64), MootAIFailure>`, where `exchange(model, ...)` is `exchange_on_unit(model, None, ...)`;
constants `MAXIMUM_DEATHS_IN_A_ROW`, `COOLDOWN_SECONDS`, `CRASH_SIGNALS`),
`model_run_timeout(predictions: usize) -> Duration` and `PREDICTION_BOUND: Duration` (30 s), the Swift
`modelRunTimeout` and `predictionBoundSeconds`,
`impl ModelRuntimeBackendFactory for MootAIChild`, `MootAIChildLimits`, `MootAIHosting { span_encoder, pair_scorer,
worker_arguments: Option<Vec<OsString>> }` (`is_empty`, `arguments(&self, gpu_first: &BTreeSet<String>, start_unit:
Option<ModelComputeUnit>) -> Vec<OsString>`, the Swift order), `MootAIHealth`, `MootAIBackend`, `MootAIUptime`, `MootAIDeathReport`,
`EXCHANGE_GRACE`, `exchange_timeout`, and
`pub enum MootAIFailure { Runtime(RuntimeFailure), PreviousChildNotExited { .. }, Unavailable(String),
InferenceFailed(String), MalformedResponse(String), TimedOut(String), Answered { code: Option<String>, message: String } }`
with `runtime_failure()`: `Runtime` gives its own failure, `TimedOut` gives `DeadlineExceeded`, `Unavailable` and
`PreviousChildNotExited` give `UnavailableBackend`, `MalformedResponse` gives `MalformedOutput`, and `InferenceFailed`
gives `InferenceFailed`. `Answered` is mapped by its code: `unavailable`, `waiting` and `modelOff` give
`UnavailableBackend`, `malformedResponse` gives `MalformedOutput`, `needsSubdivision` gives `RequestLimitExceeded`,
`timedOut` gives `DeadlineExceeded`, and any other code gives `InferenceFailed`. `new` and `with_clock`
return `Result<Self, MootAIFailure>`.

The Tiny extractor's client (`MootAINuExtractClient`, `MootAIChild::hosts` and `HOSTED_ARCHITECTURES`, and
`MootAIFailure::into_extraction_error` in Rust; the Tiny client in Swift) belongs to FactExtractionKit.

### 7. The package receipt

Swift: `public struct ModelPackageReceipt` (`fileName`, `schemaVersion`, `measuredPeakBytes`,
`url(in:)`, `url(beside:)`, `init(in:)`, `init(data:)`), throwing `ModelPackageReceiptError` (`unavailable(String)`,
`invalid(String)`, `tampered(String)`; the description, and the Rust Display, is the message alone, and a read that
fails says "export receipt …"). `tampered` is a symlink, a file over `maximumBytes`, or a directory, FIFO, socket or
other non-regular file at the receipt path. `unavailable` is a receipt that is missing, cannot be opened or cannot be
read. `invalid` is a receipt that does not parse, has an unsupported schema, or holds an empty or nonpositive value.
`public enum ModelReceiptFile` holds the reading rules every export receipt shares: `fileName`, `maximumBytes`,
`readBytes(at:)`, `readBytesIfPresent(at:)` (nil only when the receipt is absent), `name(beside:)`
(`<asset file name>.export-receipt.json`), `hasStrictSpelling(_:)` and `jsonInteger(_:)`. FactExtractionKit's
`NuExtractExportReceipt` (NuExtract's `prefillTokens`) reads through `ModelReceiptFile`.
Rust (`model_runtime_kit::export_receipt`): `FILE_NAME`, `SCHEMA_VERSION`, `MAXIMUM_BYTES`, `read_bytes`,
`read_bytes_if_present` (`Ok(None)` only when the receipt is absent), `receipt_name_beside`,
`ModelPackageReceipt` (`path_in`, `path_beside`, `in_directory`, `from_slice`), `ModelPackageReceiptError`
(`Unavailable`, `Invalid`, `Tampered`).

### 8. Providers

Swift (`ModelRuntimeKitProviders`, macOS with Core AI):
```swift
public protocol CoreAIEngineCompileGuard: Sendable {   // CorpusKit's CoreAIEngineGuard.compile, behind a seam
    func compile<T>(_ asset: URL, _ load: () async throws -> T) async throws -> T
}
public enum CoreAIModelLoad {
    public static var engineGuard: (any CoreAIEngineCompileGuard)? { get set }   // process-set; nil runs the engine rung unguarded
    public static func load<T>(_ url: URL, name: String, preferring: ModelComputeUnit, recordingIn: ModelPlacements = .shared,
        rule:gpuFirst:startUnit:refusedInProcess:noteRefusal:, cacheRoot: URL = CoreAICompiledCache.defaultRoot,
        engineRetryDelays: [Duration] = [], _ compile: (SpecializationOptions) async throws -> T) async throws -> T
        // walks ModelComputeLadder.load; throws ModelComputeLadder.NoRung, unmapped, when a walk outside any capture
        // skipped every rung for a missing compiled entry and tried none
    public static func load<T>(_ assets: [URL], name: String, preferring: ModelComputeUnit, recordingIn: ModelPlacements = .shared,
        rule:gpuFirst:startUnit:refusedInProcess:noteRefusal:, cacheRoot: URL = CoreAICompiledCache.defaultRoot,
        engineRetryDelays: [Duration] = [], excluding: Set<ModelComputeUnit> = [],
        _ compile: (SpecializationOptions) async throws -> T) async throws -> T
        // one ladder walk over every asset; `excluding` is passed to the ladder walk
    public static func loadOnEngine<T>(_ assets: [URL], by engineGuard: (any CoreAIEngineCompileGuard)?, cacheRoot: URL,
        engineRetryDelays: [Duration], _ compile: (SpecializationOptions) async throws -> T) async throws -> T
        // the engine rung alone: Neural Engine options only, no GPU fall; 1 + delays.count tries, retrying only
        // waiting-load refusals (engine refusal, not the GPU-fallback marker); throws the raw error, or
        // CoreAIPurgedCompiledProgram at once under a pinned compile-ahead.
    @TaskLocal public static var unitEntryReader: @Sendable (URL, ModelComputeUnit) throws -> Bool
        // whether Core AI's cache holds an asset's compiled model for a unit; the seam the compiled-entry read calls
    public static func model(contentsOf: URL, preferring: ModelComputeUnit, name: String, recordingIn:) async throws -> AIModel
    public static func model<T>(contentsOf: URL, preferring: ModelComputeUnit, name: String, recordingIn: ModelPlacements = .shared,
        excluding: Set<ModelComputeUnit> = [], loading: (AIModel) async throws -> T) async throws -> T
        // `loading` runs inside the same rung as the model open, so the engine guard's purge recovery and the compute ladder cover the function loads; with `modelStandIn` set, it runs on the stand-in's model and no ladder walk runs, so `excluding` has no effect; otherwise `excluding` is passed to the ladder walk
    @TaskLocal public static var modelStandIn: (@Sendable (URL, ModelComputeUnit, String) async throws -> AIModel)?
}
public enum CoreAIScalar: Sendable, Equatable { case int16, int32, float16, float32, other }
public struct CoreAIValueDescription: Sendable, Equatable { public var shape: [Int]; public var scalar: CoreAIScalar; public init(shape: [Int], scalar: CoreAIScalar) }
public enum CoreAIFunctionDescriber {   // a non-ndArray value: shape [], .other; any other scalar type: .other
    public static func inputs(of: InferenceFunction) -> [String: CoreAIValueDescription]
    public static func outputs(of: InferenceFunction) -> [String: CoreAIValueDescription]
}
public enum CoreAICompiledCache {   // Core AI's compiled cache: <root>/<kern.osversion>/<folder>/<entry name>/, folder = cacheFolderName()
    public static let productProcessNames: [String]   // ["mootai", "mootx01", "mootx01-daemon"]
    public static var defaultRoot: URL                 // <user Caches>/coreai-cache
    public struct ClearError: LocalizedError, CustomStringConvertible { public let description: String }
    public static func entryNames(inPackage package: URL) throws -> [String]   // from each .aimodel/main.hash under the package, sorted
    public static func entryNames(descriptor: ModelPackageDescriptor) throws -> [String]   // the .aimodel/main.hash files it lists
    public static func isEntryName(_ name: String) -> Bool        // 64 lowercase hex digits
    public static func isProcessName(_ name: String) -> Bool      // one path component
    public static func isMainHash(_ file: URL) -> Bool            // main.hash inside an .aimodel directory
    public static func entryName(hashFile file: URL) throws -> String?   // the 32-byte hash as hex; nil when not 32 bytes
    public static var currentOSVersion: String                    // sysctl kern.osversion
    public static func cacheFolderName(bundleIdentifier: String? = Bundle.main.bundleIdentifier,
                                       processName: String = ProcessInfo.processInfo.processName) -> String
        // the bundle id when the process has one, else the process name
    public static func entry(asset: URL, root: URL = defaultRoot, osVersion: String = currentOSVersion,
                             folderName: String = cacheFolderName(),
                             readsEntry: (URL) throws -> Bool) -> ModelCompiledEntry
        // .inPlace only when the asset's entry directory is real and readsEntry(asset) is true; a throw is .missing;
        // .unreadable when its main.hash is missing, cannot be read or is not 32 bytes, or its entry path cannot be read;
        // never .none, which is only for a unit that keeps no compiled entry (ADR 0131); a several-asset unit's entry is
        // .unreadable when any asset's is
    @discardableResult public static func clear(package: URL, root: URL = defaultRoot,
        processNames: [String] = productProcessNames, folderName: String = cacheFolderName(),
        deleting: (URL) throws -> Void = deleteEntries) throws -> [URL]
        // Core AI's deleteEntries first, for an asset in place for this process; then the entries by name, under
        // processNames and folderName
    @discardableResult public static func clear(entryNames: [String], root: URL = defaultRoot,
        processNames: [String] = productProcessNames) throws -> [URL]   // processNames: the cache folder names to clear
        // under (a process name, or a bundle identifier from clear(package:)'s folderName); refuses an entry name that
        // is not 64 lowercase hex digits and a folder name that is not one path component (isProcessName)
    @discardableResult public static func purge(package: URL, root: URL = defaultRoot, folderName: String = cacheFolderName(),
        deleting: (URL) throws -> Void = deleteEntries) throws -> [URL]
        // Core AI's deleteEntries (aned's copy) for every asset of the package, in place or not, only when root is the
        // default root (any other root gets the directory removal alone); then the product's entries by name under
        // folderName, in every OS-version folder of root, even when a delete threw; when only the delete fails it
        // throws that failure after the clear; when the delete and the clear both fail it throws one ClearError
        // naming both; returns the asset directories (ADR 0063)
    public static func isPurgedSpecialization(_ error: any Error) -> Bool   // the purge signature (CORPUSKIT_SPEC § The Neural Engine rule)
}
public enum CoreAIEngineMarkers {   // the engine-refusal lines Core AI writes to the process log (CORPUSKIT_SPEC § The Neural Engine rule)
    public static let gpuFallbackMarker: String   // "Full compile with ANE as preferred device failed"
    public static let refusalMarkers: [String]    // ["ANE load failed!", gpuFallbackMarker]
    public static func markers(in messages: [String]) -> [String]   // the messages that contain any refusal marker, in order
}
public protocol CoreAIMarkedRefusal: Error {   // a refusal that carries the refusal markers its process log showed
    var markers: [String] { get }
}
public enum LLMLinguaHostRegistration {
    public static let registration: ModelBackendRegistration   // llmlingua2-{mbert,xlmr}-coreai at fp16 and w8a16, on the ladder as "llmlingua"; loads through loadBackend
    public static func loadBackend(_ descriptor: ModelPackageDescriptor) async throws -> any ModelRuntimeBackend
        // the ladder from the form's preferred unit (fp16 split: Neural Engine, unless the process's gpu-first set names llmlingua; w8a16, fp32: GPU), recorded as "llmlingua";
        // throws unsupportedPackage (no form serves the precision), assetMismatch (modelLocations, or a model file Core AI cannot open as a model), or the last rung's failure.
        // Does not set CoreAIModelLoad.engineGuard: a calling process that wants the guard sets it first.
}
```
`CoreAIEngineCompileGuard`, `CoreAIScalar`, `CoreAIValueDescription`, `CoreAIFunctionDescriber`, `CoreAICompiledCache`, `CoreAIEngineMarkers` and `CoreAIMarkedRefusal` have no Rust twin (the Rust port has no Core AI). `CoreAIScalar`, `CoreAIValueDescription`, `CoreAIEngineMarkers` and `CoreAIMarkedRefusal` compile on every platform; `CoreAICompiledCache` on every Apple platform, where its `deleteEntries` default does nothing without Core AI; `CoreAIFunctionDescriber` only on macOS with Core AI.
Rust (`model_runtime_kit_providers`): `pub fn llmlingua_host_registration(engine_check: Option<EngineCheck>) ->
BackendRegistration`. It matches `llmlingua2-mbert-onnx` / `llmlingua2-xlmr-onnx`, loads through
`load_llmlingua_onnx_backend`, and maps a load's `ResourceDenied` under the Wait rule to
`EngineRefused { model: "llmlingua", .. }`. `pub fn load_llmlingua_onnx_backend(descriptor: &ModelPackageDescriptor,
engine_check: Option<EngineCheck>) -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure>` loads one package through
`LLMLinguaOnnxBackendFactory` with its `ort-library` asset (the ONNX Runtime library), the process's ONNX Runtime
thread count and `engine_check` when given. It refuses a precision no form serves `UnsupportedPackage` before it
looks for that asset, then is `AssetMismatch` without one; it logs the placement once and records `llmlingua` in
`ModelPlacements::shared`. A process that loads LLMLingua in-process passes its own engine check. Swift twin:
`LLMLinguaHostRegistration.loadBackend(_:)`.

### As built
- An unload and a `health` take no slot: `MootAIWire.unit(for:)` / `mootai_wire::unit_for` return none for `classifierUnload`.
- A `classifierLoad` whose descriptor the identity rule refuses takes no slot either, in both ports, fresh or with its
  package running: it is answered at once with `runtimeFailure` `unsupportedPackage`, the identity refusal's text and no
  `errorCode`, never `noSlot`.
- A `classifierLoad` for a package no registration serves (and no catch-all), or one two registrations match, is
  refused `runtimeFailure: unsupportedPackage` with `errorCode` from its load state (`modelOff`), in both ports.
- `MootAIFailure` prints the message alone in both ports for `unavailable`, `inferenceFailed`, `malformedResponse`,
  `timedOut` and `answered`; `previousChildNotExited` keeps its text; Rust `Runtime` prints `mootai: <wire name>` (e.g. `mootai: resourceDenied`).
- Swift `MootAIChild` makes `addMemoryOwner`, `removeMemoryOwner`, `residentBytes(owner:)` and `stopIfUnused` public;
  their Rust twins are `pub`.
- `ModelPackageReceiptError` read failures say "export receipt is missing beside the model" (`unavailable`),
  "export receipt could not be opened" (`unavailable`), "export receipt could not be read" (`unavailable`) and
  "export receipt is not a regular file within the size bound" (`tampered`).
- The Swift child's tests are in the integration group (they run real child processes).

## Resident base with LoRA adapters

One base model is loaded once; each step takes an adapter choice (the base's zero adapter, or the adapter the request
names), and the chosen adapter's tensors are fed to the graph beside the caller's step inputs.

### Files

- Base: `base-manifest.json` at the package root, keys `checkpoint_sha256` and `adapter_inputs` [{`name`, `layer`,
  `projection`, `role` "A"|"B", `shape`, `dtype` "float16"}]. Also at the root: `tokenizer.json` and one
  `export-receipt.json`. The Core AI base has one `.aimodel` with functions `prefill_b`, `decode_b` and `extend_b`;
  the ONNX base has `prefill_b.onnx` and `decode_b.onnx` with their `.data` files, plus `extend_b.onnx` when it has an
  extend. The token input is `input_ids` (Int32). Both runtimes' bases have identical `adapter_inputs`, so one adapter
  package serves both (Spec § Resident base with LoRA adapters, Base package layout; ADR 0324).
- Adapter: `adapter-manifest.json` plus `adapter.safetensors`. Manifest keys: `form` "runtime-lora-v1", `adapter_id`,
  `base_checkpoint_sha256`, `rank`, `alpha` (positive whole numbers), `projections`, `tensors` [{`name`, `shape`,
  `dtype` "float16"}] in base feed order, `templates`. The safetensors header spells the type "F16".
- Duplicate JSON keys are refused in both manifests and in the safetensors header.
- A base directory with an install record is verified before anything else is read, and the record must list the
  manifest; a base directory with no record loads without that check (development). An adapter directory must have an
  install record: with none, the adapter is refused as `adapterNotInstalled(adapter: <directory name>)` /
  `LoraRefusal::AdapterNotInstalled`; with one, the record is verified before anything else is read and must list
  `adapter-manifest.json` and `adapter.safetensors`. An adapter's installed bytes always come from its record.
- At load, each role "B" tensor is scaled by `alpha / rank`.

### Core (`ModelRuntimeKit`; `model_runtime_kit`, root)

| Swift | Rust |
|---|---|
| `LoRABaseManifest` (`fileName`, `checkpointSHA256`, `adapterInputs`, `projections`, `init(data:)`, `read(directory:)`) | `LoraBaseManifest` (`from_slice`, `projections`), `read_lora_base_manifest(dir)` |
| `LoRAInputSpec` (`name`, `layer`, `projection`, `role: LoRARole` `a`/`b`, `shape`, `dtype`; `float16`) | `LoraInputSpec`, `LoraRole` `A`/`B`, `LORA_FLOAT16` |
| `LoRAAdapterManifest` (`fileName`, `form`, `init(data:package:)`), `LoRATensorSpec` | `LoraAdapterManifest::from_slice`, `LORA_MANIFEST_FORM`, `LoraTensorSpec` |
| `LoRATensorFile` (`fileName`, `tensors`, `init(data:adapter:)`), `LoRATensor` (`name`, `shape`, `bits`) | `LoraTensorFile::from_slice`, `LoraTensor` |
| `LoRAAdapter` (`adapterID`, `rank`, `alpha`, `templates`, `tensors`, `installedBytes`), `load(directory:base:)`, `zero(base:)` | `LoraAdapter`, `load_lora_adapter(dir, base)`, `lora_zero_adapter(base)` |
| `LoRAAdapterBoundRequest` (`requestID`, `adapterID`, `renderedInput`, `maximumOutputTokens`, `deadline`) | `LoraAdapterBoundRequest` (`deadline_millis`) |
| `actor LoRAAdapterCache(base:manager:locate:)`: `adapter(for:)`, `adapter(id:)`, `release(adapterID:)` | `LoraAdapterCache::new(base, manager, locate)`: `adapter_for`, `adapter_by_id`, `release_adapter` |
| `ResidentAdapterChoice` (`zero`, `named`), `adapter(for:base:cache:)`: `zero` is `LoRAAdapter.zero(base:)`, `named` is the cache's `adapter(for:)` | `ResidentAdapterChoice` (`Zero`, `Named`), `resolve_resident_adapter(choice, request, base, cache)`: `Zero` is `lora_zero_adapter(base)`, `Named` is the cache's `adapter_for` |
| `LoRACheck.check(_:against:)` | `lora_check` |
| `LoRACheck.checkTensorFile(_ file: LoRATensorFile, against manifest: LoRAAdapterManifest) throws(LoRARefusal)` | `lora_check_tensor_file(manifest: &LoraAdapterManifest, file: &LoraTensorFile) -> Result<(), LoraRefusal>` |
| `LoRAScale.scaled(_:alpha:rank:)` | `lora_scale` |
| `LoRAFeed.bind(_:base:stepInputs:)` | `lora_feed` |
| `LoRAGraphInput`, `LoRAGraphInputCheck.check(_:inputs:graph:)` | `LoraGraphInput`, `lora_check_graph_inputs` |
| `ResidentStepLayout` (`init(names:shape:elementType:extendChunkLength:) throws(RuntimeFailure)`, `names`, `shape`, `elementType`, `extendChunkLength: Int?`, `kvMax`; static `stateNames`, `presentPrefix`) | `ResidentStepLayout::new(names, shape, element_type, extend_chunk_length) -> Result<Self, RuntimeFailure>`; private fields, read through `names()`, `shape()`, `element_type()`, `extend_chunk_length()`, `kv_max()`; `STATE_NAMES`, `PRESENT_PREFIX` |
| `ResidentStepLayout.read(_:graphs:requiringPresent:extendTokenShape:)` | `read_resident_step_layout(base, graphs, requiring_present, extend_token_shape)` |
| `LoRAPrefillLength.read(inputShape:)` | `lora_prefill_length` |
| `LoRAElementCount.of(_:)` | `lora_element_count` |
| `JSONDuplicateKey.first(in:)` | `json_duplicate_key` |
| `LoRABaseCharge.bytes(measuredPeakBytes:installed:)`, `rootMeasuredPeak(in:) throws -> Int64?` (the `measured_peak_bytes` of `<directory>/export-receipt.json`; nil when it is missing, unreadable, unparsable or has no peak; throws `ModelPackageReceiptError.tampered` for a symlinked, oversized or non-regular receipt) | `lora_base_charge`, `lora_base_root_peak(directory: &Path) -> Result<Option<i64>, ModelPackageReceiptError>` (same outcomes; `Err(Tampered)`) |
| `ResidentBaseStep` (`prefill`, `decode`, `extend`) | `ResidentBaseStep` |
| `ResidentBaseAsset` (`step`, `path`, `function?`, `files`: every install-record pin whose path equals the asset path or lies under it, sorted by path, paths as the record writes them; one entry for a single-file (ONNX) asset, every pinned file inside a directory (Core AI `.aimodel`) asset; empty without a record; `[InstalledModelPackage.File]`) | `ResidentBaseAsset` (`files: Vec<PinnedFile>`) |
| `ResidentBaseLoadRecord` (`kvMax`, `prefillInputLength`, `boundAdapterInputCount`, `boundAdapter`, `advertisedMaximumInput`, `assets`, `runID`; static `advertisedMaximumInput` 2048; `kvMax` is the step layout's cache dim 3) | `ResidentBaseLoadRecord`, `ADVERTISED_MAXIMUM_INPUT` |

The constructor refuses with `assetMismatch` (Rust `Err(RuntimeFailure::AssetMismatch)`) unless `shape` has rank 5 with
every dim positive, `elementType` / `element_type` is `"float16"`, and `extendChunkLength` / `extend_chunk_length` is
nil or positive. The reader passes the two state names and `"float16"`; `kvMax` / `kv_max()` is `shape[3]`. Reading the layout from the loaded graphs'
tensors throws `assetMismatch` (Rust `Err(RuntimeFailure::AssetMismatch)`) when:

- a cache is missing from a graph (or a `present_cache_*` is missing when `requiringPresent` / `requiring_present`);
- a cache (or a required present) is not float16, or a cache is not rank 5 or has a dim of 0 or less;
- shapes differ across caches, required presents or graphs;
- dim 0 is not the number of distinct `adapter_inputs` layers;
- the extend token input's last dim is not positive.

`checkTensorFile` / `lora_check_tensor_file` checks a parsed `adapter.safetensors` against its manifest, without a base.
Names come first (`tensorNamesMismatch`, with sorted missing and unexpected names). Then, for each manifest tensor in
manifest order: `unsupportedDType` when the manifest dtype is not `float16`, then `shapeMismatch` (expected is the
manifest shape, found is the file shape). The parser (`LoRATensorFile(data:adapter:)` / `LoraTensorFile::from_slice`)
checks byte length and the file's dtype. Rank and the base are checked at load by `LoRACheck.check` / `lora_check`.

The base charge is the larger of the measured peak and the install record's file bytes. The measured peak is read from
the base's root receipt, `<directory>/export-receipt.json`.

`LoRARefusal` / `LoraRefusal` cases (Rust PascalCase): `malformedBaseManifest`, `missingAdapterID`,
`malformedManifest`, `baseChecksumMismatch`, `projectionListMismatch`, `tensorNamesMismatch`, `shapeMismatch`,
`unsupportedDType`, `rankMismatch`, `tensorSizeMismatch`, `malformedTensorFile`, `adapterNotInstalled`, `noAdapter`,
`resourceDenied`, `adapterInputInStep`. `Tests/Conformance/lora_refusal_text_v1.json` pins their text in both ports.

When the adapter's tensor names match the base's adapter inputs as a set but not in order, binding (`LoRAFeed.bind` /
`lora_feed`) refuses with `malformedManifest(adapter:, reason: "tensors are not in feed order")` /
`LoraRefusal::MalformedManifest`, the same text as the load check.

### Providers

```swift
// ModelRuntimeKitProviders
public protocol ResidentBase: Sendable {
    associatedtype StepInputs
    associatedtype StepStates: ~Copyable
    associatedtype StepOutputs: ~Copyable
    var baseManifest: LoRABaseManifest { get }
    var chargeBytes: Int64 { get }
    var loadRecord: ResidentBaseLoadRecord { get }
    var stepLayout: ResidentStepLayout { get }
    func freshStates() throws -> StepStates      // states ready for prefill
    func adapter(for request: LoRAAdapterBoundRequest) async throws -> LoRAAdapter
    func prefill(_ request: LoRAAdapterBoundRequest, adapter: ResidentAdapterChoice, inputs: StepInputs, states: inout StepStates) async throws -> StepOutputs
    func decode(_ request: LoRAAdapterBoundRequest, adapter: ResidentAdapterChoice, inputs: StepInputs, states: inout StepStates) async throws -> StepOutputs
    func extend(_ request: LoRAAdapterBoundRequest, adapter: ResidentAdapterChoice, inputs: StepInputs, states: inout StepStates) async throws -> StepOutputs
}
// macOS with Core AI: StepInputs [String: NDArray], StepStates [String: NDArray] (owned float16 cache_k/cache_v),
// StepOutputs InferenceFunction.Outputs
public final class CoreAIResidentBase: ResidentBase {
    public static func load(directory: URL, asset: String, prefill: String, decode: String, extend: String?,
                            tokenInput: String, cache: LoRAAdapterCache,
                            preferring: ModelComputeUnit) async throws -> CoreAIResidentBase   // one asset; prefill, decode, extend are function names. The load walks the neural engine and the GPU only, from the preferred unit, never the CPU; outside a compile-ahead capture, a walk in which a tried rung failed throws the last failed rung's error, else ModelComputeLadder.NoRung naming each rung; inside one, a skipped unit throws ModelCompileAhead.Waiting and the walk waits; an empty walk (CPU preferred, or a cpu start unit) throws NoRung with reason "cpu: not tried for a resident base" in both cases
    public func descriptor(for step: ResidentBaseStep) -> InferenceFunctionDescriptor?   // read-only Core AI descriptor of the loaded function; nil for a step not loaded; adds no check
}
```

```rust
// model_runtime_kit_providers
pub trait ResidentBase: Send + Sync {
    type StepInputs; type StepOutputs;
    fn base_manifest(&self) -> &LoraBaseManifest;
    fn step_layout(&self) -> &ResidentStepLayout;
    fn fresh_states(&self) -> Result<Self::StepInputs, Box<dyn Error + Send + Sync>>;   // zeroed f16 cache_k/cache_v
    fn charge_bytes(&self) -> i64;
    fn load_record(&self) -> &ResidentBaseLoadRecord;
    fn adapter_for(&self, request: &LoraAdapterBoundRequest) -> Result<Arc<LoraAdapter>, LoraRefusal>;
    fn prefill(&self, request: &LoraAdapterBoundRequest, adapter: ResidentAdapterChoice, inputs: Self::StepInputs) -> Result<Self::StepOutputs, Box<dyn Error + Send + Sync>>;
    fn decode(..);   // as prefill
    fn extend(..);   // as prefill
}
pub struct OnnxResidentBase;   // StepInputs = StepOutputs = Vec<(String, ort::value::DynValue)>; one locked session per graph
impl OnnxResidentBase {
    pub fn load(dir: &Path, prefill: &str, decode: &str, extend: Option<&str>, token_input: &str,
        cache: Arc<LoraAdapterCache>, unit: ModelComputeUnit) -> Result<Self, Box<dyn Error + Send + Sync>>;   // prefill, decode, extend are graph paths in dir
}
```

Load reads the step layout from every loaded step graph. A step's returned states feed the next step unchanged.

- Core AI: `extendChunkLength` is the last dim of the extend function's token input. Load checks that the `cache_k`
  and `cache_v` state shapes agree across the step functions (`requiringPresent` is false). Each step moves the two
  caches from `states` into the function's state views and back, also when it throws; a missing cache throws
  `inferenceFailed`.
- ONNX: `OnnxResidentBase` reads the layout from each graph's `cache_k`/`cache_v` inputs and
  `present_cache_k`/`present_cache_v` outputs, and checks that the presents match the caches (`requiring_present` is
  true; this check is ONNX only). Step outputs rename `present_cache_*` to `cache_*`. A graph whose KV state is named
  `past_key_values.*` has no `cache_k`/`cache_v`, so load refuses it as `AssetMismatch`.

Runs of one step exclude each other in both ports: one run of a step at a time. Different steps may run at the same
time. No order is promised among runs waiting for a step.

A step reads only the request's `deadline` and, under `named`, its `adapterID`; `renderedInput` and
`maximumOutputTokens` are the caller's. It refuses, in order: a passed deadline (`deadlineExceeded`); under `named`, an
empty adapter id (`noAdapter`), then the adapter's load refusals; a step input named like an adapter input
(`adapterInputInStep`); extend on a base loaded without it (`unsupportedPackage`); on Core AI, a `states` value without
`cache_k` or `cache_v` (`inferenceFailed`). `zero` never consults the cache, so a zero step runs with no adapter cached;
`named` never falls back to zero.

### Validation support and receipt

Swift, in `ModelRuntimeKitTestSupport`: `ValidationReceipt.destination(environment:temporaryDirectory:defaultName:variable:)` (`variable` defaults to
`MOOT_LORA_RECEIPT_PATH`),
`ValidationReceipt.write(_:defaultName:outside:)`, `ValidationReceipt.write(_:to:outside:)`, `ResidentBaseLoadReceipt`
(`schema`, `record(port:loadRecord:adapterInputs:checkpointSHA256:peakBytes:peakMethod:) throws(RuntimeFailure)`), `PeakMemory.bytes(_:)`, `PeakMemoryMethod` (`ru_maxrss`,
`phys_footprint`, `vm_hwm`, `peak_working_set`; `platformDefault`). Swift only, because Core AI descriptors exist only
on the Core AI backend (Rust loads ONNX): `ResidentDescriptorEvidence` (`Tensor`, `Function`, `schema`, `json`) and
`ResidentDescriptorCheck` (`Expected.read(environment:)`, `MalformedShape`, `Failure`, `float16`,
`failures(_:expected:)`). Rust, in `model_runtime_kit::validation_support`
(feature `test-seams`): `PeakMethod` (`as_str`, `platform_default`), `peak_bytes`, `receipt_destination`,
`write_validation_receipt`, `write_validation_receipt_to(receipt, path, package_dir)`,
`resident_base_load_receipt(port, record, adapter_inputs, checkpoint_sha256, peak_bytes, peak_method) -> Result<Value, RuntimeFailure>`.

`files` is in every asset row; `function` only when present. A receipt refuses (`assetMismatch` / `AssetMismatch`) an
asset whose `files` list is empty, including a base loaded from a directory with no install record; loading that base
still succeeds.

The explicit-path writer (`write(_:to:outside:)` / `write_validation_receipt_to`) writes only to its path, never reads
`MOOT_LORA_RECEIPT_PATH`, refuses a path inside the package and writes atomically. The environment-driven
`write(_:defaultName:outside:)` / `write_validation_receipt` keep their behaviour and write through it.

The receipt is written to `MOOT_LORA_RECEIPT_PATH`, else
`$TMPDIR/moot-resident-base-load-{swift|rust}.json`, never inside the package, and only after every check passes.
Schema `resident-base-load-v3`: `schema`, `port`, `kv_max`, `prefill_input_length`, `declared_precision` ("fp16"),
`bound_adapter_input_count`, `adapter_inputs`, `bound_adapter` ("zero"), `advertised_maximum_input`,
`checkpoint_sha256`, `assets` [{`step`, `path`, `function`, `files`: [{`path`, `sha256`}, ...] sorted by path}] (ONNX rows have no `function`), `run_id` (lowercase),
`peak_bytes`, `peak_method` ("ru_maxrss").

The Swift validation test also writes descriptor evidence, before its checks, to
`MOOT_LORA_DESCRIPTOR_EVIDENCE_PATH`, else `$TMPDIR/moot-resident-base-descriptors-swift.json`. It uses the receipt's
writer, so a path inside the base directory is refused. Schema `resident-base-descriptor-evidence-v1`: `schema`, `port`
("swift"), `run_id` (lowercase, the same as the receipt's), `functions` [{`step`, `function`, `token_input`, `cache_k`,
`cache_v`}], each tensor {`name`, `scalar_type`, `shape`, `rank`, `has_dynamic_shape`}. The checks refuse a dynamic
shape or a dim below 1, and require `cache_k` and `cache_v` to be float16 and shaped like the first function's
`cache_k`. Exact shapes are checked only when `MOOT_LORA_EXPECT_PREFILL_TOKEN_SHAPE`,
`MOOT_LORA_EXPECT_EXTEND_TOKEN_SHAPE` or `MOOT_LORA_EXPECT_CACHE_SHAPE` (comma-separated integers) is set; `kv_max` and
`prefill_input_length` are asserted against them only when set. The `resident-base-load-v3` receipt is unchanged.

## Manager operations

| Swift | Rust | Contract |
|---|---|---|
| `register(descriptor:)` | `register` | Validate identity and register metadata |
| `setPaused(_:packageID:)` | `set_paused` | Change admission eligibility |
| `capabilities()` | `capabilities` | Metadata only; no weight load |
| `reserve(request:)` (async) | `reserve` | Reserve package/scratch capacity for owner and priority; when it does not fit, unload idle backends least recently used first, only as many as it needs, before `resourceDenied` |
| `session(packageID:reservation:)` | `session` | Validate and lazily acquire the admitted host |
| `classify(request:session:)` | `classify` | Serialized bounded classification; a backend's `ModelEngineRefusal` (in-process or the mootai proxy) answers `resourceDenied` and drops the backend (`dropRefused`): the package's backend unloads (unloading, charged until the unload returns) and its loaded entry is removed, registration, leases and sessions kept; a run on a session acquired before that, queued runs included, answers `unsupportedPackage`; a new session loads again (Swift; the Rust twin is held) |
| `generate(request:session:)` | `generate` | Serialized bounded rendered generation; a backend's `ModelEngineRefusal` (in-process or the mootai proxy) answers `resourceDenied` and drops the backend (`dropRefused`): the package's backend unloads (unloading, charged until the unload returns) and its loaded entry is removed, registration, leases and sessions kept; a run on a session acquired before that, queued runs included, answers `unsupportedPackage`; a new session loads again (Swift; the Rust twin is held) |
| `cancel(requestID:)` | `cancel` | Cancel the named request |
| `release(reservation:)` | `release` | Return the lease and invalidate its sessions |
| `releaseIdle(now:)` | `release_idle` | Release eligible idle backends |
| `unloadIfIdle(packageID:) -> Bool` | `unload_if_idle(package_id) -> bool` | Unload one idle backend now, keeping its registration (1.5.0) |
| `status(now:)` | `status` | Loaded copies, reservations, queues and available measurements. A busy backend (inside a classify or generate call), or one whose unload is running, is skipped, not awaited: it contributes no observed bytes and is counted in `unobservedBackends` / `unobserved_backends`; an unloading backend stays in `loadedPackages`, `physicalCopies` and `reservedBytes` until its unload returns (SPEC, "Busy and unloading backends are unobserved") |
| `registerExternalAllocation(_:)` / `updateExternalAllocation(_:)` / `releaseExternalAllocation(id:)` | `register_external_allocation` / `update_external_allocation` / `release_external_allocation` | Account for externally hosted engines |
| `setMemoryBudget(bytes:)` / `memoryBudgetBytes()` | `set_memory_budget` / `memory_budget_bytes` | Validate/update or inspect the process budget |

`session` verifies the descriptor's assets before `factory.load` and again after it
returns; a difference after the load unloads the backend and fails with
`assetMismatch`.

## Installed packages

| Swift | Rust | Contract |
|---|---|---|
| `InstalledModelPackage.fileName` (`model-package.json`), `schemaVersion` (1), `maximumBytes` (1 MiB) | `INSTALLED_PACKAGE_FILE`, `INSTALLED_PACKAGE_SCHEMA_VERSION`, `INSTALLED_PACKAGE_MAXIMUM_BYTES` | The record's name, layout version and size bound |
| `init(id:kind:runtime:archiveSHA256:weightsID:files:)` | `InstalledModelPackage::new` | Validate: id, non-empty kind and runtime, archive digest, weights ID, at least one file, package-relative paths (not the record's), digests, sizes ≥ 0, no path twice |
| `init(data:)` / `encoded()` | `from_slice` / `to_bytes` | Parse (integer literals, unknown keys ignored, first of a repeated key) / write (sorted keys, files by path) |
| `read(directory:)` | `read` | The record at the root, nil/`None` when absent; a non-regular, oversized or invalid record is refused |
| `verify(directory:)` | `verify` | Exactly the listed files plus the record, no symlink or non-regular entry, each of its pinned size (before reading) and sha256 |
| `verify(_:at:)` | `verify_pinned_file` | One file against its pin |
| `regularFiles(under:)` | `regular_files_under` | The package-relative regular files; a symlink or other entry is refused |
| `files(under:)` | `files_under` | The record's files whose path equals the asset path or starts with it plus `/` (`model.aimodel2/x` is not under `model.aimodel`), sorted by path; reads no file. Swift compares paths by canonical equivalence, Rust by bytes |
| `isPackageID(_:)`, `isPackagePath(_:)` | `is_model_package_id`, `is_package_path` | 1...128 of `a-z 0-9 . _ -` starting with a letter or digit; `/`-separated with no empty, `.` or `..` component, no `\` or NUL |
| `ModelWeightsID.isValid(_:)` | `is_valid_weights_id` | `<name>@<64 lowercase hex>` |
| `JSONIntegerLiteral.int64(_:)`, `keysAreIntegerLiterals(_:keys:)` | `json_integer_literal`, `parse_first_wins_json` / `FirstWinsValue` | The shared integer rule; Rust's first-wins JSON reading |

The reasons are the same in both ports, for example `<path> is <n> bytes; the
manifest pins <m>`, `<path> does not match its pinned sha256`, `model package holds
<path>, which its record does not list`, `model package holds a symlink at <path>`.

`ModelPackageDescriptor.decodeJSON(_ data: Data) throws -> ModelPackageDescriptor` (Rust:
`ModelPackageDescriptor::decode_json(bytes: &[u8]) -> Result<ModelPackageDescriptor, serde_json::Error>`) decodes a
descriptor from its JSON bytes and reads every whole-number field exactly. Swift throws `DecodingError` or
`RuntimeFailure.unsupportedPackage`; Rust returns the serde_json error. Every descriptor read from bytes uses it. A
Rust decode from a `serde_json::Value` (`from_value`) is not a supported descriptor read (MODELRUNTIMEKIT_SPEC
§ Package identity and loading). Status: in ModelRuntimeKit's change, not yet on develop.

`ModelPackageDescriptor.derivedPackageID`, `validateIdentity`, `validateAssets`
and `modelLocations()` have Rust `derived_package_id`, `validate_identity`,
`validate_assets` and `model_locations` counterparts. Swift additionally exposes
`validateAssetCoverage(roots:)` for exact native asset-root coverage. Asset paths
alone do not establish identity.

`modelLocations()` (Rust `model_locations()`, returning `(model, tokenizer)` as
`PathBuf`s) gives the model directory and the tokenizer file from the asset
paths; nothing on disk is read. The tokenizer is the first asset named
`tokenizer.json`. The model directory is the path of the first asset whose name
starts with `model/`, with the rest of that name dropped from its end (a
directory: Swift's URL has a directory path, Rust's path keeps its trailing
`/`). Either asset missing, or the model asset's path not ending with its name
after `model/`, fails with `RuntimeFailure.assetMismatch` (Rust
`RuntimeFailure::AssetMismatch`).

## Backend request seams

`ModelRuntimeBackendFactory.load` creates a backend for a validated descriptor.
`ModelRuntimeBackend` supplies classify, generate, unload and memory sampling.
The manager calls `unload` from `reserve(request:)`, `releaseIdle(now:)`, `unloadIfIdle(packageID:)`,
`session(packageID:reservation:)` when the post-load asset check fails, and after a classify or generate the engine
refused; a loaded backend's entry is dropped only after `unload` returns.
Its memory sampler (Swift `observedMemory(now:)`, Rust `observed_memory(now_millis)`)
returns promptly and never waits on inference. The manager serializes calls; domain
adapters retain task meaning.

`ClassificationRequest` carries requestID, text, ordered `RuntimeLabel` values,
multiLabel, taskRecipe, limit and deadline. `RuntimeClassification` carries
requestID, `RuntimeScore` values, coveredLabels and truncated. Before the request
queues the manager refuses, as `inferenceFailed`, no labels, more labels than the
request's `limit` (not the descriptor's), a `limit` of zero or below (Rust's is
unsigned) and a repeated label ID; text over the descriptor inputLimit in bytes is
`requestLimitExceeded`. After the backend returns it refuses, as `inferenceFailed`,
a result with another requestID, coveredLabels over the label count (Swift also below
0), a score that is not finite, and scores whose label IDs are not the request's
leading labels in order. Source-span coverage and qualification thresholds
belong to the domain adapter, not this result.

`StructuredGenerationRequest` carries requestID, renderedInput,
maximumOutputTokens and deadline. `RuntimeGeneration` returns bytes, stopReason,
optional inputTokens and outputTokens. Before the request queues the manager
refuses maximumOutputTokens outside 1...outputLimit (`inferenceFailed`) and
renderedInput bytes over the descriptor inputLimit (`requestLimitExceeded`, as for
classification); after the backend returns it refuses outputTokens over
maximumOutputTokens (`inferenceFailed`; Swift also outputTokens or inputTokens below 0,
which Rust's unsigned counts cannot be). For both operations a requestID already in
flight is `inferenceFailed`. The order of these checks, the queue and the mapping of
a backend's throws are in MODELRUNTIMEKIT_SPEC § Request and feature boundary
(Checks around a backend call). Native
context admission remains an additional adapter check. There is no general
execution graph or manager-level `scoreTokens` operation.

`RuntimeMemoryPreference.read/write/apply` maps to Rust
`read_memory_preference` / `write_memory_preference` / `apply_memory_preference`.
The caller supplies the configuration directory. The key is
`runtime_memory_budget_bytes` (Swift `RuntimeMemoryPreference.key`, Rust
`RUNTIME_MEMORY_PREFERENCE_KEY`); the file is `runtime-memory-budget.json` (Swift
`RuntimeMemoryPreference.fileName`, Rust `RUNTIME_MEMORY_PREFERENCE_FILE`) and holds
one positive Int64 JSON integer literal, optionally surrounded by JSON whitespace; a plus sign, leading zeros, fraction, exponent, quotes and BOM are not allowed. Read returns nil / `None` for a missing file and otherwise fails with `resourceDenied` / `ResourceDenied` for invalid or nonpositive values and read failures. Write stores the bare decimal digits, with no surrounding whitespace or trailing newline, in both ports, and fails only with `resourceDenied` / `ResourceDenied` for nonpositive values or filesystem failures; a nonpositive write creates nothing. Apply passes read errors and the budget setter's refusal through in both ports. Budget setters refuse a value below accounted usage.
This API neither chooses an estate nor qualifies a model package.

**Test support, not product surface.** `model-runtime-kit` has an off-by-default
`test-seams` feature, enabled only by dev-dependencies: the crate's own on itself, and those of the crates whose
live tests measure a receipt (ADR 0208).
It compiles these seam modules for tests.
`model_runtime_kit::receipt_hold` holds `duration(value: Option<&str>) -> Option<std::time::Duration>`, the one
parse of `MOOT_RECEIPT_HOLD_SECONDS` (MODELRUNTIMEKIT_SPEC § Receipts beside a model asset, The hold); Swift's twin is
`ReceiptHold.duration(from: String?) -> Duration?` in the `ModelRuntimeKitTestSupport` library product, which only
test targets depend on.
`model_runtime_kit::test_seams` holds `seed_registered_session` (registers a
descriptor on a `ModelRuntimeManager` and returns a `RuntimeSession` for it, with
the given backend already loaded) and `mark_busy` (marks a package busy on a
manager). `model_runtime_kit::mootai_child::test_seams` holds
`running_process(child, model)`, which returns the running `std::process::Child`
behind one model of a `MootAIChild`, as `Option<Arc<Mutex<Child>>>`, for the
descriptor probe (unix tests only). `model_runtime_kit::validation_support` is described under Resident base with
LoRA adapters, and `model_runtime_kit::lora_fixture` (`LoraFixture`) writes tiny base and adapter packages. No
product crate may enable the feature, so release builds carry none of it.

## Integration status

FactExtractionKitProviders supplies `RuntimeFactExtractor` and native generation
adapters; its raw prompt path is a consumer of `generate`, not a second manager.
Product composition owns descriptor construction, engine discrimination and
compiled host selection. Its descriptors charge each KGFact package's measured peak (the
extractor's, every finder member's and the judge's `export-receipt.json`; the GLiClass classifier's,
LLMLingua-2's and the standalone Arctic selector's receipt beside the model asset, 1.6.0), and the judge is a
backend of backend ABI `fact-judge-v1` (FactExtractionKitProviders `FactJudgeRuntime`,
`FactJudgeBackendRegistry`; Rust `fact_judge_runtime`), built by the product factory (1.5.0). Public fact queries remain in their ordinary consumers.
These interfaces do not establish model accuracy, shipping tier eligibility or
hardware support beyond the tested host.
