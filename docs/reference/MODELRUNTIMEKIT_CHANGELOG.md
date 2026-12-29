# MODELRUNTIMEKIT changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries from the kit changelog

- 2026-10-20 — modelruntime-load-failure: a failed model load keeps its typed reason in both ports: `session(packageID:reservation:)` rethrows the factory's `RuntimeFailure` unchanged (Swift had collapsed every load error to `unavailableBackend`), a Swift load error that is not a `RuntimeFailure` stays `unavailableBackend`, and a file changed during the load stays `assetMismatch`; SPEC/INTERFACE 3.0.0 dated 2026-10-20 (major: the Swift load-failure contract changes), AGENTS v0.10; closes K-165.
- 2026-10-17 — comment-review-fixes: comments only, from the 2026-10-16 comment review: ModelHost, ModelRuntimeManager and process-policy comments match the code (idle-backend definition per port, unload-all suspension and precheck outcomes, panic and precheck-refusal recording, GPU-first start rule); narration, the T1-T7 and H- test labels, a mission ID and the other-port twin lines removed; one restating comment deleted and one typo fixed. No code, test-name or SPEC/INTERFACE change.
- 2026-10-17 — modelhost-unload-parity (step 3): ModelHost drops the step-1 old forms `unloadAll()`, `unload_all(&self)` and Swift `forgetBackend(_:)`; the unload-all is `unloadAll(within:)` / `unload_all_within` and the single-package unload `unloadBackend(_:)` / `unload_backend`; SPEC/INTERFACE 2.0.0 (major: public functions removed), AGENTS v0.8.
- 2026-10-17 — modelhost-unload-parity (step 1): ModelHost holds one hosted value per model; a hosted request for another type fails with `hostedAsAnotherType` (Swift) / `Failed("<model>: hosted as another type")` (Rust), whether the value is stored or in flight, without running `make` or disturbing the stored value; the bounded unload-all is `unloadAll(within:)` / `unload_all_within`, replacing the unshipped `deadline` names; `unloadAll()`, `unload_all(&self)` and Swift `forgetBackend(_:)` stay callable until step 3 removes them; SPEC/INTERFACE 1.17.0 dated 2026-10-17, AGENTS v0.7.
- 2026-10-16 — modelhost-unload-parity: ModelHost single-package unload is `unloadBackend(_:)` (Swift, replacing `forgetBackend`) / `unload_backend` (Rust) in both ports, and discards that package's backend load in flight on the terms `unloadAll` uses, leaving other packages alone; `unloadAll(deadline:)` / `unload_all(deadline)` bounds its wait by the caller's deadline and returns the abandoned package ids, sorted; an abandoned load still stores nothing; failing-first tests in both ports; SPEC/INTERFACE 1.17.0.
- 2026-10-16 — modelhost-unload-drain: ModelHost (Swift and Rust) `unloadAll` / `unload_all` discards the backend loads in flight, waits for them to end, and fails their callers with `unloaded`, so no backend is held once it returns; failing-first concurrency tests in both ports; SPEC/INTERFACE 1.16.0.
- 2026-10-16 — model-host-single-load: ModelHost (Swift and Rust) loads a model at most once under concurrent first calls through an in-flight guard, with failing-first concurrency tests in both ports.
- 2026-10-21 — modelruntime-load-failure: Rust load-failure tests take their Swift twins' snake_case names, load_failure_preserves_typed_reason and judge_load_failure_retains_category, each looping over its cases (R-14, K-207).
- 2026-10-21 — mootx01-windows-build: SPEC § Bench restated per R-208 (Windows peakResidentBytes from the peak working set, parent-gone check by the bench-passed pid, stackSample stated macOS-only); SPEC/INTERFACE 3.1.0 with _public copies, no code change (K-252).
- 2026-10-21 — mootx01-windows-build: SPEC § Bench says the Windows stress holder also exits when its wait on the parent fails (WAIT_FAILED); SPEC/INTERFACE 3.1.1 with _public copies, docs only (K-252).
- 2026-10-21 — mootx01-windows-build: SPEC § Bench says the Windows stress holder also exits at start when a creation time cannot be read or no --parent was given; SPEC/INTERFACE 3.1.2 with _public copies, docs only (K-260).
- 2026-10-22 — mootx01-windows-build: SPEC § Bench says the --stress rewrite and the --gpu-first drop apply only in flag position, before any --, in both ports; SPEC/INTERFACE 3.1.3 with _public copies, docs only (K-259).
- 2026-10-22 — cli-option-syntax: SPEC § Bench says the stress holder drops --gpu-first and its value in either form (--gpu-first <model> or --gpu-first=<model>); SPEC/INTERFACE 3.1.4 with _public copies, docs only (R-218).
- 2026-10-24 — test-migration-ModelRuntimeKit: ModelRuntimeKit's last five XCTest files (the LLMLingua tokenizer and profile tests) now use Swift Testing with every assertion kept, and the Rust integration tests run as one program; the same 31 Rust and 50 Swift tests, none over 5 s. Test-only, no SPEC or INTERFACE change.
- 2026-10-24 — mrk-doc-comments: ModelRuntimeKit's session-opening call now has a doc comment in both ports listing every error it can return. The interface now says that turning an untyped load error into "backend unavailable" happens only in Swift, because in Rust every load error is already typed. No behaviour changed; MODELRUNTIMEKIT SPEC and INTERFACE 3.1.5.
- 2026-10-26 — mrk-gpu-first-test-isolation: the two Rust tests that read and change the process-wide GPU-first model set now share a test-only lock, so they no longer race when run in parallel; product behaviour is unchanged.
- 2026-10-26 — mrk-comment-fidelity-2: ModelRuntimeKit runtime and tokenizer comments in both ports now match behaviour; no behaviour change.
- 2026-10-26 — mrk-public-docs: every public ModelRuntimeKit function, trait and trait method in both ports now has a documentation comment; no behaviour or contract change.
- 2026-10-26 — mrk-status-inflight (S-164, S-174, K-718): The model runtime's status report no longer waits for a model that is busy generating; such a model's memory is reported as unknown rather than zero, and a new unobservedBackends / unobserved_backends count says how many loaded models were not measured. Booked as a major change because Rust code that builds the status struct field by field must add the new field (ModelRuntimeKit SPEC and INTERFACE 4.0.0).
- 2026-10-26 — mrk-status-busy-handoff-test (S-164): Two Rust tests now prove that the model runtime's status report skips a model marked busy even in the moment its lock is free between queued requests, while still measuring idle models; tests only.


## Earlier entries, moved from MODELRUNTIMEKIT_INTERFACE.md on 2026-11-28

### 5.0.0 -- 2026-11-09

- 2026-11-09 — agent-aefd523a32b7121bc (S-440, R-14): ModelRuntimeKit's Rust `model_bench::classifier` takes the judge template digest after the descriptor and passes it to the load, as Swift's `ModelBench.classifier` does; it previously dropped it. Twin tests in both ports. The `mootai` bench passes `None` (with agent-a1df12804d16f445a).

Changed: fn classifier (packages/kits/ModelRuntimeKit/rust/src/model_bench.rs).

### 4.1.0 — 2026-11-08

The memory preference specifies its JSON integer literal form, the bytes both ports write and its read, write and apply errors; the token scorer specifies the shared recipe ID. MINOR (VERSIONING § spec table: adds requirements): the integer literal states precisely the positive Int64 scalar already required, and the errors and recipe ID are new text where none was named; signatures are unchanged and downstream code still compiles.

### 4.0.0 — 2026-10-26

Adds `RuntimeStatus.unobservedBackends` (Rust `unobserved_backends`): the count of loaded backends with no observation, busy ones included. `status` skips a busy backend rather than waiting for it, and the observed byte totals are sums over the observed backends only. The backend memory sampler is documented to return promptly and never wait on inference. No operation or function signature changes. MAJOR, not MINOR (VERSIONING § 1.1; S-174, K-718): the Rust `RuntimeStatus` is a struct whose fields are all public and it is not `#[non_exhaustive]`, so a downstream Rust struct literal, such as a consumer's test double, no longer compiles until it supplies `unobserved_backends`. Swift `RuntimeStatus` has no public initializer, so Swift callers are unaffected and the pair shares the number with the specification.

### 3.1.6 — 2026-10-25

Describe runtime host policy producer usage without workflow-stage terminology. No interface change.

### 3.1.5 — 2026-10-24

States that an untyped load error mapping to `unavailableBackend` is Swift-only (the Rust factory's `load` returns
`RuntimeFailure`). `session` gained a doc comment in both ports. No interface change.

### 3.1.4 — 2026-10-22

Version kept in step with the SPEC's 3.1.4 (`--gpu-first` drop covers both value forms). No interface change.

### 3.1.3 — 2026-10-22

Version kept in step with the SPEC's 3.1.3 (stress-argument rewrite limited to flag position). No interface change.

### 3.1.2 — 2026-10-21

Version kept in step with the SPEC's 3.1.2 (two more Windows stress-holder start exits stated). No interface change.

### 3.1.1 — 2026-10-21

Version kept in step with the SPEC's 3.1.1 (Windows stress holder also exits on `WAIT_FAILED`). No interface change.

### 3.1.0 — 2026-10-21

`ModelBenchReport` comment: `stackSample` is set on macOS only (R-208, K-252). The report's fields and every signature are
unchanged; the SPEC's § Bench carries the per-platform sources of the process facts.

### 3.0.0 — 2026-10-20

Major version: `session(packageID:reservation:)` no longer throws `unavailableBackend` for a load that threw a typed
`RuntimeFailure`. It rethrows that failure unchanged in both ports (`assetMismatch`, `unsupportedPackage`,
`inferenceFailed` and the rest). A Swift consumer that matches `unavailableBackend` to mean a failed load must act,
so this is 3.0.0 under VERSIONING.md § 1.4, not a minor bump. A Swift load error that is not a `RuntimeFailure`
stays `unavailableBackend`. No signature change. Version shared with the specification. Closes K-165.

### 2.0.2 — 2026-10-20

Version shared with the specification. The `RuntimeHostPolicy` row states which cases have a producer; no API change.

### 2.0.1 — 2026-10-20

Version shared with the specification; no API change.

### 2.0.0 — 2026-10-17

Major version: removing public functions breaks callers, so this is 2.0.0 under VERSIONING.md, not a minor bump.

Step 3 of modelhost-unload-parity removes the three step-1 old forms: Swift `unloadAll() async`, Rust
`unload_all(&self)` and Swift `forgetBackend(_:)`. Their callers have moved: apps/mootx01 `MootAICommand.swift` calls
`unloadAll(within:)` and `bin/mootai.rs` calls `unload_all_within`, each with a 3 s shutdown deadline and the abandoned
package ids written to stderr; FactExtractionKitProviders `MootAIWire.swift` calls `unloadBackend(_:)`. The unload-all
is `unloadAll(within:)` / `unload_all_within` only, and the single-package unload is `unloadBackend(_:)` /
`unload_backend` only.

### 1.17.0 — 2026-10-17

`unloadBackend(_:) async` / `unload_backend` is the single-package unload, one name and one meaning in both ports. It
unloads the package's stored backend itself, forgets its state, and discards that package's backend load in flight as
`unloadAll(within:)` does, without waiting for it; other packages are untouched. Rust `unload_backend` keeps its
signature and gains the discard.

The bounded unload-all is `unloadAll(within: Duration) async -> [String]` and `unload_all_within(&self, deadline:
Duration) -> Vec<String>`. They replace the working names `unloadAll(deadline:)` / `unload_all(deadline)`, which were
never shipped: the wait for the discarded loads is bounded by the caller's duration, and the package ids of the loads
still running when it passes are returned, sorted ascending.

Staged landing (step 1 of modelhost-unload-parity). Three old forms stay callable beside the new ones. Each is marked
for removal in step 3, when its callers have moved to `unloadAll(within:)` / `unload_all_within` and `unloadBackend(_:)`.
Callers today: apps/mootx01 `MootAICommand.swift` (`unloadAll()`), `bin/mootai.rs` (`unload_all()`), and
FactExtractionKitProviders `MootAIWire.swift` (`forgetBackend(_:)`).
- Swift `unloadAll() async` and Rust `unload_all(&self)`: the 1.16.0 unload-all, waiting for the discarded loads without bound.
- Swift `forgetBackend(_:)`: forgets a backend its caller has already unloaded, and its state; no unload, no discard.
  The 1.16.0 behaviour, unchanged; Rust has no such form.

One hosted value per model (both ports; Rust is the contract). A `hostedModel` / `hosted_model` request for another type
(exact type: Swift the `M` the value was first requested as equal to this `M`, Rust `downcast`) fails whether the first load is in flight or
stored: Swift `ModelHostError.hostedAsAnotherType(model)`, Rust `ModelHostError::Failed("<model>: hosted as another
type")`. `make` is not called, nothing is recorded, and the stored value is kept. A joiner of another type whose in-flight
load fails gets that load's error; one whose load succeeds fails with the type error. Swift previously let a joiner of
another type build its own value (1.15.0); that no longer happens.

In Rust a load's discard check, its store or failure record, and its unlisting run under one host lock; a
discarded load whose loader panics records nothing and fails its joiners `Unloaded`. A cancelled Swift caller of
`unloadAll(within:)` stops waiting at once and reports every discarded load still running; a Rust deadline `Instant`
cannot represent waits without bound.

### 1.16.0 — 2026-10-16

`unloadAll` / `unload_all` discards the backend loads in flight when it is called and returns once they end, so no
backend loaded or loading at the call is held afterwards. A discarded load stores nothing, records no state, unloads
what it produced, and fails its callers with the new case `ModelHostError.unloaded(String)` /
`ModelHostError::Unloaded(String)`, carrying the package id. Stored backends are unloaded and their states forgotten.
Signatures are unchanged.

### 1.15.0 — 2026-10-16

Concurrent first calls of one kind and key share one load, in both ports: `encode`, `score`, `load_backend` /
`loadBackend` and `hosted_model` / `hostedModel`. A caller that finds the load in flight joins it and runs no loader. The
leader alone stores the model and records its placement; joiners receive its value, or its error on a failure. A
failure is recorded as before, and later calls follow the recorded state. Swift `hostedModel` takes `make` as
`@escaping`; the signature is otherwise unchanged, and so are the Rust signatures. Documents the single-load rule both
ports ship.

### 1.14.0 — 2026-10-14

Added the Swift `ModelLoadStatus.gpuFirstValue` and Rust `ModelLoadStatus::gpu_first_value` accessors: the
`--gpu-first` value a waiting model's reason names, nil / `None` in any other state. Computed, not stored: the JSON
of a status is unchanged. A refusal reason may contain the hint text (the value is read after its last occurrence);
a model id or load label must not contain it. Both ports search literally (Rust by byte, Swift by Unicode scalar).

### 1.13.0 — 2026-10-14

The kit's SPEC and INTERFACE now carry one version. New § LLMLingua-2 compression providers: `LLMLinguaProfile`
(Swift only), the Swift and Rust `LLMLinguaRuntimeTokenScorer`, `LLMLinguaWordPiece`, `LLMLinguaXLMTokenizer`,
`LLMLinguaBudgetTokenizer` / `llmlingua_budget`, `LLMLinguaCandleBackendFactory` and
`LLMLinguaOnnxBackendFactory::with_runtime_library`. `process_policy::is_coreml_contention`, and the
memory-preference key and file constants. Documents the code as it is; no behaviour change.

### 1.11.1 — 2026-10-13

Changelog wording: process references removed. No contract change.

### 1.11.0 — 2026-10-13
`ModelBench` / `model_bench`: the bench workload over `ModelHost` (`ModelBenchReport`,
`ModelBenchStackSample`, `percentile`, the encoder, pair and classifier workloads; the clock passed in; a minimum
duration, Rust's `BenchPlan`, so a stack sample of that length sees the items run), both ports.

### 1.10.0 — 2026-10-13
§ The model host and process policy: `ModelProcessPolicy` and `process_policy` move here from
CorpusKit, with `ModelEngineRefusal`, the GPU-first models and the process-wide refusal note; new `ModelHost`,
`ChipLanes`, `ModelHostLoaders`, the hosted-model protocols, the load-state and slot types (both ports).
`LLMLinguaOnnxBackendFactory` reads the rule: under Wait a refused engine rung, or a GPU rung after a refusal in the
process, is `ResourceDenied`; `llmlingua` (its load label, as in Swift) or its package id in the GPU-first models
skips its engine rung (`LLMLINGUA_LOAD_LABEL`).

### 1.9.0 — 2026-10-13
`LLMLinguaOnnxBackendFactory::with_intra_threads`: the product factory passes the process's
ONNX Runtime thread count (CorpusKit `process_policy`, 1 unless a model-hosting process set it). § mootai: where the
model worker program's surface is documented.

### 1.8.0 — 2026-10-13

`RuntimeFailure.engineRefused` / `EngineRefused`
is retired and the Swift manager no longer singles it out. New § LLMLingua loaders and the compute ladder:
`LLMLinguaCoreAIBackendFactory(options:)` and `prefersNeuralEngine(precision:)`; Rust `EngineCheck`,
`LLMLinguaPlacement`, `with_engine_check`, `load_placed`.

### 1.7.0 — 2026-10-05

`RuntimeFailure.engineRefused` / `EngineRefused`, and a Swift load failure that is
`engineRefused` is thrown as itself by `session` (a compile the Neural
Engine refused is never cached or used).

### 1.6.0 — 2026-10-03

The product charges the GLiClass classifier, LLMLingua-2 and the standalone Arctic selector the
measured receipt beside their model asset. `LLMLinguaProfile.estimatedPeakBytes` is
removed; `LLMLinguaProfile` keeps `coreAIArchitecture` and `automatic(physicalMemoryBytes:isIOS:)`.

### 1.5.0 — 2026-10-02

The product charges every KGFact package's measured peak and runs the judge as a `fact-judge-v1`
backend. `unloadIfIdle(packageID:)` / `unload_if_idle` unloads one idle backend
at once.

### 1.4.0 — 2026-10-02

`reserve` unloads idle backends (loaded, unleased, not busy, loading or unloading) least
recently used first, ties by package ID, before it refuses; a request no idle unload can
fit unloads nothing. Swift `reserve(request:)` is `async`. Rust charges an unloading
backend until its unload returns, as Swift does.

### 1.3.0 — 2026-10-02

`session` re-verifies assets after the load. Added `InstalledModelPackage` and its
helpers, `ModelWeightsID`, `JSONIntegerLiteral` (Rust: `installed_package` module).

### 1.2.0 — 2026-10-01

Combines the entries of two development lines (one to 1.1.0, the other to 1.0.1). The two lines numbered some versions independently, so a version number can appear twice below.

### 1.1.0 — 2026-09-29

Added `RuntimeFailure.reservedMarker` / `ReservedMarker`: the request or a label
holds a marker string the backend's prompt grammar reserves.


### 1.0.1 — 2026-09-28

Removed links to private lab records and lab/test commentary; the contract text is unchanged.

### 1.0.0 — 2026-09-23

Publish runtime types and operations with actual request units, external accounting,
explicit failure propagation and the memory-budget preference seam.

## Earlier entries, moved from MODELRUNTIMEKIT_SPEC.md on 2026-11-28

### 5.0.0 -- 2026-11-09

- 2026-11-09 — agent-aefd523a32b7121bc (S-440, R-14): ModelRuntimeKit's Rust `model_bench::classifier` takes the judge template digest after the descriptor and passes it to the load, as Swift's `ModelBench.classifier` does; it previously dropped it. Twin tests in both ports. The `mootai` bench passes `None` (with agent-a1df12804d16f445a).

Changed: fn classifier (packages/kits/ModelRuntimeKit/rust/src/model_bench.rs).

### 4.1.0 — 2026-11-08

The memory preference specifies its JSON integer literal form, the bytes both ports write, and read, write and apply failures. MINOR (VERSIONING § spec table: adds requirements): the integer literal states precisely the positive Int64 JSON scalar this section already required, and the error is new text where none was named; signatures are unchanged and downstream code still compiles.

### 4.0.0 — 2026-10-26

Status skips a loaded backend that is busy in a serialized call, without waiting for it, and counts it in `unobservedBackends` / `unobserved_backends`, a new `RuntimeStatus` field. Observed totals are sums over the observed backends only, nil when none was observed. Backend memory samplers are required to return promptly. MAJOR, not MINOR (VERSIONING § 1.1; S-174, K-718): the Rust `RuntimeStatus` is a struct whose fields are all public and it is not `#[non_exhaustive]`, so a downstream Rust struct literal, such as a consumer's test double, no longer compiles until it supplies the new field. Swift `RuntimeStatus` has no public initializer, so Swift callers are unaffected and the pair shares the number. Version kept in step with the INTERFACE's 4.0.0. No requirement is removed.

### 3.1.6 — 2026-10-25

Version synchronized with INTERFACE 3.1.6. No contract change.

### 3.1.5 — 2026-10-24

Version kept in step with the INTERFACE's 3.1.5 (untyped load error is Swift-only, stated). No contract change.

### 3.1.4 — 2026-10-22

§ The model worker program, Bench: the `--gpu-first` drop covers its value in either form, `--gpu-first <model>` or
`--gpu-first=<model>`, as built in both ports. Wording only; no contract is removed (cli-option-syntax).

### 3.1.3 — 2026-10-22

§ The model worker program, Bench: the `--stress` rewrite and the `--gpu-first` drop apply only in flag position, before
any `--`, in both ports, as built. Wording only; no contract is removed (K-259).

### 3.1.2 — 2026-10-21

§ The model worker program, Bench: the Windows stress holder also exits at start when a creation time cannot be read or
no `--parent` was given, as built. Wording only; no contract is removed (K-260).

### 3.1.1 — 2026-10-21

§ The model worker program, Bench: the Windows stress holder also exits when its wait on the parent fails
(`WAIT_FAILED`), as built. Wording only; no contract is removed (R-208, K-252).

### 3.1.0 — 2026-10-21

§ The model worker program, Bench, restated per R-208 (K-252). `peakResidentBytes` names its source per platform
(unix `getrusage`; Windows `PeakWorkingSetSize`). The stress holder's parent check on Windows is by the bench's passed
pid (`--parent`), with a reused-pid guard. `stackSample` is stated macOS-only. Minor: the Windows facts are added and
nothing is removed.

### 3.0.0 — 2026-10-20

Major version: the load-failure requirement of `session(packageID:reservation:)` is redefined (VERSIONING.md § 3.3).
A `RuntimeFailure` that the factory's load threw is now rethrown unchanged in both ports; the Swift manager had
collapsed every load error to `unavailableBackend`. A load error that is not a `RuntimeFailure` stays
`unavailableBackend`, and a file changed during the load stays `assetMismatch`. § The compute ladder states the one
behaviour. No signature change. Closes K-165.

### 2.0.2 — 2026-10-20

Document-only. § Device budget and native host states that the macOS NuExtract owner is always worker through the `mootai` child (the inline selection by `MOOTX01_FACT_EXTRACTOR_INLINE` is gone), and the mootai status paragraph says mootx01 starts the child. No API change.

### 2.0.1 — 2026-10-20

Document-only. The extraction paragraph, the `mootai` options and the iOS note name the `MootAIChild` route (one supervised `mootai serve` child per process) in place of the Core AI worker, `moot-nuextract-worker` and the inline host that mootai-wire-in push-2 removed. No API change.

### 2.0.0 — 2026-10-17

Major version: removing public functions breaks callers, so this is 2.0.0 under VERSIONING.md, not a minor bump.

Step 3 of modelhost-unload-parity removes the three step-1 old forms: Swift `unloadAll() async`, Rust
`unload_all(&self)` and Swift `forgetBackend(_:)`. Their callers have moved: apps/mootx01 `MootAICommand.swift` calls
`unloadAll(within:)` and `bin/mootai.rs` calls `unload_all_within`, each with a 3 s shutdown deadline and the abandoned
package ids written to stderr; FactExtractionKitProviders `MootAIWire.swift` calls `unloadBackend(_:)`. The unload-all
is `unloadAll(within:)` / `unload_all_within` only, and the single-package unload is `unloadBackend(_:)` /
`unload_backend` only.

### 1.17.0 — 2026-10-17

`ModelHost.unloadBackend(_:)` / `unload_backend` is the single-package unload, one name and one meaning in both ports.
It unloads the package's stored backend itself, as the Rust `unload_backend` does, and it discards that package's
backend load in flight on the terms the unload-all form uses (stores and records nothing, unloads what it built, leader
and joiners get `unloaded`, loads again afterwards), without waiting for it. Other packages' backends and loads are
untouched. Rust `unload_backend` keeps its signature and gains the discard.

The bounded unload-all is `unloadAll(within: Duration) async -> [String]` and `unload_all_within(&self, deadline:
Duration) -> Vec<String>`, so shutdown never hangs on a hung loader. They replace the working names
`unloadAll(deadline:)` / `unload_all(deadline)`, which were never shipped. The wait for the discarded loads is bounded by
the caller's duration, and the package ids of the loads still running when it passes are returned, sorted ascending
(`[String]` / `Vec<String>`, empty when all ended). An abandoned load stays discarded.

Staged landing (step 1 of modelhost-unload-parity). Three old forms stay callable beside the new ones in this version,
and each is marked for removal in step 3 of the same mission, when its callers have moved:
- Swift `unloadAll() async` and Rust `unload_all(&self)`: the 1.16.0 unload-all, waiting for the discarded loads without
  bound. Callers today: apps/mootx01 `MootAICommand.swift` (Swift) and `bin/mootai.rs` (Rust).
- Swift `forgetBackend(_:)`: forgets a backend its caller has already unloaded, and its state; no unload and no discard,
  as in 1.16.0. Caller today: FactExtractionKitProviders `MootAIWire.swift`. Rust has no such form.
- Step 3 moves those callers to `unloadAll(within:)` / `unload_all_within` and `unloadBackend(_:)`, then removes the
  three old forms. Until then the 1.17.0 code carries both.

One hosted value per model, both ports (Rust is the contract). A `hostedModel` / `hosted_model` request for another type
fails with `ModelHostError.hostedAsAnotherType(model)` (Swift) and `Failed("<model>: hosted as another type")` (Rust),
whether the first load is in flight or stored. `make` is not called, nothing is recorded, and the stored value is kept.
A joiner of another type whose in-flight load fails gets that load's error. Swift previously let such a joiner build its
own value (1.15.0); that no longer happens. Swift's new error case is named in the INTERFACE listing.

In Rust a load's discard check, its store or failure record, and its unlisting run under one host lock; a
discarded load whose loader panics records nothing and fails its joiners `Unloaded`. A cancelled Swift caller of
`unloadAll(within:)` stops waiting at once and reports every discarded load still running; a Rust deadline `Instant` cannot
represent waits without bound.

### 1.16.0 — 2026-10-16

`ModelHost.unloadAll` / `unload_all` leaves no backend loaded once it returns, in both ports. It discards the backend
loads in flight when it is called and waits for them to end: a discarded load stores nothing, records no state, unloads
what it produced, and fails every caller waiting on it with the new error `ModelHostError.unloaded` /
`ModelHostError::Unloaded` (the package id). Stored backends are unloaded and their states forgotten, so each package
loads again. Signatures are unchanged; the single-load rule and the load-state rules are unchanged.

### 1.15.0 — 2026-10-16

Concurrent first calls of one kind and key share one load, in both ports (`ModelHost`: span encoder, pair scorer,
backend, hosted model). A first call that finds the load in flight joins it: no second loader run, no second
`notHosted` or `requireAvailable` check. The leader alone stores the model and records its placement; joiners receive
the same value, or the same error on a failure, which is recorded as before. Later calls are governed by the recorded
state, unchanged. The Swift hosted-model parameter `make` is `@escaping`; its call sites are unchanged. Documents the
single-load rule both ports ship; the state table and the refusal rules are unchanged.

### 1.14.0 — 2026-10-14

A waiting model's `--gpu-first` value is read with `ModelLoadStatus.gpuFirstValue` (Swift) and
`ModelLoadStatus::gpu_first_value` (Rust). Additive: the reason text and the JSON of a status are unchanged. A
refusal reason may contain the hint text (the value is read after its last occurrence); a model id or load label
must not contain it. Both ports search literally (Rust by byte, Swift by Unicode scalar) and agree byte for byte.

### 1.13.0 — 2026-10-14

The kit's SPEC and INTERFACE now carry one version. Admission and lifetime states that deadlines are compared
with the wall clock at each call boundary. LLMLingua-2 token scoring is named as a provider over `generate`.
`LOAD_STOPPED_BY_REFUSAL_RULE` is named as FactExtractionKitProviders' constant, and the candle exclusion notes
that the candle factory is still built. Documents the code as it is; no behaviour change.

### 1.12.1 — 2026-10-13

Changelog wording: process references removed. No contract change.

### 1.12.0 — 2026-10-13

§ The model worker program, Bench: `mootai bench` in both ports; the items run at least as long
as the stack sample, and the stress child runs pass after pass until killed or orphaned. The workload is in
ModelRuntimeKit (`ModelBench` / `model_bench`). The process facts (peak memory, the stack sample, `--stress`) are in
the executables. The candle ladders are stated as a known exclusion from the GPU bar.

### 1.11.0 — 2026-10-13

§ The model worker program: mootai's
logic is in ModelRuntimeKit (`ModelProcessPolicy` / `process_policy`, `ModelHost`, `ChipLanes`, the load states), the
executables are thin, and the Rust `mootai` is built; the existing ladders read the rule from ModelRuntimeKit. Under
Wait an engine refusal is noted process-wide and no ladder that reaches the engine loads on the GPU afterwards (the
candle ladders are left out, an open question); a refusal on a run is waiting like one at load; LLMLingua's
`--gpu-first` value is `llmlingua` in both ports.

### 1.10.0 — 2026-10-13

`mootai` built standalone in Swift (§ The model worker program, "As built in Swift"); the
Rust `mootai` and the bench command are not built yet.

### 1.9.0 — 2026-10-13

Added "The model worker program, mootai": the specified (not yet implemented) design for one worker program running
every model, supervised by the daemon over a private pipe, with per-chip slots, pull pacing, the four load states,
memory-profile and degrade preferences, lifecycle, shared compiled cache and a standalone bench mode.

### 1.8.0 — 2026-10-13

§ The compute ladder replaces § The Neural Engine rule (every model has a GPU fallback). `RuntimeFailure.engineRefused` is retired in both ports; LLMLingua's
Swift loader takes the rung's options and no longer retries, and the Rust fp16 loader walks engine, GPU, CPU.

### 1.7.0 — 2026-10-05

§ The Neural Engine rule: `RuntimeFailure.engineRefused`, thrown as itself by a failed load.

### 1.6.1 — 2026-10-03

The cross-reference to FACTEXTRACTIONKIT_SPEC § Measured-peak receipts beside a model asset names that section's
version, 1.27.0.

### 1.6.0 — 2026-10-03

The GLiClass classifier, LLMLingua-2 and the standalone Arctic selector are charged the measured
receipt beside their model asset, replacing their estimates (§ Admission and lifetime).
`LLMLinguaProfile.estimatedPeakBytes` is removed.

### 1.5.0 — 2026-10-02

Every KGFact package is charged its measured peak, and the judge is charged, loaded and unloaded
as a runtime backend (§ Admission and lifetime). `unloadIfIdle(packageID:)` /
`unload_if_idle` unloads one idle backend at once; admission and idle release are unchanged.

### 1.4.0 — 2026-10-02

Admission unloads idle backends, least recently used first, before it refuses (the Swift step-24 drain was refused memory with idle finder members
still charged beside the extractor).

### 1.3.1 — 2026-10-02

The integer rule names the manifests it covers; the finder package and member
manifests keep their own rule.

### 1.3.0 — 2026-10-02

The manager verifies a package's assets again after the factory loads it, both
ports. Installed packages (the install record and its verification), the training
ID, and the shared JSON integer rule.

### 1.2.0 — 2026-10-01

Combines the entries of two development lines (one to 1.1.0, the other to 1.0.1). The two lines numbered some versions independently, so a version number can appear twice below.

### 1.1.0 — 2026-09-29

Added the `reservedMarker` failure for requests holding a reserved prompt marker.


### 1.0.1 — 2026-09-28

Removed links to private lab records and lab/test commentary; the contract text is unchanged.

### 1.0.0 — 2026-09-23

Publish the lifecycle/admission contract and consumer seams, including device-budget
and host controls.

## 6.0.0 -- 2026-11-28

- kslypowupszmruwzpsylpqnymskntkkt: ModelRuntimeKit: rename the model package identifier to weights_id

## 7.0.0 -- 2026-12-09

- zkppzuzzvrvovxxnpxzsrxvkxyxrvvxp: land zkppzuzzvrvovxxnpxzsrxvkxyxrvvxp (zone/ModelRuntimeKit)
- qltuytrmkltqrmsnowmtquzlrykvxxus: land qltuytrmkltqrmsnowmtquzlrykvxxus (zone/orc)
- mwyqwtzlyxznrqvuxyrptqwtzxlonpoq: land mwyqwtzlyxznrqvuxyrptqwtzxlonpoq (zone/ModelRuntimeKit)
- nunwqmorktusnxluyzxuwknnrnsnrpzv: land nunwqmorktusnxluyzxuwknnrnsnrpzv (zone/ModelRuntimeKit)
- skspkoqonmpxnoypsszquxstntolxxql: land skspkoqonmpxnoypsszquxstntolxxql (zone/orc)
- tllmtlqospxsrmwwkpluqqwruoptvuuk: land tllmtlqospxsrmwwkpluqqwruoptvuuk (zone/orc)
- moymvmqqlzupquyotrmmuvkmmwpksovw: land moymvmqqlzupquyotrmmuvkmmwpksovw (zone/ModelRuntimeKit)
- tynyynswslyzllwpsqokuxmzulkktowk: land tynyynswslyzllwpsqokuxmzulkktowk (zone/orc)
- smvmsyoyvqovvrkmwulzqtwvwtqvlsvq: land smvmsyoyvqovvrkmwulzqtwvwtqvlsvq (zone/ModelRuntimeKit)
- tutuzxnzrwqkkvvxkunstlxnmmllkwux: land tutuzxnzrwqkkvvxkunstlxnmmllkwux (zone/ModelRuntimeKit)
- xyllnpltzmnxrkvomoyrskvvmlkozzyv: land xyllnpltzmnxrkvomoyrskvvmlkozzyv (zone/orc)
- ypvxtzulpkkpztnmqssytnqvyrlsuukq: land ypvxtzulpkkpztnmqssytnqvyrlsuukq (zone/orc)
- qwsxsvxmpxwlxnquwzmzrknnxpzlmpmv: land qwsxsvxmpxwlxnquwzmzrknnxpzlmpmv (ModelRuntimeKit)

## 7.0.1 -- 2026-12-09

- mxylllzlxwqsvnytzzxrrnouyqknsoym: orc: spec text for published code. MODELRUNTIMEKIT_SPEC says MootAIChild refuses a mootai path that is not a regular file with an exec bit, symlinks followed, in both ports, and that no check ties the child to the running image. ARIA_MCP_SPEC 8.3 says a candidate row withholds sscFacts for a drawer whose undeclared provenance sensitivity LocusKit's fail-closed decode reads as secret. MOOTX01_CLI_SPEC cites follow the code on develop. ENGRAMLIB_SPEC states the wire surface EngramLib exposes through the Engram alias, the WireError name in both ports and a new conformance item C-5 for the wire form. jin.toml adds the zone-level idle-watch startup-boundary check. Public copies regenerated.

## 7.1.0 -- 2026-12-10

- xlkxvmkklznpympwsulouuzvyutkuvuu: ModelRuntimeKit: COL small fp16 loads through a shared token-id split in both ports

## 7.1.1 -- 2026-12-10

- vrlxkmslwxqlsyunwqrovpvurkxwlmxv: docs: MODELRUNTIMEKIT_SPEC: token ids reach the Neural Engine as Float16 digit planes through the shared token-id split, and the COL small fp16 live tests join the receipt measurement list; NativeLLMLingua and EmbeddedLLMsInventory put the LLMLingua token lookup on the engine

## 7.2.0 -- 2026-12-10

- qrvyvkzlvrxkwlwntwsvtzpnvorqsosr: land qrvyvkzlvrxkwlwntwsvtzpnvorqsosr (ModelRuntimeKit)

## 7.2.1 -- 2026-12-11

- wnuqslmnumzxwsqwkyvyvussonqvxrom: docs: GENIUSLOCUSKIT_SPEC I-8 lists the verbs that still default now after stage 1 (setSSCFacts(in:_:for:now:), reanchor, mutate, withdraw, learn, captureDatasetHandle, factsForMemory, memoriesForFact, readDiaryEntries), the clockless memoriesForFacts kept for CognitionKit's RecipeEstateReads, and the Rust _at pairs; the mounted write set and the fact-vector read table name the now forms. MODELRUNTIMEKIT_SPEC names the Float16 planes helper in both ports. Doc-Level: minor

## 8.0.0 -- 2026-12-14

- rpwkmsztxynyvqsoorltzmokoyokulrx: land rpwkmsztxynyvqsoorltzmokoyokulrx (orc)
- xqwlxwwrmrwyvzwyuwqkwnmmqqslkotz: orc: designer spec lines for the ONNX and Core AI model loads. CORPUSKIT_SPEC 12.2: the Swift span encoder takes the two-asset fp16 hi/lo Core AI form when both assets are present. ONNXRUNTIMELIB_SPEC 7 follows what tooling-ort-in-release shipped: lib/ holds only the runtime's shared libraries, notices ship in lib/, the writer is mootx01 models ort-library run as the installing user. MODELRUNTIMEKIT_SPEC names the LLMLingua window boundary ids (mBERT 101/102/0, XLM-R 3/3/3). FACTEXTRACTIONKIT_SPEC: the Rust ONNX GLiClass finder member (runtime gliclass-onnx, Float16 base-64 id planes, attention_mask, host-built label_pool, first label-count logits columns) and the GLiClass parity line (own_reference gated at 0.01, lab probabilities reported). Doc-Level: minor
- ptywukwzvqqnyonzypknqkmzyyqmwprx: orc: root installers and Jin checks follow tooling's release changes; designer ADRs 0035 and 0036. Root install.sh and install.ps1 install the newest plain vMAJOR.MINOR.PATCH release (no prerelease or draft) and place the archive's ONNX Runtime lib/ through 'mootx01 models ort-library', as scripts/ does. jin.toml gains tooling-install-release-tag-unit and tooling-ort-release-unit, and caller_env for MOOT_ARCTIC_ONNX_MEMBERS, MOOT_GLICLASS_ONNX_MEMBERS (fact-extraction-kit-providers-integration), MOOT_COL_LARGE_* (swift-ModelRuntimeKit-zone) and MOOT_LATTICE_FGZ_COREAI_ASSET / MOOT_LATTICE_FP32_COREAI_ASSET (swift-LatticeLibProviders-zone). ADR 0035: XLM-R LLMLingua windows use the tokenizer's own ids 0/2/1, with the MODELRUNTIMEKIT_SPEC window-ids text. ADR 0036: Rust ONNX finder members. FIX-FORWARD: root install.sh / install.ps1 lib/ placing copies archive symlinks without checking their targets, as tooling's scripts/install.sh does (Kong security low on sumpuzzy); fixed with tooling's fix. Doc-Level: major
- sqrlmmkswvlkvtnlxptuvkkqzpmwnvrv: ModelRuntimeKit: LLMLingua-2 goes ONNX-only in Rust, XLM-R windows and tokenizer pin agree across ports, over-limit input is requestLimitExceeded
- oonpllukoonnwwzowlquowtnkxvzqrxs: ModelRuntimeKit: the five input-limit tests move to the integration targets
- zvwtzvrznxxvuzsvzqvumokltlzpptyr: Specs: a Core AI rung's load is the model open plus the functions the loader takes before it returns; the engine guard covers all of it (a purge at either is cleared and loaded once more), and a function load that throws fails its rung like a failed open (MODELRUNTIMEKIT_SPEC The compute ladder, CORPUSKIT_SPEC The Neural Engine rule, FACTEXTRACTIONKIT_SPEC The compute ladder). jin.toml: corpus-kit-providers-integration passes MOOT_CEM_ONNX_DIR and MOOT_CEM_VOCAB through to CorpusKit's CEM three-plane live test. Doc-Level: minor
- xvkzqwporwpowttzkqsmynwlwunzuxzy: land xvkzqwporwpowttzkqsmynwlwunzuxzy (ModelRuntimeKit)
- tylwwqxzoukrwtyuoqptvnszmusymlpq: Specs: M8 lattice FGZ in both ports, Bonsai retired in Swift (LATTICELIB § 11 incl. Swift architecture fdc-lattice-gliclass-fgz-coreai, MODELRUNTIMEKIT receipt key, MODEL_ENGINE_TARGETS, ADR 0033); M5 ServingLib (ADR 0038, SERVINGLIB_SPEC and INTERFACE, LoopbackHTTP Rust port, ARIA_MCP serve-through, PersistenceKit Python surface). jin.toml: checks dir-PersistenceKit-python-zone and lattice-lib-providers-integration. Doc-Level: major
- kvkkxtvltvkxxwyrqvkvrulqnmlwszuk: ModelRuntimeKit: Rust live check for the COL large fp16 ONNX package (mrk-col-large-onnx-live)
- zmvtvroqllkuqnzzwszxqrnxvlypzouy: land zmvtvroqllkuqnzzwszxqrnxvlypzouy (orc)
- lkpysmxmsutmkuqktqsqmzqtmkrrxwxr: land lkpysmxmsutmkuqktqsqmzqtmkrrxwxr (orc)
- owtzpnwqmvolokrklsprwmwmunokszlt: ModelRuntimeKit: Core AI function describer (mrk-coreai-graph-signature, Orc #67534), the COL live tests share one support file in the providers integration program, and the path docs
- zyzkputvzxkynrwwzossvnmnqtkzuvqr: land zyzkputvzxkynrwwzossvnmnqtkzuvqr (orc)
- rulvnlwrtysuunwzrszlspwmlqysvyzz: orc: M8 lattice spec text, jin.toml drops MOOT_LATTICE_FP32_COREAI_ASSET and adds the four ServingLib checks, ADR 0040 plugin-repo policy files, M6 one catalog source spec (ADR 0041), the Rust ONNX standalone Arctic selector spec (ADR 0042), and SERVINGLIB_SPEC for the Swift package (sections 3, 4, 5, 7, 11)
- zpmymxlouunpzwqzszsvxoyytmrrvvqk: squash zone/orc
- qvsowsqzmpomksuwkzqzzswlslvtsomx: squash zone/orc
- spxuwppwqkrmtnvoqotloxnqpxvsktsm: squash zone/orc
- mwlrkxsuunnktptyrnrzmlpqummwnwtx: squash zone/orc
- yspmktlsmuvsvtonvovkuptrszlqpoms: land yspmktlsmuvsvtonvovkuptrszlqpoms (orc)
- pwqwqvnvxptpqqkvtzowonxwwnxtsyys: orc: Core AI compile signs read in the child's own process (ADR 0060) and the GLK serve line names its unit and provider (ADR 0061); a missing or purged compiled entry is compiled ahead, never loaded again in a request, and the purge clear goes through AIModelCache.deleteEntries (ADR 0062, 0063); Windows installs over an earlier LOCALAPPDATA Programs install move PATH, keep the old files and print one line, and upgrade re-points tasks, client entries and ort_library (ADR 0064); ONNXRUNTIMELIB 7/8 carry the Windows ML catalog provider choices (ADR 0065). Root install.ps1 refuses an archive missing mootx01.exe, mootai.exe or DirectML.dll before placing anything and checks mootai.exe's signature up front (fixes yspmktls#1), and takes an earlier LOCALAPPDATA Programs mootx01 off the user and session PATH with the removable-folders line. install.ps1 not run here (no pwsh); its PowerShell 5.1 parse and install cases go to gammaAI through creator (rule 18).
- qvmkmzrxlyzsykqsvxwypuwvxszupvok: ModelRuntimeKit: model loads have no time limit, each model runs in its own mootai child, and models compile at install (sets load-no-timeout, child-per-model). Doc-Level: major - mrk-load-no-timeout (ADR 0056): MootAIChildLimits loses loadTimeoutSeconds / load_timeout, and Rust new takes (idle_seconds, maximum_requests). A load, an unload and a reload after a death end only on the child's answer, its exit or a cancel. - mrk-child-per-model (ADR 0054): MootAIChild supervises one mootai child per model (MootAIModelChild). A child death on a load or run moves only that model down one unit (--start-unit gpu, then cpu); a death on the CPU fails. The breaker, GPU-first, reaping and never-two-resident hold per model. New: ModelHost.adoptStartUnit, ModelProcessPolicy.startUnit, ModelComputeUnit.unitBelow, MootAIHosting.arguments(gpuFirst:startUnit:), with Rust twins. Under Wait, Core AI's own GPU fallback walks on to a GPU load. - mrk-compile-ahead (ADR 0058/0059): ModelCompileAhead.compile / compile_ahead::compile is the install call. A rung checks its compiled entry first: a missing one is skipped, recorded and compiled ahead in the serving child. CoreAICompiledCache moves down into ModelRuntimeKitProviders; its clear uses AIModelCache.deleteEntries (INSTALLER_INTERFACE, ADR 0063). - docs: INTERFACE for load-no-timeout and child-per-model. FIX-FORWARD: CoreAIModelLoad clearAfterEngineFailure clears on any non-refusal engine error, not only the purge signature (high) FIX-FORWARD: rust/src/compile_ahead/queue.rs:46-82 a panicking job leaves the queue busy and wait_idle never returns (high) FIX-FORWARD: all units skipped records the model off, not waiting (ModelComputeLadder.swift:49, ModelHost.swift:254-258, rust mootai_wire/backend_loader.rs:28-30, model_host/failure_status.rs) (boundary) FIX-FORWARD: the better unit is not swapped in after a queued compile lands; it returns only at recycle or idle exit FIX-FORWARD: rust/src/mootai_child/tests/crash_tests.rs held-load test cannot fail if a load arms a deadline; add an armed-deadline count seam (twin of Swift watchdogsArmed) FIX-FORWARD: rust/src/mootai_child/tests/test_support/held_stop.rs:118-131 the Drop kill loop has no bound of its own FIX-FORWARD: Tests/Integration MootAIChildDeathTests.swift lost aCrashDuringAnUnloadReportsNothing; restore it on one modelChild(creating:) FIX-FORWARD: MootAIChildBreakerTests.swift:25,34 and crash_tests.rs:69,73 accept any failure; match the 'died on its last unit (cpu)' prefix FIX-FORWARD: Sources/ModelRuntimeKit/MootAIChild+Constants.swift:5-6 stale header FIX-FORWARD: small files: ModelProcessPolicy+StartUnit.swift, MootAIChild+Routing.swift, rust process_policy/start_unit.rs, mootai_child/move_down.rs, compile_ahead/scope.rs, mootai_wire/backend_loader.rs, ModelCompileAhead+Scope.swift FIX-FORWARD: house-design rule 1: the GPU-first-then-floor step is written twice (ModelHost.swift:57-60, CoreAIModelLoad.swift:76-77) FIX-FORWARD: Rust MootAIChild::health asks children one at a time, so one wedged child delays the rest FIX-FORWARD: false-alarm test rows cannot fail (ModelCompileAheadTests.swift:45,131-133; rust/tests/compile_ahead_tests.rs:72) FIX-FORWARD: the pinned retry announces before the refusal check (load_on_ladder_checked.rs:80, walk_rungs.rs:49) FIX-FORWARD: wrong group, move to integration: MootAIWireTests.swift:97, ModelCompileAheadTests.swift:52, rust/tests/compile_ahead_tests.rs:112,176, rust/src/mootai_wire/tests.rs:195, rust mootai_child/tests/per_model_tests.rs FIX-FORWARD: docs: MODELRUNTIMEKIT_INTERFACE lacks mrk-compile-ahead's surface (ModelCompileAhead, ModelUnitCompile, ModelCompiledEntry, ModelCompileAheadQueue, CoreAICompiledCache, compile_ahead::*) and the named test surface (MootAIModelChild, modelChild(creating:), setGracefulExitSeconds, setReapObservation, unreapedProcessID); AGENTS.md :73, :104, :259 and file rows
- upvypwnttlstzswrnvkmoumzurstusoy: land upvypwnttlstzswrnvkmoumzurstusoy (orc)
- nqrmxosmnrutnnkxtlpryqwrmoqsqkzu: orc: spec and ADRs for the ONNX provider lists and the Windows installers. ADR 0074: each list of a rung starts a fresh session with the caller's settings, and a build or configure failure is that list's error (ONNXRUNTIMELIB_SPEC 8). ADR 0075: a placement record names the unit and carries no provider list name. FACTEXTRACTIONKIT: J-v23's ONNX form needs no vitisai block. MODELRUNTIMEKIT_SPEC: mootai compile usage as mx-install-compile built it, and the mootai status line (ADR 0056 built: a load ends only on its answer or the child's exit). ARIA_MCP_SPEC 6.4: a synthesized reply carries the request's id and a relayed body is written as sent (ADR 0068); ADR 0076. INSTALLER_INTERFACE: both PowerShell installers stop running services before they place binaries.

## 8.1.0 -- 2026-12-15

- rnnqkkosxrsnupqvnuvsmoykyxouowow: land rnnqkkosxrsnupqvnuvsmoykyxouowow (ModelRuntimeKit)
- tqsslunkrmxwvyqoywpklovxyvkvuxpo: land tqsslunkrmxwvyqoywpklovxyvkvuxpo (orc)

## 9.0.0 -- 2026-12-15

- pyqvvtzpyquzkmmlvrkrtlrvrzwtmmuw: land pyqvvtzpyquzkmmlvrkrtlrvrzwtmmuw (ModelRuntimeKit)

## 9.1.0 -- 2026-12-15

- rnoqpzouvzqzuoturskysozmowwkyzow: ModelRuntimeKit: fix-forwards after set walk-norung. A pinned walk ends on the GPU barrier and on Refused before any compile retry, and an absent pinned rung ends NoRung. Rust LLMLingua runs the engine check only on the macOS Neural Engine rung (one shared predicate, engine_rung_is_coreml). Swift multi-asset unit entries are in place only when every asset's is, nothing to check only when none has anything, and missing for any other mix. Swift drops held move-ups on any state but running lower, and drops landings kept for a discarded load, as Rust does (ADR 0099). compile_ahead announce and record_outcome are crate-internal. Test rows for the marked GPU fallback, compileUnits outcomes, per-unit multi-asset entries and multi-asset retries. A Rust ZIT: an engine refusal in a span loader records Waiting and never tries the GPU. The AGENTS.md int8 line is corrected. Doc-Level: patch - INTERFACE wording for with_engine_check (macOS only) goes to the designer; no signature changed. FIX-FORWARD: rust-providers/src/llmlingua_onnx/llmlingua_onnx_backend_factory_load_placed_impl.rs:41-46 sev 2: no test drives the macOS refusal-drops-session branch (needs a real Neural Engine ZIT) FIX-FORWARD: Tests/ModelRuntimeKitTests/CoreAIModelLoadTests.swift:400-401 sev 2: the GPU entry missing, wait, refused in process row injects the refusal through refusedInProcess, which compileUnits never reads, so it expects failed where the real path gives barredByEngineRefusal FIX-FORWARD: Tests/ModelRuntimeKitTests/CoreAIModelLoadTests.swift:384-386 sev 3: gpuBarred copies gpuLoadBarredReason wording; build it from ModelEngineRefusal description FIX-FORWARD: Tests/Integration/ModelRuntimeKitIntegrationTests/CoreAIUnitEntryMeasureLiveTests.swift:46-48,53 sev 2: with shared engine and GPU keys nothing checks the GPU, and :53 is vacuous when gpuKeys is empty FIX-FORWARD: rust/tests/integration/compile_ahead_integration_tests.rs sev 3: 314 lines, over the 300-line test file limit; move the new test to its own file and share the loader builder FIX-FORWARD: rust/src/model_host/recheck_after_compile_tests.rs:174-186 sev 3: the Idle test backend copies Quiet (tests.rs:209-222, mootai_wire/tests.rs:71-82); share Quiet and delete Idle FIX-FORWARD: Sources/ModelRuntimeKit/ModelHost+RecheckAfterCompile.swift:37 sev 3: the states nil guard in forgetLandedUnlessLoading can never be false; drop it FIX-FORWARD: rust-providers/src/onnx_compiled_entry_tests.rs sev 2: no in-place row and no regular-file row for onnx_compiled_entry FIX-FORWARD: rust-providers/src/rung_error_to_rung_failure_tests.rs:61 sev 2: row name says refusal where the outcome is a failure FIX-FORWARD: rust-providers/src/onnx_compiled_entry_tests.rs sev 3: the coreml regular-file row may fail on Windows FIX-FORWARD: Tests/Integration/ModelRuntimeKitIntegrationTests/MeasureLive sev 2: timeLimit of 5 minutes at :11 against MODELRUNTIMEKIT_SPEC :690-693 (tests never measure time) FIX-FORWARD: Tests/ModelRuntimeKitTests CompileAhead tests sev 3: shared test setup belongs in ModelRuntimeKitTestSupport

## 9.1.1 -- 2026-12-15

- kupxxvnypqstppmztsowkvlmyovkonzw: orc: spec text for sets walk-norung and onnx-provider-lists follow-ups (ADR 0092-0097), install.sh records and removes what it places in a custom layout, the estate tree home rule, and jin.toml MOOT_NUEXTRACT_ONNX_TINY

## 9.1.2 -- 2026-12-15

- suvlnzqlxkmwvvpurrxqoltsnkzyvnzt: orc: spec and root installers for sets tiny-serve-compile and walk-entry-at-use (ADR 0100-0109), install.ps1 Path kind rule, estate-tree spec, docs pass

## 9.1.3 -- 2026-12-16

- toovylmuqmkqvvxnymvvmnnxxxxmqprm: land toovylmuqmkqvvxnymvvmnnxxxxmqprm (orc)

## 9.1.4 -- 2026-12-16

- uszmymrykmnytzxsznlnslouotkmyszp: orc: ADR 0113 uninstall picker pre-check, ADR 0114 Rust ONNX finder/judge with no runtime reads unavailableBackend (MRK SPEC), ADR 0115 upgrade PATH kind warning (INSTALLER_INTERFACE), FEK SPEC Tiny extractor compile status, ARIA_MCP_INTERFACE result keys in UTF-8 byte order both ports

## 9.1.5 -- 2026-12-16

- qyutslnrkkwklwnluxpxrztpuqswrxtx: ModelRuntimeKit: a captured walk that skipped a rung and then meets an asset-class failure ends off with it, missing units still queued, both ports (designer #75399, set mrk-asset-off); docs for the captured-walk waiting reason

## 9.1.6 -- 2026-12-16

- mxzntoosyprqylvllxskkzlvuwnwqzzk: land mxzntoosyprqylvllxskkzlvuwnwqzzk (orc)

## 10.0.0 -- 2026-12-16

- nvmwvtxnnulnmmmszpyppyrvlwqltwsn: land nvmwvtxnnulnmmmszpyppyrvlwqltwsn (ModelRuntimeKit)

## 11.0.0 -- 2026-12-16

- qtotqyvywklurzsxrlwozorpssmxtywx: land qtotqyvywklurzsxrlwozorpssmxtywx (orc)
- qmzwwolsznnwxwtxronmnkpxoskyyxlv: land qmzwwolsznnwxwtxronmnkpxoskyyxlv (ModelRuntimeKit)

## 11.0.1 -- 2026-12-16

- vuxzvzoywlnmyvknlqopskorowqyrnpv: land vuxzvzoywlnmyvknlqopskorowqyrnpv (orc)

## 11.1.0 -- 2026-12-16

- rswvtsknnxtnuznqupmqvzpxsyzottuv: docs: designer specs after LatticeLib nsokmrop and for harness-memory enable and settings backup. MODELRUNTIMEKIT_SPEC: the lattice classifier reads its rungs' compiled entries through onnx_compiled_entry like every other Rust ONNX loader; its no-entry Status line goes. INSTALLER_INTERFACE: enable harness-memory runs the same five steps every time in both ports (a settings file that is not JSON stops it before the question with exit 1, a declined Proceed? prints Cancelled — no changes made. and exits 0, the ingest sweep runs on every enable and --ingest-all drops only its per-project questions), Status for Rust's already-enabled stop and Swift's Aborted. and lenient read (ADR 0133). A command that changes settings.json first copies it as settings.json.mootx01-bak-YYYYMMDD-HHMMSS (UTC) in both ports; no change, no write and no copy; an existing copy is kept; a failed copy stops the command before the change; Status for the port gaps (ADR 0134). Doc-Level: minor
- lxnzxnnsszyzmrqkxtmuyzotvpsoynpo: land lxnzxnnsszyzmrqkxtmuyzotvpsoynpo (ModelRuntimeKit)

## 11.1.1 -- 2026-12-16

- kynxtvnsotzotqslowkntkwknpwtvqtp: docs: designer specs after set main-hash-size and mootx01 mtunlltu, and the client-config backup rule. INSTALLER_INTERFACE: backupExisting copies to <name>.bak-YYYYMMDD-HHMMSS in UTC in both ports, keeps a copy already there and fails the call before the write when the copy fails, Status for the port gaps (ADR 0135); --no-restore answers the offer before the daemon in both ports so its Rust Status goes, restoreMemories takes yes:, Swift SweepStep and HarnessMemorySettingsParseError rows with their Rust twins, disable harness-memory refuses a settings file that is not JSON with exit 1 in both ports, Status for the false Rust --yes advice on that line. MODELRUNTIMEKIT_SPEC: rung_unit is the providers crate's public unit mapping, Status for the FEK and CorpusKit copies; refusal_clear_ending builds the refusal ending, CorpusKit included; ONNXRUNTIMELIB_SPEC § 8 and the FEK compile-ahead Status name onnx_compiled_entry, and an unlistable plan folder naming the graph makes the entry unreadable (ADR 0136). Doc-Level: minor

## 11.2.0 -- 2026-12-16

- kptusyukxrmyqqwokquxklzowsnlsrpl: docs: designer specs. MODELRUNTIMEKIT_SPEC: Swift ModelComputeLadder.NoRung is the no-rung failure of an uncaptured walk that tried no rung; a pinned compile that lands is recorded on the pinned unit (ADR 0137). INSTALLER_INTERFACE: enable sets autoMemoryEnabled false, disable and uninstall remove it only when false; uninstall runs its harness-memory step after the estate check and Codex restore and before any unwiring, and its failure stops the uninstall; Status for the port gaps (ADR 0138). Doc-Level: minor
- ytxppmqrkqppxzsnzwrxvvyzvwownzyw: land ytxppmqrkqppxzsnzwrxvvyzvwownzyw (ModelRuntimeKit)

## 11.2.1 -- 2026-12-16

- qozqskmnmmwsmnxznxmtwkktowmzwmmq: docs: designer specs for set walk-entry-at-use. MODELRUNTIMEKIT_SPEC: CoreAIModelLoad throws Swift ModelComputeLadder.NoRung through, so the model host records the model off with its reason (ADR 0139). CORPUSKIT_SPEC 12.2: a Swift walk that opens no rung, captured or not, ends modelUnavailable with the walk reasons, and one that skipped a missing entry then failed a lower rung ends loadFailed, in both ports, no new case; Status for Swift raw Waiting until ck-load-at-use lands (ADR 0140). Doc-Level: minor

## 11.3.0 -- 2026-12-16

- owmvuwqvylmklnnpvlouqlxmszmzskvo: docs: designer specs for set walk-entry-at-use. CORPUSKIT_SPEC 12.2: outside a capture a Swift walk that opens no rung ends modelUnavailable and a skip then failed lower rung ends loadFailed, as Rust; inside a capture Swift passes ModelCompileAhead.Waiting through, its reason "compiled entry missing; compiling ahead" when no rung was tried and each unit reason in walk order when a lower rung failed (ADR 0141). FACTEXTRACTIONKIT_SPEC and MODELRUNTIMEKIT_SPEC: the Rust Tiny serving-child load runs inside compile_ahead::load_at_use under nuextract on the shared queue, Rust compiles its Tiny by model name through that closure, and Rust mootai bench loads uncaptured; Status lines until built (ADR 0142). Doc-Level: minor
- tvpnzooqornqqspnwwplnknknnlmmpxs: land tvpnzooqornqqspnwwplnknknnlmmpxs (ModelRuntimeKit)

## 11.3.1 -- 2026-12-17

- xltnkvxuwksxxwytrxlxttoxmmwuynqw: docs: designer specs after set walk-entry-at-use and mootx01 wwpnxmzv. INSTALLER_INTERFACE matches the harness-memory enable, disable, uninstall and backups (ADR 0143, 0144); harness restore treats a slug or name as one path segment on every OS, skipping backslash and colon names in both ports, and a failed estate listing prints its reason (ADR 0146, 0148). CORPUSKIT_SPEC and CORPUSKIT_INTERFACE skip and no-rung wording; MODELRUNTIMEKIT_SPEC and FACTEXTRACTIONKIT_SPEC ADR 0142 Status out; the Rust Tiny no-rung walk and an ONNX Runtime that does not initialize answer the host Failed with their reasons through one ModelRuntimeKit mapping (ADR 0145, 0147). Doc-Level: major

## 11.4.0 -- 2026-12-17

- tqrnqvwxmlwtlvstxxyuwzpxmnzsoqtt: ModelRuntimeKit: public Rust load-at-use surface and the zone's test fix-forwards.

## 11.4.1 -- 2026-12-17

- vospsnlsnzqtsusyksvovzwtqntlxrmt: docs: the Rust Tiny host Status lines in MODELRUNTIMEKIT_SPEC and FACTEXTRACTIONKIT_SPEC name what TinyEngine answers (Failed with the walk reasons or the runtime status, captured or not) and that tiny_backend still gives Failed("unavailableBackend"); graphs whose geometry the loader refuses are an asset failure that ends a captured walk off (ADR 0149). Doc-Level: minor

## 12.0.0 -- 2026-12-17

- zssnsnlpxrmwxwoztzmprzovnloprnss: land zssnsnlpxrmwxwoztzmprzovnloprnss (ModelRuntimeKit)

## 12.1.0 -- 2026-12-17

- mzrkxqvnyvtzokrxqpxmxqvyqnmqxxml: land mzrkxqvnyvtzokrxqpxmxqvyqnmqxxml (ModelRuntimeKit)

## 12.1.1 -- 2026-12-17

- smwlyyyxkuqxzotppvpoupyqznxnzyyv: docs: the spec follows the code just landed. The Core AI cache folder is the bundle identifier, else the process name (CoreAICompiledCache.cacheFolderName; MODELRUNTIMEKIT_SPEC, INSTALLER_INTERFACE install clear and load sentinel; ADR 0150). The worker program Tiny loader gives a no-rung walk Failed with its reasons and registers through mootai_wire::walk_backend_loader, so a runtime that does not start keeps its status (MODELRUNTIMEKIT_SPEC, FACTEXTRACTIONKIT_SPEC; ADR 0151). The ONNX Tiny geometry check, the whole load check, is an asset failure, built (ADR 0149 Status). Loaders that name the rung by ModelComputeUnit take its directory through unit_cache_dir_from_default. INSTALLER_INTERFACE harness-memory rows follow the strict settings read, the hook-path directory stop and the step callback, and ingest matches a restored file estate row by its exact location string (ADR 0152). Doc-Level: minor

## 12.1.2 -- 2026-12-17

- qqyoxlvmoyyuxxnlznuqllukvokptlpp: docs: no product process loads LLMLingua; both Core AI exports load and compile in the mootai child, and Swift mootai hosts w8a16 as Rust does (MODELRUNTIMEKIT_SPEC § The mootai child, INSTALLER_INTERFACE Model packages, MOOTX01_CLI_SPEC § 1, MOOTX01_CLI_INTERFACE; ADR 0155, Status lines for today). mootai compile names what the loader gives its host, so the Rust Tiny line carries ONNX Runtime status while finders and judges keep unavailableBackend (ADR 0154). Core AI cache-folder wording: the engine guard clears the folder cacheFolderName() names, clear(entryNames:) takes cache folder names (ADR 0153). Doc-Level: minor

## 13.0.0 -- 2026-12-20

- kxmmlwpporxrxtmkwrvqtkrlsqywwtqn: land kxmmlwpporxrxtmkwrvqtkrlsqywwtqn (ModelRuntimeKit)

## 13.1.0 -- 2026-12-21

- ulmpmxqlzksvwwrrnkwknulylnwuqtvy: land ulmpmxqlzksvwwrrnkwknulylnwuqtvy (ModelRuntimeKit)
- olvuxsmltpkrxmyrxmwxnmvynykttkvt: land olvuxsmltpkrxmyrxmwxnmvynykttkvt (orc)

## 13.1.1 -- 2026-12-23

- qqryvuskrlvxwxwmvyvpupkzsrvmwtmt: land qqryvuskrlvxwxwmvyvpupkzsrvmwtmt (orc)

## 13.1.2 -- 2026-12-23

- nxntrknwklklosqqylopuonzzkpnlrrt: docs(orc): reapply the designer's spec work held back for the recovery batch: ADRs 0206-0230 with their spec and interface lines, public twins and jin.toml (the reverse of the recovery back-out; ConvergenceKit spec lines already on develop)

## 13.2.0 -- 2026-12-24

- soqxnzswlnvymqyxtvqrokqrqkpzkkov: land soqxnzswlnvymqyxtvqrokqrqkpzkkov (ModelRuntimeKit)
- umtwwknpqvmvztwzvuvwsmwlrtomtlpw: land umtwwknpqvmvztwzvuvwsmwlrtomtlpw (orc)

## 13.2.1 -- 2026-12-24

- xxupyrykvuyuwottzzxopoptosztnxzr: orc: kit docs homes, spec rulings and public twins since 13d41671cb

## 14.0.0 -- 2026-12-24

- rytpuurovtpzktwmkkmsuozvsnqzpwwz: land rytpuurovtpzktwmkkmsuozvsnqzpwwz (ModelRuntimeKit)

## 15.0.0 -- 2026-12-25

- uymywnswrktnztottkormksvxwyzyxum: land uymywnswrktnztottkormksvxwyzyxum (ModelRuntimeKit)

## 16.0.0 -- 2026-12-26

- wqrukvunpqtxulwktwpnpzyqvrqzrxkv: land wqrukvunpqtxulwktwpnpzyqvrqzrxkv (ModelRuntimeKit)

## 18.0.0 -- 2026-12-27

- mmpoyykxxtyulmxnsuuyznwpwnxnukls: ModelRuntimeKit: LoRA adapters on one resident fp16 base (both ports), and test and decode fix-forwards

## 19.0.0 -- 2026-12-27

- mxowkqvzssvpysxtztqworyxpzuyqxqn: land mxowkqvzssvpysxtztqworyxpzuyqxqn (ModelRuntimeKit)

## 20.0.0 -- 2026-12-28

- ylnzykovmvqwplokrplymnosntkvlyxr: land ylnzykovmvqwplokrplymnosntkvlyxr (ModelRuntimeKit)
- konzouuzqwpklwwottvzzvqmnszxokoy: land konzouuzqwpklwwottvzzvqmnszxokoy (orc)

## 20.0.1 -- 2026-12-28

- xzslrvrwyvzxpynvwxksvtxrwzspzppx: orc: ADRs 0323-0327 and their spec lines: new estate files take the requested posture, the identify-first maintenance open Status, the LoRA base package layout with one adapter for both runtimes, the FactExtractionKit base row, the product extractor on the resident base with base and adapters shipped as defaults, community contract 1.4.0 with reason code posture-mismatch, and the INSTALLER/MRK lines for the base and adapter kinds. Doc-Level: minor

## 20.1.0 -- 2026-12-28

- qwrkyqskvuvlnvqtwoqmnrwkopqozurn: land qwrkyqskvuvlnvqtwoqmnrwkopqozurn (ModelRuntimeKit)
- nmznspsmvtmyumrnxwytrlqrwrzxpwmt: land nmznspsmvtmyumrnxwytrlqrwrzxpwmt (orc)

## 21.0.0 -- 2026-12-28

- korvvqnyutssvvknpwmuyqxxumlpnqto: land korvvqnyutssvvknpwmuyqxxumlpnqto (ModelRuntimeKit)
