# FACTEXTRACTIONKIT changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries from the kit changelog

- 2026-10-17 — fact-template-pattern: `pattern.json` (AI model lab e3bca4d, byte for byte) is the 40th template in `Tests/Conformance/template_projection_v2_templates/`; tiny prompt vector 120 cases and parser vector 513 cases regenerated (pattern cases added, the rest unchanged); projection tests pin 40 templates, 20 facts, gold cases for all but pattern (SPEC/INTERFACE 1.47.2).
- 2026-10-16 — mootai-wire-in push 1: MootAIChild supervisor and NuExtract worker surface added in both ports, with no resend after a protocol fault (SPEC/INTERFACE 1.47.1).
- 2026-10-16 — comment-trim: mission, ruling and memory IDs, attributions and history wording removed from comments in both ports; no code change.
- 2026-10-17 — modelhost-unload-parity: Swift MootAIWire classifier unload now calls ModelHost.unloadBackend, matching Rust.
- 2026-10-17 — comment-review-1017-fek: the review's 2 DEFECT and 14 medium comment findings fixed in both ports, and lab-commit/mission pins dropped from conformance generator docstrings, fixture descriptions and the SPEC prompt reference (SPEC/INTERFACE 1.47.3); comments and descriptions only.
- 2026-10-19 — mootai-wire-in push 2a: mootai admits judges itself, Tiny engine load and answer live in mootai_wire, unavailable maps to unavailableBackend in both ports, MootAIChildLimits closed, zone worker bin removed (SPEC/INTERFACE 2.0.0)
- 2026-10-19 — mootai-wire-in judge-registry digest: the judge registry keeps each package's template digest beside its loader (Rust) or package (Swift) and exposes it per descriptor (`judge_template_sha256`, `judgeTemplateSHA256(for:)`) for a child judge load; the mootai_child_tests route comment names routes, no line numbers (SPEC/INTERFACE 2.1.0)
- 2026-10-21 — mootai-wire-in-2 (last step): R-158's FactExtractionKit share is retired: the parent-side classifier worker host and its backend, the worker-process Tiny initializer and its lifecycle, `CoreAIRunningImage`, `cancelCurrentRequest`, the Rust `executable_path` field and the empty `inline` feature; the mootai child is the only product host; K-210 test names aligned in both ports (SPEC/INTERFACE 5.0.0)
- 2026-10-21 — mootai-wire-in-2 C2 documentation correction: no manifest forwards to the retired Rust `inline` feature; the open integration handoff is AriaMcpKit's `tiny_v1_5` caller dropping the removed executable argument to match the four-argument constructor. Corrects the retirement changelog wording and current-version references; no API or behaviour change (SPEC/INTERFACE 5.0.1, lane guide 2.0.1).
- 2026-10-21 — modelruntime-load-failure: the finder factories type their own tokenizer, manifest, template-library, vocabulary and file-coverage failures as `assetMismatch` (R-169); the shared `CoreAIModelLoad` loader's missing-file `unavailableBackend` and the manager's untyped-load catch-all are unchanged; no signature change (SPEC/INTERFACE 5.0.2).
- 2026-10-23 — k324-gliclass-twin-names (K-324, R-14): AriaMcpKit Rust gains `gliclass_member_descriptor_refuses_invalid_pooling_manifests`, the twin of Swift `gliclassMemberDescriptorRefusesInvalidPoolingManifests` over the same three invalid pooling manifests, and its member-shape test now pins the pooling mode. Tests only, no SPEC or INTERFACE change.
- 2026-10-22 — arctic-twin-pairing (K-251): FactExtractionKit: Swift twins for the Arctic templates-directory load failures.
- 2026-10-24 — test-migration-FactExtractionKit (both pushes): FactExtractionKit's Rust tests run as one program per crate (the model-dependent ones still gated on candle), its last XCTest file uses Swift Testing with every assertion kept, slow tests are fixed or say why, and the zone names the model lab by role with no machine paths (FACTEXTRACTIONKIT_SPEC and FACTEXTRACTIONKIT_INTERFACE 7.0.2). No API or behaviour change.
- 2026-10-24 — test-migration-FactExtractionKit-2: FactExtractionKit names the model lab by role throughout the zone; SPEC/INTERFACE 7.0.2.
- 2026-10-25 — fact-router-number-bound-comment: FactExtractionKit's fact-router comments in both ports now state the true JSON number limit (24 digits including leading zeros, excluding sign, point and exponent); no code changed.
- 2026-10-28 — fact-sampler-promptness (S-173): The mootai worker's memory sample in FactExtractionKit returns at once and never waits on the worker starting, stopping or running inference, reporting no figure when it cannot read one without waiting. FactExtractionKit SPEC and INTERFACE 7.1.0.
- 2026-10-28 — fact-sampler-overlap-rust (S-173): The Rust mootai worker's memory sample reports nothing while a worker is stopping, never another worker's figure. FactExtractionKit SPEC and INTERFACE 7.1.1.
- 2026-10-28 — fact-router-number-bound-pair: The fact router's 24-character limit on numbers in its configuration is now pinned by tests in both ports, including the exact boundary. No behaviour changes.
- 2026-10-29 — machinery-sweep-3 (K-754, K-766): Specification, interface and changelog histories no longer name team roles or review agents, with the recorded facts unchanged: SubstrateKernel's changelog, SubstrateLib (SPEC and INTERFACE 3.3.2), SubstrateML (SPEC 3.0.1), ARIA_MCP's 9.0.8 to 9.0.11 entries, which now state their version class plainly (SPEC and INTERFACE 9.0.12), and FactExtractionKit's test comments, fixture descriptions and 8.0.0 entry (SPEC and INTERFACE 8.0.1); LocusKit's agent guide states its current SPEC and INTERFACE version, 7.0.0.
- 2026-10-29 — fact-reap-deadline (S-196): when a stopped model process does not exit in time, FactExtractionKit stops waiting, keeps counting it until it is cleaned up in the background, and refuses to start another until then, in both ports; the Rust failure type gains a case, so this is a major version (FACTEXTRACTIONKIT SPEC and INTERFACE 8.0.0).
- 2026-10-29 — fact-comment-review-1: FactExtractionKit's code comments drop internal labels and stale pointers and state what the code does; no behaviour change.
- 2026-10-29 — fact-kgf-fixture-label: an internal label is removed from FactExtractionKit's level-map test fixture and its generator; the fixture's data is unchanged.
- 2026-10-25 — gliclass-first-pooling (K-166, K-282, R-174): GLiClass member manifest schema 2 with class_token_pooling in both ports; the SPEC labels the last-span divergence notes BUG K-282; pair 6.0.1.
- 2026-10-25 — r223-last-span (K-282, R-223, R-225): Rust refuses extract_text_features on ModernBERT and label_window drops the flag; SPEC/INTERFACE 7.0.0.


## Earlier entries, moved from FACTEXTRACTIONKIT_INTERFACE.md on 2026-11-12

### 8.1.0 -- 2026-11-08

Minor, version shared with FACTEXTRACTIONKIT_SPEC 8.1.0 (R-2). R-347 adds selector span budgets, Arctic member size lists and the Rust graph selection and padding helpers; the Core AI backend loads each listed graph.

### 8.0.3 -- 2026-11-06

Patch, version shared with FACTEXTRACTIONKIT_SPEC 8.0.3 (R-2). Swift `MootAIChild.unownedExecutor` is the Actor witness for its serial dispatch queue, keeping blocking stop waits off the cooperative pool (S-355, R-325 item 4). Rust normally waits on a stop thread or advances a fallback stop with nonblocking polls. This documents the executor already in the code: no signature or caller change, and deadlines, stop order and errors are unchanged.

### 8.0.2 -- 2026-10-29

Patch, version shared with FACTEXTRACTIONKIT_SPEC 8.0.2 (R-2). Swift `CoreAINuExtractFactExtractor.workerResidentBytes()` is now declared `nonisolated`, so the sample meets ruling S-173 by construction rather than because the actor's other methods suspend: it never waits on the extractor's actor. The signature is otherwise unchanged (still public, async, `Int64?`), and callers are unchanged.

### 8.0.1 -- 2026-10-29

Patch, version shared with FACTEXTRACTIONKIT_SPEC 8.0.1 (R-2). 8.0.1: the 8.0.0 entry states its released history as fact; no API or behaviour change.

### 8.0.0 -- 2026-10-28

Released history: develop/1.1.x's last released entries are SPEC 2.1.0 and INTERFACE 2.1.1, and this 8.0.0 entry states the whole change against INTERFACE 2.1.1. It is the only entry for this feature: the typed start refusal and its reap deadline, the pipe-ended kill wait, the symbols the text cites and the kill_and_reap gap. Major under VERSIONING.md § 1.1 and § 3.3, version shared with FACTEXTRACTIONKIT_SPEC 8.0.0 (R-2), ruling S-196. The public Rust `MootAIFailure` (crate `fact_extraction_kit_providers`, re-exported at the crate root) is exhaustive, not `non_exhaustive`, and this change breaks Rust source that compiled against develop/1.1.x's 2.1.x line (INTERFACE 2.1.1) in two ways. On that line the enum had two variants, `Runtime` and `Extraction`, and derived `Eq`. It gains the variant `PreviousChildNotExited { process_id: u32, waited_seconds: f64 }`, so a `match` over it that lists every variant no longer compiles until it names the new variant or adds a wildcard arm. It no longer derives `Eq`, because the new `f64` field has none; it keeps `Debug`, `PartialEq` and `thiserror::Error`, so code that requires `Eq` on it (a trait bound, a type that derives `Eq` over it, a key in a hashed or ordered collection) no longer compiles until that requirement is dropped. A consumer of the Rust `MootAIFailure` must change its code before upgrading, which makes the bump MAJOR. The new variant carries the Display text the Swift `description` prints; `runtime_failure` maps it to `UnavailableBackend` and `into_extraction_error` to `Unavailable(text)`. Swift adds `public enum MootAIFailure` (`Error`, `Sendable`, `Equatable`, `CustomStringConvertible`) with `case previousChildNotExited(processID: Int32, waitedSeconds: TimeInterval)`; it is a new type, so no Swift consumer code changes. `MootAIChild`'s load and request paths throw it when a start finds a child in its kill phase still unreaped past its reap deadline; `MootAIBackend.classify` and `generate` map it to `RuntimeFailure.unavailableBackend`. The 5 s deadline bounds how long a start waits before it is refused; it does not bound the reap. The deadline is counted from the SIGKILL in Swift, which sends it as the kill phase begins (after up to 1 s for a pipe-ended death), and from the end of the kill phase's first look in Rust, which polls the child's exit before it signals, sends at most one SIGKILL and only after a poll that reads the child still running, and sends none after a poll error other than `ECHILD`; so a Rust child whose reap polls keep failing with such an error is never signalled, and its start is refused at the deadline all the same. An `ECHILD` poll on the child this process spawned (Rust only: Swift's poll is a Bool with no errno) ends the stop as an exit, with no signal. `waited_seconds` is the deadline's length, 5 s, in both ports. The refusal launches no child and leaves the stop pending, so every later start is refused the same way until the child's exit is confirmed, and the reap goes on in the background (Swift: a detached task; Rust: the stop's own thread, or, if the OS refuses that thread or it unwinds before confirming the exit, nonblocking polls by the child's idle watcher (where one is running) and the lifecycle calls, where a failed kill signal (not retried: the send result is ignored and no second SIGKILL goes out) or an error from a reap poll other than `ECHILD` is not an exit, and an error from a reap poll also withholds the SIGKILL until a later poll reads the child running; the fallback stop's reap deadline begins at its first kill-phase look, or at the first attempt when its handle is busy once the kill phase is due). A stop thread that unwinds before confirming the exit keeps its count raised and its child as a retained stop, and in Rust, a failed launch ends its spawned child through the same stop, killed at once (Swift's launch throws before any child exists). Rust teardown waits up to a fresh reap deadline of the same length as the graceful-exit period (5 s), counted from the end of its own first teardown look, not a retained stop's already-armed deadline, and not that stop's graceful period; this can grant one fresh teardown-period wait even after the original stop deadline has expired. Swift teardown waits up to its reap deadline. No signature depends on this. No other public name or signature changes.

### 7.1.2 -- 2026-10-28

Patch, version shared with FACTEXTRACTIONKIT_SPEC 7.1.2 (R-2), ruling S-191. The Rust mootai child's start waits for the previous child's graceful stop to end, as the Swift child's does, so in both ports no child starts before the previous one has exited and there is never a window with two children resident. The Rust memory samples (`MootAIHealth.resident_bytes`, `health`, `resident_bytes(owner)`, `MootAINuExtractClient::resident_bytes`) read None while a stop is pending, because no child runs then; Swift's `workerResidentBytes` still reads the stopping child's own bytes during a held stop. The 7.1.1 statement of a two-child window is withdrawn. No type, signature or public name change.

### 7.1.1 -- 2026-10-28

Patch, version shared with FACTEXTRACTIONKIT_SPEC 7.1.1 (R-2). The Rust mootai child's memory samples (`MootAIHealth.resident_bytes`, `health`, `resident_bytes(owner)`, `MootAINuExtractClient::resident_bytes`) read None while a graceful stop is pending, so the Rust child meets the sampling rule of ruling S-173: a sample reads the old child's bytes or none, never the replacement's. Swift's `workerResidentBytes` reads the stopping child's own bytes during a held stop. Rust reads none until every pending stop has finished, up to 5 s per overlapped restart. No type, signature or public name change.

### 7.1.0 -- 2026-10-27

Minor under VERSIONING.md § 3.3, version shared with FACTEXTRACTIONKIT_SPEC 7.1.0 (R-2). The memory samples of the mootai child (`MootAIHealth.residentBytes` / `resident_bytes`, `health`, `resident_bytes(owner)`, `MootAINuExtractClient::resident_bytes`, Swift `workerResidentBytes`) and the injected `observedMemory` closure of `NuExtractRuntimeBackendFactory` carry the sampling contract of ruling S-173: they return promptly and never await inference or the child's lifecycle. Where a read returns an optional byte count it may be None (nil in Swift) when the sample cannot be taken without waiting; the `RuntimeMemorySample` the closure returns is always present, and its byte counts are the optional part. The Swift actor meets the contract in full. The Rust child departs from it while a graceful stop overlaps the next start (§ Known gaps in FACTEXTRACTIONKIT_SPEC): a sample then can read the replacement child's bytes. `health()` waits for its answer; its resident bytes do not. No type, signature or public name change.

### 7.0.4 -- 2026-10-25

Patch under VERSIONING.md § 3.3, version shared with FACTEXTRACTIONKIT_SPEC 7.0.4 (R-2). Wording only: attributions to individuals in the changelog entries are replaced by the finding identifiers they cite; no API change.

### 7.0.3 -- 2026-10-24

Patch under VERSIONING.md § 3.3, version shared with FACTEXTRACTIONKIT_SPEC 7.0.3 (R-2). Version only; no API change.

### 7.0.2 -- 2026-10-24

Patch under VERSIONING.md § 3.3, version shared with FACTEXTRACTIONKIT_SPEC 7.0.2 (R-2). Version only; no API change.

### 7.0.1 -- 2026-10-24

Wording: the model lab is named by role, not repository name; no contract change.

### 7.0.0 -- 2026-10-22

Major under VERSIONING.md § 3.3, version shared with FACTEXTRACTIONKIT_SPEC 7.0.0 (R-2; R-223, R-174, R-201 item 3; R-225 limits the refusal to the ModernBERT family). `label_window` loses its `extract_text_features: bool` parameter: the public Rust signature is now `label_window(ids: Vec<u32>, label_count: usize, class_token_id: u32, text_token_id: u32) -> Result<GliclassWindow, RuntimeFailure>`. Both ports end a ModernBERT last label's span at the window's end and take the text features from position 0 (R-223 item 2). A ModernBERT `config.json` that sets `extract_text_features` true is refused as `RuntimeFailure::UnsupportedPackage` (SPEC § Shape); the multilingual encoders still require the flag true (R-225). MAJOR, because a public parameter is removed and a package that loaded before is refused. K-282 closes with this version.

### 6.0.1 -- 2026-10-22

Patch under VERSIONING.md § 3.3, version shared with FACTEXTRACTIONKIT_SPEC 6.0.1 (R-2). The SPEC labels its three last-span divergence notes `BUG K-282`; this interface changes no signature or behaviour.

### 6.0.0 -- 2026-10-21

Major under VERSIONING.md § 3.3, version shared with FACTEXTRACTIONKIT_SPEC 6.0.0 (R-174, option B). Adds the required `class_token_pooling` of a schema 2 GLiClass member manifest. Swift adds `GliclassClassTokenPooling` (`first`, `average`), `GliclassMemberManifest.classTokenPooling` and `GliclassRuntimeShape.classTokenPooling`, and the four-argument `GliclassRuntimeShape(labelCapacity:sequenceLength:temperature:classTokenPooling:)` initializer. The three-argument initializer is removed; `pinnedClassifier` explicitly takes `average`, retaining Swift's averaged pinned scores. Rust adds `gliclass_runtime::ClassTokenPooling` (`First`, `Average`), `class_token_pooling` on `GliclassRuntimeShape` and on `gliclass_member::GliclassMemberManifest`, and `gliclass_runtime::label_pool`. `PINNED_CLASSIFIER` takes `Average`; both ports use the explicit pinned mode, Swift reads no pooling field from `config.json`, and Rust keeps the pinned mode when `config.json` omits `class_token_pooling` and refuses a stated mode that differs. The multilingual encoders retain their `average` requirement. `GliclassRuntimeShape` gains a public field, so a struct literal of it names that field. MAJOR, because a schema 1 package that loaded before is now refused; the removed initializer is a public signature change as well. Same-version corrections, 2026-10-22, with no version change: `ClassTokenPooling`'s `Deserialize` is hand-written and accepts only the strings `first` and `average`, and `label_pool` states its precondition (each span has start < end <= length) and returns no error. A further same-version correction, 2026-10-22: the description and this entry no longer imply that Swift reads a pooling field from `config.json`; in Rust a `config.json` `class_token_pooling` of `null` counts as absent (FACTEXTRACTIONKIT_SPEC § Pooling).

### 5.0.2 -- 2026-10-21

Patch under VERSIONING.md § 3.3, version shared with FACTEXTRACTIONKIT_SPEC 5.0.2, with no signature change. The
finder factories type their own asset-validation failures as `assetMismatch`: the descriptor's file-coverage check
(including a missing asset), the GLiClass tokenizer, the Arctic standalone and member manifests, the Arctic template
library's bytes and digest, and the WordPiece vocabulary. The missing-asset clarification is scoped to finder-factory
validation: the shared Swift `CoreAIModelLoad` loader still fails a missing model file with `unavailableBackend` before
any rung. The manager's catch-all for thrown non-`RuntimeFailure` load errors is unchanged, including untyped errors
thrown by Core AI compilation or `loadFunction`; existing typed function failures and the native factory's no-classifier
refusal are unchanged. The public manifest and template-library loaders keep their own errors.

### 5.0.1 -- 2026-10-21

Patch under VERSIONING.md § 3.3, version shared with FACTEXTRACTIONKIT_SPEC 5.0.1, which corrects the integration
wording: no manifest forwards to the retired Rust `inline` feature; AriaMcpKit's `tiny_v1_5` caller must drop
the removed executable argument to match the four-argument constructor. No API or behaviour change; the 5.0.0
retirement history and R-169 typed-failure contract remain.

### 5.0.0 -- 2026-10-21

Major under VERSIONING.md § 3.3: removes public names. The parent-side classifier worker host is retired (R-158's
FactExtractionKit share): Swift `CoreAIClassifierWorker` and `CoreAIClassifierWorkerBackend`; the worker-process Tiny
initializer `CoreAINuExtractFactExtractor.init(workerExecutableURL:workerArgumentsPrefix:...)`, with
`CoreAINuExtractWorkerProcess`, `WorkerLifecycle` and the replaced-binary launch check that guarded it; the orphan
`CoreAIRunningImage` and `cancelCurrentRequest`; the Rust `NuExtractWorkerConfig.executable_path` field and the
executable parameter of `NuExtractWorkerConfig::tiny_v1_5`, now `tiny_v1_5(gguf_path: impl Into<PathBuf>,
tokenizer_path: impl Into<PathBuf>, model_version: impl Into<String>, prefill_tokens: usize) -> Self` with no
compatibility bridge; and the empty Rust `inline` feature. The mootai child is the only product host. Retained: the
internal `CoreAIClassifierWorkerLoop`, `CoreAIHostedClassifier`, the `FactJudgeBackendRegistry` extension,
`CoreAINuExtractInlineFactExtractor`, `workerArguments`, and every mootai child signature. The Known-gaps row for the
worker seam's port difference is removed as resolved by the retirement. Version shared with FACTEXTRACTIONKIT_SPEC 5.0.0.

### 4.0.0 -- 2026-10-20

Major under VERSIONING.md § 3.3, version shared with FACTEXTRACTIONKIT_SPEC 4.0.0 (R-169, feature modelruntime-load-failure).
No signature changes. A failed load through the model manager now throws the factory's own `RuntimeFailure` (a missing
asset is `unavailableBackend` from the factory, a `PostLoadAssetMismatch` or changed file is `assetMismatch`); only a Swift
untyped load error is `unavailableBackend`. A consumer that matched `unavailableBackend` for "the load failed" must match
the typed cases.

### 3.0.1 -- 2026-10-20

Patch, no API change; version shared with FACTEXTRACTIONKIT_SPEC 3.0.1, which corrects the `--no-restart` daemon
statement (K-147).

### 3.0.0 -- 2026-10-20

Major under VERSIONING.md § 3.3: removes public surfaces; version shared with FACTEXTRACTIONKIT_SPEC 3.0.0.
Swift removes `CoreAINuExtractWorkerServer`, `CoreAIClassifierWorkerServer` and `CoreAIClassifierWorker.subcommand`
(`coreai-classifier-worker`). The Tiny worker-process initializer stays for AriaMcpKit's live proof, but
`workerArgumentsPrefix` is required (no `coreai-nuextract-worker` default); `CoreAIClassifierWorker` likewise
requires `argumentsPrefix`. Both worker loops stay, and `CoreAINuExtractInlineFactExtractor` is the Swift Tiny
engine inside the mootai child.

Rust removes `worker_command::run_from_args`, `NuExtractRuntimeBackendFactory::load`, `NuExtractInline`,
`NuExtractBackend`, `NuExtractWorkerClient`, `NuExtractWorkerConfig::validate`, the runtime host's worker arm and
all `inline`-gated code. `load_in`, `CandleNuExtract`, `mootai_wire::{load_engine,tiny_answer}`,
`worker_command::{parse_arguments,check_arguments}`, `serve_classifier` and `NuExtractWorkerConfig::tiny_v1_5`
stay. § Rust provider features documents the empty `inline` feature, retained only for the out-of-zone dependent
feature and read by no `cfg`.
The Tiny shaped-frame budget and missing-engine-file tests are rehomed onto the mootai host.

Restates the retired `moot-nuextract-worker` binary, compile-time inline host and
`MOOTX01_FACT_EXTRACTOR_INLINE` product paths. The product constructs the mootai child in both ports;
`MootAIProgram.MootAICommand` replaces the `MootCoreAIWorker` target citation. Public snippets, load counting and
host-lifetime notes now describe the retained APIs and the shared child. The `validate_installed_package`
no-worker-argument note names 2.1.1, the changelog version that recorded it; the Swift validation signature also
matches the product. Past changelog entries are unchanged.
§ Known gaps lists the retained Swift worker initializer versus Rust's mootai-only runtime API port difference.

### 2.1.1 -- 2026-10-19

Patch: text only, no API change. The Rust AriaMcpKit mootai wire-in routes the Tiny through the mootai child and
removed the worker argument of `process_model_runtime::validate_installed_package`; four places still described the earlier
surface. § Rust (the `classifier_worker` comment) and § Classifier worker now say the Rust product routes the Tiny through the child
(a non-Tiny package loads in process, the Tiny is unavailable, with no child); § The mootai child says the Rust product constructs the
child and the Swift product constructs none yet; the `process_model_runtime` note lists `validate_installed_package(kind, directory,
selector, receipt_bypass)` and the `observer` and `jev` arguments of the two selected-extractor functions. This document's version is
ahead of FACTEXTRACTIONKIT_SPEC 2.1.0 by this patch; the SPEC still carries the same earlier wording at § Classifier worker (line 884),
the mootai-child seam notes (:1200) and § Known gaps (:2280, :2326); the correction is pending.

### 2.1.0 -- 2026-10-19

Minor because the judge registry gains public accessors and no name is removed. Swift `FactJudgeBackendRegistry.judgeTemplateSHA256(for:)` and Rust `FactJudgeBackendRegistry::judge_template_sha256(descriptor)` return the template digest of the judge registered under the descriptor's package id, or nil when none is. Rust `register` keeps the package's `template_sha256` beside its loader (its signature is unchanged), so a child judge load can be sent after activation drops the package. Swift already kept the whole package and reads the digest from it.

Version shared with FACTEXTRACTIONKIT_SPEC 2.1.0.

### 2.0.0 -- 2026-10-19

Major because documented public names were removed (VERSIONING.md: removes or redefines an existing requirement): `NuExtractInline::load`, `worker_command::load_engine` and `worker_command::answer`, the public `MootAIChildLimits` fields (both ports), and the kit's `moot-nuextract-worker` binary.

Version shared with FACTEXTRACTIONKIT_SPEC 2.0.0. API changes: Rust `worker_command::load_engine` and
`worker_command::answer` moved to `mootai_wire` (`load_engine`; `answer` is now `tiny_answer`), so `worker_command` keeps
`run_from_args` and `check_arguments`; Swift `MootAIChildLimits` fields are `let`, set at construction only; Rust `MootAIChildLimits` fields are private, read through `idle()`, `maximum_requests()` and `load_timeout()`. Behaviour:
`backend_loader` admits a judge descriptor from its own package (`admit_judge`); `NuExtractRuntimeBackend.generate` maps
`unavailable` to `unavailableBackend`.

### 1.47.3 -- 2026-10-17

Version shared with FACTEXTRACTIONKIT_SPEC 1.47.3 (a lab commit pin dropped from the prompt reference). No API
change.

### 1.47.2 -- 2026-10-17

Version shared with FACTEXTRACTIONKIT_SPEC 1.47.2 (the conformance template library is 40 templates, with
`pattern`). No API change.

### 1.47.1 -- 2026-10-16

Version shared with FACTEXTRACTIONKIT_SPEC 1.47.1 (no resend after a protocol fault, stated as contract). No API
change.

### 1.47.0 -- 2026-10-14

The mootai child, API surface of FACTEXTRACTIONKIT_SPEC § The mootai child: Swift `MootAIChild`, `MootAIBackend`,
`MootAIHosting`, `MootAIChildLimits`, `MootAIHealth`, `CoreAINuExtractFactExtractor.init(child:...)`; Rust `mootai_child::MootAIChild`, `MootAINuExtractClient`,
`NuExtractRuntimeBackendFactory::load_in`, `MootAIDeathReport`. The product does not construct the child yet; the
worker clients stay the product's hosts. the wire decode of `FactExtractionError` (`from_wire`; Swift internal) maps the codes `waiting`
and `modelOff` to `unavailable`. `RuntimeLoadCounting` over the mootai child reports its launches. The classifier
worker comment states mootai answers the classifier operations. Version shared with the specification. No behaviour
removed. Amended in place while unmerged: the worker surface the child is started and driven with is listed (Swift
`CoreAINuExtractWorkerConfiguration.workerArguments`, `CoreAINuExtractFactExtractor.loadGeneration`, `unload`,
`workerResidentBytes`; Rust `nuextract_config::NuExtractWorkerConfig::worker_arguments`, `WorkerRequest::empty`,
`protocol::FrameFault`, `read_frame_or_fault`); the limits' settings sentence corrected (no product setting supplies
them yet); the load timeout's scope corrected to loads and unloads.

### 1.46.0 -- 2026-10-14

The contract states one behaviour for both ports; each port difference moved to the new § Known gaps as a code
defect. § Canonical payload and dispositions: one Tiny adapter ID for both ports. § Tiny shape groups: the
combined-request-first rule is the contract again for both ports. Two port differences added as gaps: the
missing-relation outcome and `"engine": null`. Version brought to the kit's one number, shared
with the specification: 1.43.0 to 1.46.0 (the next version after the specification's 1.45.0). No behaviour removed.

### 1.43.0 -- 2026-10-14

§ Canonical payload and dispositions, § NuExtract 2 grouped native requests, § Tiny shape groups: the Tiny adapter
IDs are stated per port as the code advertises them; § Tiny shape groups states each port's behaviour (they differ);
the NuExtract 2 text stays and says the code refuses that engine.
New § Further public surface lists the public types the other sections used without listing: core value enums,
`FactSourceChunker` / `fact_source_chunks`, `FactGroundingRejection`, `FactSearchProjection`, the qualification
enums, `FactTemplateFields`, the `FactExtractionError` wire code, and the provider factories and helpers of both
ports. Documents corrected to the code; no code change.

### 1.42.1 -- 2026-10-13

Changelog wording: process references removed. No contract change.

### 1.42.0 -- 2026-10-13
`MootAIWire.benchExtraction` / `mootai_wire::bench_extraction`: the Tiny extractor's bench
workload over ModelRuntimeKit's `ModelBench`; `benchPromptTokens` / `BENCH_PROMPT_TOKENS` (2,048).

### 1.41.0 -- 2026-10-13
mootai's host moves to ModelRuntimeKit's
`ModelHost`: `MootAIConfiguration` and `MootAIServer` are removed. New `MootAIWire` (Swift) / `mootai_wire` (Rust),
the protocol-6 translation over the host. The Swift envelope (`CoreAINuExtractWorkerProtocol`, `Request`, `Response`,
`read`, `write`, `version`) is public. The `slots` / `loadState` / `textKind` payloads are ModelRuntimeKit's
`ChipSlotCount`, `ModelLoadStatus` and `HostedTextKind` in both ports; the JSON is unchanged. Rust
`worker_command::load_engine` and `answer`, and `WorkerResponse::empty`, are public.

### 1.40.0 -- 2026-10-13
Worker protocol 6 (§ Classifier worker): `PROTOCOL_VERSION` 6; `WorkerRequest` gains
`encode`, `score`, `health` and `is_model_operation`; `WorkerResponse` gains `encoding`, `scoring`, `slots`,
`load_state`; new `TextKind`, `EncodeRequest`, `EncodeOutput`, `ScoreRequest`, `ScoreOutput`, `HealthRequest`,
`ChipSlots`, `LoadState`, `ModelLoadState`. Swift's internal twins match, on one shared fixture.
`FactComputeLadder.load(stoppingAtEngineRefusal:)` and `FactEngineRefusal`: `CoreAIModelLoad` stops at an engine
refusal when the process's rule is wait (CorpusKit `ModelProcessPolicy`).

### 1.39.0 -- 2026-10-13
Every model has a GPU fallback, both ports. New
§ Compute ladder: `FactComputeUnit`, `FactModelPlacement`, `FactModelPlacements`, `FactComputeLadder` /
`load_on_ladder`, Rust `candle_ladder`; `CoreAIHostedClassifier.llmlinguaBackend`; the factories' `computeUnit`
is a `FactComputeUnit`; `GliclassRuntimeBackendFactory` walks the ladder by default. Worker responses carry
`placements`; `serve_classifier` takes the record. The Tiny's preferred unit: `--extractor-unit`,
`preferredUnit` / `preferred_unit`, the estate row `fact_extraction.extractor_unit` (`FactChainSettings.
extractor_unit`, `FactChainPreferences.extractorUnit()` / `extractor_unit()`). `RuntimeFailure.engineRefused` and
its wire name are retired; the 1.31.0 guard wording no longer describes the fact chain.

### 1.38.0 -- 2026-10-12
W-R1 amended, both ports. `FactReceiptBypass` (`on`, `off`)
and its `admissionLine` / `admission_line`, the one line logged per finder member admitted without a receipt. The
member descriptors, the finder activation and install validation take the switch (`receiptBypass` / `receipt_bypass`);
`FactChainSettings.receipt_bypass` and `FactChainPreferences.receiptBypass()` / `receipt_bypass()` read the estate row
`fact_extraction.receipt_bypass`, refused as `fact_extraction.receipt_bypass must be on or off`. Behaviour:
FACTEXTRACTIONKIT_SPEC 1.41.0 § Measured-peak receipts of finder members and judges, *Receipt bypass*.

### 1.37.1 -- 2026-10-12
The lab citations name the lab's new layout: the model lab repository and its runs data folder were renamed,
with the scripts in job packages (the lab's run-plan file, in the model lab's runs folder).
Lab commit hashes are unchanged. Wording only.

### 1.37.0 -- 2026-10-07
Both ports. `FactLevelRule.tB` / `t_b` may be empty: the
rule is "A alone" and must have `bA == tA`; `FactLevelMap.init(data:)` / `parse` and `FactRouterGroup.applying` accept
it and refuse an empty `tB` with `bA < tA`. `FactRouterConfig.init(data:thresholdMode:)` / `parse` refuse a template
listed in two groups ("invalid finder router"), so `FactLevelMap.validate` and the resolution read one group per kind.
No signature changes.

### 1.36.0 -- 2026-10-07
Both ports. `FactQualityLevel` / `FACT_QUALITY_LEVELS`, `FactLevelRule`,
`FactLevelMap` (the package's `level-map.json`), `FactLevelResolution`; `FactRouterGroup.levelRules` / `level_rules` and
`applying(levelRules:)` / `applying`; `FactFinderPackage` gains `levelMap`, `qualityLevels`, `defaultQualityLevels`,
`applyingQualityLevels` / `with_quality_levels`, the quality level report and identity, `levelMap(directory:pinned:router:)`
/ `level_map` and the file name. The package load signatures shown now carry the threshold mode they already took.

### 1.35.1 -- 2026-10-07
`FactSourceAccess.vaultClass` / `vault_class`: the host sets it
when LocusKit operational bit 30 is set or the source drawer matches LocusKit's vault-import rule. No signature change.

### 1.35.0 -- 2026-10-07
Both ports. `FactSourceAccess.lockedZone` / `locked_zone` is renamed
`vaultClass` / `vault_class` (the initializer label too). The host fills it from LocusKit operational bit 30, the
vault-class mark; bit 18 is the reserved locked zone and is not read. Source-breaking for callers that name the
field; the gate's rule and `localOnly` / `LOCAL_ONLY` are unchanged.

### 1.34.1 -- 2026-10-06
`FactSourceAccess.lockedZone` is the vault-class flag, which vault import
now writes (FACTEXTRACTIONKIT_SPEC 1.36.0). Wording only; the contract is unchanged.

### 1.34.0 -- 2026-10-06
Rust `JevDeadlineStream`; Swift `JevFactJudge.init(local:keySource:...)`
takes the host's clock with no default, and the fixed-key initializer is for tests.

### 1.33.0 -- 2026-10-06
Both ports. `FactSourceAccess.provenanceSensitivity` /
`provenance_sensitivity`; `JevFactJudge` takes a key source (Swift keeps a fixed-key initializer) and a clock, with
the pause constant; Rust `JevKeySource`, `JevClock`, `jev_fixed_key`, `jev_wall_clock`, `JEV_PAUSE_MILLIS`,
`JEV_TOTAL_TIMEOUT`, `JevJudgeFailure::pauses_jev` / `rejects_key`, and `JevJudgeSetup.key_source` / `clock`;
`JevKey` mirrors redacted.

### 1.32.0 -- 2026-10-06
Both ports. `FactJudge.judge` takes the source's `FactSourceAccess` and
returns a `FactJudgment`; `FactJudgeSource`; `ShapedFactRequest.sourceAccess`; `ShapedFactCandidate.judgeSource`;
`SelectedTinyFactExtractor.replacingJudge` / `replacing_judge` and the Rust `judge()` accessor; the
`below_jev_cut` reason. New § Jev judge: `JevFactJudge`, its key, transport, request, cuts and failures. The
confidence floor keeps a Jev-decided candidate.

### 1.31.0 -- 2026-10-05
The kit's Core AI loads run under CorpusKitProviders' `CoreAIEngineGuard`
(CORPUSKIT_INTERFACE § The Neural Engine rule); a refused compile is `RuntimeFailure.engineRefused`,
which the classifier wire carries by name (Swift `runtimeFailureName`, Rust `runtime_failure_name`).
`CoreAICompiledCache` now lives in CorpusKitProviders; the app keeps `entryNames(descriptor:)`.

### 1.30.0 -- 2026-10-04
Worker protocol 5: Swift (internal) and Rust `GenerateRequest`, `GenerationOutput`,
`WorkerRequest.generate`, `WorkerResponse.generation` and `WorkerResponse::generation`, exported from the Rust crate;
`CoreAIClassifierWorkerBackend.generate` serves LLMLingua. `CoreAIClassifierWorker.init(... onChildDeath:)`.
`CoreAIHostedClassifier.hosts` also takes the standalone Arctic selector, every GLiClass package and LLMLingua fp16.
`CoreAINuExtractInlineFactExtractor.init(configuration:aroundLoad:)`. A worker launch refuses a replaced binary.
Behaviour: FACTEXTRACTIONKIT_SPEC § Classifier worker.

### 1.29.1 -- 2026-10-04

- `CoreAIClassifierWorker.init`'s clock seam is `uptime` (seconds of system uptime), not `now: Date`.
- Rust `WorkerRequest::tiny_refusal` also refuses another protocol version and a shaped prompt with a zero bound,
  in Swift's words.

### 1.29.0 -- 2026-10-04

- Classifier worker:
  - Swift `CoreAIHostedClassifier` (`hosts`, `modelLocations`, `backend`). `hosts` moves there from
    `CoreAIClassifierWorkerServer`.
  - `CoreAIClassifierWorker` breaker and load-watchdog constants and init seams. `childLaunches()` is now internal
    (tests and diagnostics only).
  - `FactJudgeBackendRegistry.backend(for:)` is removed: every judge backend is built by
    `CoreAIHostedClassifier.backend` from `package(for:)`.
- Rust:
  - `ShapedPromptRequest` gains `maximum_chunks` and `maximum_facts`.
  - `NuExtractWorkerClient::generate_raw` takes the `FactWorkBudget`, and the new `shaped_request` builds the frame.
  - `RUNTIME_FAILURE_NAMES` is removed in favour of the exhaustive `runtime_failure_name` and `runtime_failure_named`.
  - The serving loop is marked conformance-only.

### 1.28.0 -- 2026-10-04

- Classifier worker: Swift `CoreAIClassifierWorker`, `CoreAIClassifierWorkerBackend`,
  `CoreAIClassifierWorkerServer`, `CoreAIClassifierWorkerCommand`, `FactJudgeBackendRegistry.package(for:)`; Rust
  worker protocol 4 types (`ClassifierLoad`, `ClassifierRequest`, `ClassifierLabel`, `ClassifierUnload`,
  `ClassifierOutput`, `ClassifierScore`, the `RuntimeFailure` wire names, `WorkerRequest::tiny_refusal`) and the
  `classifier_worker` serving loop. Rust `WorkerResponse` omits an absent `result` or `error` instead of writing null.

### 1.27.1 -- 2026-10-03

- `url(beside:)` / `path_beside` return nil / `None` for a relative path or one with a `.` or `..` component as well.

### 1.27.0 -- 2026-10-03

- `ModelPackageReceipt.url(beside:)` / `path_beside`: the receipt location of the GLiClass classifier,
  LLMLingua-2 and the standalone Arctic selector, beside the backend's model asset (FACTEXTRACTIONKIT_SPEC § Measured-peak
  receipts beside a model asset).

### 1.26.1 -- 2026-10-03

- The shared well-formed check refuses zero written with an exponent.

### 1.26.0 -- 2026-10-03

- `numberBounds.exponentCharacters` / `JSON_NUMBER_EXPONENT_CHARACTERS`; a literal with an
  exponent carries at most 17 digit characters.

### 1.25.0 -- 2026-10-03

- `FactJSONKeys.numberBounds`, `JSON_NUMBER_DIGITS`, `JSON_NUMBER_LENGTH`, `JSON_NUMBER_EXPONENT`; the shared
  well-formed check refuses number literals outside them in both ports.

### 1.24.1 -- 2026-10-03

- `FactJSONKeys.wellFormed` / `json_is_well_formed` include a strict parse; the
  selector architecture read (`SelectorTemplatePackage.architecture` / `selector_package_architecture`) refuses a
  repeated key with "selector manifest repeats a key" and a parse failure with "selector manifest is not JSON" in
  both ports.

### 1.24.0 -- 2026-10-03

- `FactFinderPackage` load, `FactRouterConfig` parse and `FactJudgePackage` load call
  the shared well-formed check first (the judge load through `FactJudgeDefaults`). Minor bump for the public
  well-formed API added in 1.23.1.

### 1.23.1 -- 2026-10-03

- The well-formed check moves into FactExtractionKit beside the repeat scanner
  (`FactJSONKeys.wellFormed` / `maximumNesting`, Rust `json_is_well_formed` / `JSON_MAXIMUM_NESTING`), replacing the
  activation's `ArcticSelectorConfiguration.wellFormed` and AriaMcpKit's `config_is_well_formed`; `FactJudgeDefaults`
  and status's selector-manifest read call it. `with_judge` shows its `default_cut` argument.

### 1.23.0 -- 2026-10-03

- `FactJudgeDefaults` (both ports), `FactJudgePackage.defaults`, the `FactExtractor` member
  `defaultConfidenceFloor` / `default_confidence_floor`, `SelectedTinyFactExtractor`'s `defaultConfidenceFloor`
  argument / `with_judge(judge, default_cut)`; `FactJudgeSwitch` moves into FactExtractionKit; `FactSettingSource`
  replaces `FactRouterThresholdModeSource`. Activation: `ArcticSelectorConfiguration.JudgeState` / `judgeState`,
  `provider`, `wellFormed`; Rust `FactChainSettings` carries `judge_switch`, `judge_source` and `judge_default_cut`
  in place of `judge_setting`; `config_is_well_formed`, `CONFIG_MAXIMUM_NESTING`, `fact_selector_package`.

### 1.22.1 -- 2026-10-03

- `read_fact_config` (Rust AriaMcpKit), the one `config.json` reader of activation and status,
  refusing a repeated key as Swift's `ArcticSelectorConfiguration` does; the shared refusal texts list grows by three.

### 1.22.0 -- 2026-10-03

- `FactRouterCurves`, `FactSettingSource`; `FactRouterGroup.curves` (optional) replaces
  `curveTables`/`k`/`kFloor` (`curve_tables`/`k`/`k_floor`); `FactRouterConfig` takes the threshold-mode setting and
  carries `modeSource`/`mode_source` and `packageMode`/`package_mode`; `FactFinderPackage` load takes the setting. The
  activation's stage switches: `FactJudgeSwitch`, `FactChainSwitches.statusLines` (Swift), `FactChainSettings`,
  `fact_chain_settings`, `fact_chain_status_lines` (Rust AriaMcpKit, replacing the private `fact_packages`), and the
  `threshold_mode` argument of `tiny_extractor_selected` / `native_package_extractor_selected`.

### 1.21.1 -- 2026-10-03

- The `ungrounded` row names the value-edge case of the glue rule.

### 1.21.0 -- 2026-10-03

- The parser reason `control_in_evidence`, and the glue rule in `ungrounded` (FACTEXTRACTIONKIT_SPEC § Grounding;
  Adversarial cases 8-10).

### 1.20.1 -- 2026-10-03

- `CoreAINuExtractFactExtractor.exchangeTimeout` returns `TimeInterval` (seconds, fractional), as Rust's
  `exchange_timeout` returns a `Duration`; the deadline text under `RuntimeFactExtractor`.

### 1.20.0 — 2026-10-03

- `FactExtractionObserver`, `FactExtractionObservation`, `FactRouteExplanation`, `FactRouteGroupDetail`,
  `FactParsedRow`, `FactExtractionStage` (both ports); `SelectedTinyFactExtractor(observer:)` / Rust `with_observer`;
  `FactTemplateSelector.routeExplained` / `route_explained`, provided.
- Rust `ShapedFactExtractor::prefetch(requests, cancellation)` takes the batch's `FactBatchCancellation`; the selected
  extractor stops before the next request's stage once it is cancelled.
- `CoreAINuExtractFactExtractor.exchangeTimeout(deadline:fallback:now:)` (internal) and Rust
  `NuExtractWorkerClient::exchange_timeout`, `EXCHANGE_GRACE` (10 s): a shaped exchange's watchdog follows the request
  deadline, which `RuntimeFactExtractor.generatePrompt` / `generate_prompt` now pass down.

### 1.19.2 — 2026-10-02

- A Tiny request whose work budget states no deadline gets 60 s plus 100 ms per output token the package allows
  (`RuntimeFactExtractor.defaultDeadlineSeconds(outputLimit:)` / `RuntimeFactExtractor::default_deadline_millis`; 162.4 s
  at the 1,024-token cap), both ports. A runaway generation to the cap took 68 s on the Core AI Tiny, past the flat
  60 s, and failed its whole source on the deadline instead of being that entry's incomplete output.

### 1.19.1 — 2026-10-02

- `FactRouterID` / `is_router_id` (the id rule) and `FactJSONKeys.hasDuplicate` / `json_has_duplicate_keys` (the
  repeated-key refusal) are public; `FactFinderRouter.bin` / `route_bin` return none for a template outside the
  group.

### 1.19.0 — 2026-10-02

- Selector and finder router (contract C4 v3, C16 v3): `FactTemplateSelector` routes a record pass by
  pass (`findPasses`, `findPass`, `route`, `find(spans:)`; `FactSelectorPass`, `FactRoutedFinding`,
  `FactSpanListSelector`); `FactSignalQuant` / `signal_byte`, `FactRouterConfig`, `FactRouterGroup`,
  `FactFinderRouter` / `route_record`, `record_bytes`. Removed: `FactFinderGate`, `FactFinderList.entries` / `merged`,
  `finder_entries`, `merged_findings`, `FactFinderMember.pair` / `runtimes`.
- Finder router package: `kgf-finders-v2` (`FactFinderPackage` with seeds, variants, the router config and `members`);
  `findersV1Refusal` / `FINDERS_V1_REFUSAL`; `RuntimeFactFinders` descriptors keyed by seed directory name.

### 1.18.0 — 2026-10-02

- `VerifiedFactJudge` and Rust `FactJudgeLoader::load` verify a Bonsai judge's files before its model loads, on
  every load; Swift `freshJudge()` also verifies the files the judge reads when it is built, before building it; the
  refusal reads "judge package files changed before the model loaded".

### 1.17.0 — 2026-10-02

- `ModelPackageReceipt` (both ports): the measured peak a finder member or a judge is charged.
- The judge runtime: Swift `FactJudgeRuntime`, `RuntimeFactJudge`, `FactJudgeRuntimeBackend`,
  `FactJudgeBackendRegistry`; Rust `fact_judge_runtime`. `FactJudgePackage` gains `directory`, `filesSHA256` /
  `files_sha256` and a fresh judge (`freshJudge()`, `FactJudgeLoader`).
- `ShapedFactExtractor.prefetch` / `endPrefetch` (Rust `prefetch` / `end_prefetch`), default no-ops.
- `FactJudge.releaseModel()` (Rust `release_model`), default no-op; the selected extractor calls it when a prefetch ends.
- A judge's `unavailable` is passed on by `SelectedTinyFactExtractor` instead of failing the source.
- Rust `FactJudgePackage::load` loads no model; a Bonsai judge's model loads on its first call, a failed load kept.

### 1.16.0 — 2026-10-02

- `NuExtractExportReceipt.trainingID` / `training_id`.
- `RuntimeLoadCounting`, `VerifiedFactJudge`, `NuExtractWorkerClient::launches`, `nuextract_qwen2::NuExtractQwen2`.
- `JUDGE_MANIFEST_SCHEMA_VERSION` is `i64`.

### 1.15.3 — 2026-10-02

- The Bonsai judge constructors' `max_tokens` range refusal is stated for both ports.

### 1.15.2 — 2026-10-02

- Both Bonsai judges take the package's `max_tokens` (Swift `maxTokens:` init argument, Rust `load(..., max_tokens)`);
  `lengthRefusal` / `length_refusal` added; `maximumLoRAPromptTokens` / `BONSAI_LORA_MAX_PROMPT_TOKENS` removed;
  `CoreAIBonsaiLoRAJudge.ids` no longer throws.

### 1.15.1 — 2026-10-02

- Rust `FactJudgePackage::load` reports a Bonsai model that does not load as `InvalidRequest`, as the Swift init
  throws it.

### 1.15.0 — 2026-10-02

- Bonsai judges: Swift `BonsaiJudgeText`, `CoreAIBonsaiHeadsJudge`, `CoreAIBonsaiLoRAJudge`; Rust
  `bonsai_judge_text`, `bonsai_judge` (`CandleBonsaiHeadsJudge`, `CandleBonsaiLoRAJudge`, the id helpers).
- `FactJudgePackage` gains `runtime` and the architecture and runtime constants in both ports; the manifest gains
  `runtime` and `files` (specification "Judge stage").
- Rust `CandleArcticSelector::input_ids`, for the Arctic member export parity test.

### 1.14.0 — 2026-10-02

- The Core AI Tiny asset may carry a third function, `extend_b`; `CoreAINuExtractEngine` feeds a reused prompt's rest
  through it and gains the internal `extendsThroughExtendB: Bool = true` init parameter. Rust unchanged.
- The asset function table: all inputs Int32, `logits [1, vocab]`; an `extend_b` with other logits is refused.

### 1.13.0 — 2026-10-02

- `CoreAIRuntimeClassifierFactory` and `CoreAIArcticSelectorFactory` gain `computeUnit: ComputeUnitKind? = nil`; the
  finder members load the fp16 engine graphs.

### 1.12.0 — 2026-10-02

- Added `RuntimeArcticFactSelector.spanRuleVersion` and Rust `arctic_selector::SPAN_RULE_VERSION`
  (`arctic-span-split-v2`); both selected-Tiny recipes carry it.
- `splitSource` / `split_source` take the longest fitting prefix; the over-budget span error is gone (a boundary over
  budget is skipped). The shared vector is `arctic_span_split_v2.json`.

### 1.11.0 — 2026-10-01

- Added `NuExtractExportReceipt` (both ports) and the fixed prefill shape refusal; removed
  `CoreAINuExtractInlineFactExtractor.unload()`; the Tiny descriptor carries the receipt, its measured peak and its
  precision (`q4` accepted).
- The prefill shape is a parameter of the engines, the worker configurations and both worker children
  (`--prefill-tokens`); activation verifies the receipt at load.

### 1.10.0 — 2026-10-01

Combines the entries of two development lines (one to 1.9.0, the other to 1.1.1). The two lines numbered some versions independently, so a version number can appear twice below.

### 1.9.0 — 2026-09-30

Contract 2.0.0 C17: `FactJudge.judge` returns a confidence;
`FactJudgment`, `FactJudgePackage.threshold`, `StubFactJudge.threshold`, the
`threshold` initializer arguments and the `judge_discard` reason are removed;
`FactJudgePackage.schemaVersion` / `JUDGE_MANIFEST_SCHEMA_VERSION` (2) added.
`FactTemplatePayload.confidence` / `finderConfidence` (`finder_confidence`)
added; Rust `FactTemplatePayload` and `CanonicalFactValue` drop `Eq`.
`SelectedFactResult` and `extractSelected` / `extract_selected` removed. New
`FactConfidenceFloor` / `fact_confidence_floor`. A whitespace-only row is
"nothing here".

### 1.8.0 — 2026-09-30

Per-entry extractor (contract 2.0.0 C5 v2):
- `SelectedTinyFactExtractor.render` / `render` take one `selection` and render the text-first prompt. The selection-list, `conversationDate` and `speaker` parameters are removed.
- One generation per list entry: the merged call, the adaptive split and the `alias_collision` subdivision are removed.
- Reasons: `ungrounded` and `missing_required` replace `ungrounded_or_missing_field`; `invalid_birthday_precision` replaces `invalid_variant_precision`; `incomplete_output` and `wrong_key` replace the source-failing `incomplete JSON` and `wrong selected template keys` errors.
- Whole-word grounding.
- `CoreAINuExtractEngine` prefix reuse (`reusesPrefix`).
- The Core AI engine reports a stop token before the JSON closes as `needsSubdivision`, as candle does. Swift `RuntimeFactExtractor.generatePrompt` reports an undecodable raw-output envelope as `malformedResponse`, as Rust does.

### 1.7.0 — 2026-09-30

Two finders (contract 2.0.0 C4 v2, C16). Added `FactTemplateFinding`,
`FactFinderMember`, `FactFinderGate`, `FactFinderList` / `finder_entries`,
`merged_findings`, `ordered_findings`; `FactTemplateSelector.find` replaces
`score`. Removed `FactTemplateSelectorScores` and `selected`, the selector
policy members (`selectionThreshold`, `selectionTopK` and their Rust twins),
`GliclassSelectorManifest`, `RuntimeGliclassFactSelector`,
`GliclassFactSelector` and the `gliclass_selector` module. Added the
`kgf-finders-v1` package (`FactFinderPackage`, `RuntimeFactFinders` /
`FactFinderSelector`), the member manifests (`GliclassMemberManifest`,
`ArcticMemberManifest`, each with `fileName`), `selector_package`, `ArcticSelectorManifest.findings`
/ `arctic_findings`, `CandleArcticSelector::load_member` and `findings`,
`SelectedFactResult` and `extractSelected` / `extract_selected`. The GLiClass
runtime reads its shape from `member_manifest.json`. Rust
`FactTemplateDefinition.schema_version` and `FactTemplateLibrary::SCHEMA_VERSION`
are `i64`, and integer template and finder-manifest fields accept an integral
float, as Swift (`integral_i64`, `integral_usize`).

### 1.6.0 — 2026-09-30

Template library v4 (contract 2.0.0 C1, C1b, C15 v2): `FactTemplateShape`;
`FactTemplateDefinition.shape`, `fixed`, `extras`, `slotMap` / `slot_map` and
`convertedFields` / `converted_fields`; `FactTemplateLibrary.schemaVersion` /
`SCHEMA_VERSION` (2); the schema-version and shape cases of
`FactTemplateLibraryError`. schema_version 1 libraries no longer load. Render
omits fixed fields and parse sets them; the birthday precision check reads
`value`.

### 1.5.0 — 2026-09-30

Added the judge stage: `FactJudgeCandidate`, `FactJudgment`, `FactJudge`,
the `judge` parameter of `SelectedTinyFactExtractor` / `with_judge`,
`FactJudgePackage` and `StubFactJudge` in both ports.

### 1.4.0 — 2026-09-29

Template projection (CONTRACT C15): `FactTemplateProjectionRule` and
`FactTemplateDefinition.projection`, the four projection cases of
`FactTemplateLibraryError`, and the library parameter on
`FactTemplateProjection.project` / `canonical` / `validate` and
`template_projection` / `template_canonical` / `validate_template_candidate`
(`canonical` / `template_canonical` now return an optional). Added
`SelectorTemplatePackage.installedLibrary` / `installed_template_library`.

### 1.3.0 — 2026-09-29

Added the GLiClass template selector (`GliclassSelectorManifest`,
`RuntimeGliclassFactSelector` / `GliclassFactSelector`, `SelectorTemplatePackage`)
and the GLiClass runtime surface (`GliclassRuntimeShape`, `GliclassWindow`,
`GliclassWindowScorer`, `GliclassPromptEncoder`, `GliclassPrompt`,
`GliclassRuntimeBackend`, and the Rust `gliclass_runtime` functions), and
`FactTemplateLibrary.withoutVariants` / `without_variants` for the selector's
selection library. Added
`topK` / `top_k` to `FactTemplateSelectorScores.selected`,
`selectionThreshold` / `selectionTopK` to `FactTemplateSelector`, and optional
`threshold` / `top_k` to the Arctic manifest.

### 1.2.0 — 2026-09-29

Added `RuntimeArcticFactSelector.splitSource(text:maximumContentTokens:tokenizer:)`
and the shared span-split vector. The Rust split now returns an error for a
budget above 510 instead of clamping it.


### 1.1.1 — 2026-09-28

Removed links to private lab records and lab/test commentary; the contract text is unchanged.

### 1.1.0 — 2026-09-28

Template library bits (ADR-037): `FactTemplateDefinition.bit`,
`FactTemplateLibraryError`, `FactTemplateLibrary.templateBits` and
`validate(recordedBits:)`, `FactTemplatePayload.bit`, and the
`FactExtractor.templateLibrary` default. The library initializers and loaders
throw `FactTemplateLibraryError` in both ports.

### 1.0.4 — 2026-09-23

Document candidate-level acceptance (see Version 1.0.4 candidate-level
acceptance).

### 1.0.3 — 2026-09-23

Document v4 timestamp-wrapper and explicit local alias matching with original
evidence spans and bounded rejection diagnostics.

### 1.0.2 — 2026-09-23

Document bounded per-shape NuExtract 2 prompts and shared budget, coverage and failure semantics.


### 1.0.1 — 2026-09-23

Describe the active literal-value adapter IDs, internal source-clause validation,
asserted-only capabilities and typed malformed-output error. Correct obsolete
seven-field and blanket zero-yield statements without changing the public API.

### 1.0.0 — 2026-09-23

Publish the implemented extraction, qualification and port-mapping types. Replace proposed
validation and qualification-result fields with the actual API.

## Earlier entries, moved from FACTEXTRACTIONKIT_SPEC.md on 2026-11-12

### 8.1.0 -- 2026-11-08

Minor, version shared with FACTEXTRACTIONKIT_INTERFACE 8.1.0 (R-2). R-347: Arctic members list graph sizes, select and pad to the smallest fitting size, and use the finder package's span budget; the receipt covers every listed graph. The Rust encoder and above-512 vector follow-ups are recorded in Known gaps.

### 8.0.3 -- 2026-11-06

Patch, version shared with FACTEXTRACTIONKIT_INTERFACE 8.0.3 (R-2). Swift `MootAIChild.unownedExecutor` is the Actor witness for its serial dispatch queue, keeping blocking stop waits off the cooperative pool (S-355, R-325 item 4). Rust normally waits on a stop thread or advances a fallback stop with nonblocking polls. This documents the executor already in the code: no signature or caller change, and deadlines, stop order and errors are unchanged.

### 8.0.2 -- 2026-10-29

Patch, version shared with FACTEXTRACTIONKIT_INTERFACE 8.0.2 (R-2). Swift `CoreAINuExtractFactExtractor.workerResidentBytes()` is now declared `nonisolated`, so the sample meets ruling S-173 by construction rather than because the actor's other methods suspend: it never waits on the extractor's actor. The signature is otherwise unchanged (still public, async, `Int64?`), and callers are unchanged.

### 8.0.1 -- 2026-10-29

Patch, version shared with FACTEXTRACTIONKIT_INTERFACE 8.0.1 (R-2). 8.0.1: the 8.0.0 entry states its released history as fact; no API or behaviour change.

### 8.0.0 -- 2026-10-28

Released history: develop/1.1.x's last released entries are SPEC 2.1.0 and INTERFACE 2.1.1, and this 8.0.0 entry states the whole change against them. It is the only entry for this feature: the reap deadline and the typed start refusal, the pipe-ended kill wait, the memory sample's one poll, the teardown's graceful period, the symbols the text cites and the kill_and_reap gap. Major under VERSIONING.md § 1.1 and § 3.3, version shared with FACTEXTRACTIONKIT_INTERFACE 8.0.0 (R-2), ruling S-196. A mootai child's kill phase has a reap deadline equal to the graceful-exit period, 5 s in both ports, counted in Swift from the SIGKILL, which goes as the kill phase begins (after up to 1 s for a pipe-ended death), and in Rust from the end of the kill phase's first look: Rust polls the child's exit before it signals, sends at most one SIGKILL and only after a poll that reads the child still running, and sends none after a poll error other than `ECHILD` (an error such as `EINTR` leaves the exit unknown, and the pid may no longer be this parent's child), so a child whose reap polls keep failing with such an error is never signalled and its start is refused at the deadline all the same. An `ECHILD` poll ends the stop as an exit, with no signal and no further wait, because it means another process reaped the child. The graceful period is counted from the stop request, so a stop on purpose waits 5 s for the child to exit on its own before its kill phase begins. The deadline bounds how long a start waits before it is refused; it does not bound the reap. A child still unreaped at that deadline stays counted as resident and pending, and is reaped in the background, indefinitely if it never exits; the count drops when its exit is confirmed. While it is pending past the deadline, a start fails at once with a typed error naming the previous child's pid and the seconds waited (Swift `MootAIFailure.previousChildNotExited`, Rust `MootAIFailure::PreviousChildNotExited`), launches no child, and leaves the stop pending: the refusal does not release the launch barrier. In Rust the background reap is the stop's own thread; if the OS refuses that thread, or the thread unwinds before confirming the exit, the idle watcher (where one is running) and the lifecycle calls advance the stop with nonblocking polls under the same rules. An error from a reap poll other than `ECHILD` is not an exit and withholds the SIGKILL until a later poll reads the child running. A kill signal that fails to send is not an exit either, but it is not withheld or retried: the SIGKILL is committed as sent once the poll has read the child running, the send result is ignored, and no second SIGKILL goes out. In both cases the child stays pending until a poll confirms its exit; the fallback stop's reap deadline begins at its first kill-phase look, or at the first attempt when its handle is busy once the kill phase is due. The error reaches the runtime manager as `unavailableBackend` and an extractor caller as `unavailable`. Before the deadline a start waits, as ruling S-191 requires, so no two children are ever resident. The graceful period covers a stop on purpose; a death, a watchdog, a protocol fault and a launch that failed after its spawn have no graceful period, and the reap deadline covers each of them; a pipe-ended death first waits up to 1 s for the child to exit by itself. Rust teardown waits up to a fresh reap deadline of the same length as the graceful-exit period (5 s), counted from the end of its own first teardown look, not a retained stop's already-armed deadline, and not that stop's graceful period (the teardown signals at the first look that reads the child running); this can grant one fresh teardown-period wait even after the original stop deadline has expired. Swift teardown waits up to its reap deadline. A stop thread that unwinds before confirming the exit does not lower the count: the child continues as a retained stop with no graceful period, so any graceful period still running is discarded and its first poll is a kill-phase look. It carries any SIGKILL already sent and its armed reap deadline without re-signalling or re-arming; if no signal was sent, it is sent only on a poll that reads the child running. A refused thread spawn is the other route: its fallback keeps the stop's graceful period, then follows the same kill, deadline and confirmed-reap rules. The count falls only on a confirmed exit. The unwind leaves pending death reports queued for the next lifecycle release, rather than invoking callbacks whose panic during an unwind would abort the process. A retained stop advanced only by the idle watcher is polled at the watcher's existing cadence, so at the default 120 s idle its SIGKILL may come up to about 1 s after its kill phase is due (at once for a retained stop from an unwind, at the end of the graceful period for a refused spawn), while its overdue record may come up to about 1 s after the reap deadline expires (that deadline is 5 s after the end of the first kill-phase look); a waiting start polls every 20 ms. The lifecycle, Memory and Clocks text of § The mootai child, the death bullet of its failures, and the § Known gaps mapping row are restated to match, and six stated gaps are added to § Known gaps (the kill_and_reap poll after a drop is the sixth), including the Rust poll-to-kill window where an external reap in the same parent process can permit pid reuse despite the `Child` mutex; std has no pidfd path. The samplers are unchanged. The bump is MAJOR because of two public Rust items. The new variant `MootAIFailure::PreviousChildNotExited { process_id: u32, waited_seconds: f64 }` is added to an exhaustive enum, which stops an exhaustive `match` over it from compiling. The derive of `Eq` is dropped (the `f64` field has none), which stops code that requires `Eq` on it from compiling. The base for that consumer code is develop's 2.1.x line, whose enum had two variants and derived `Eq`. Existing Rust consumer code must change (VERSIONING.md § 1.1, § 1.4); the Swift `MootAIFailure` is a new type and needs no consumer change. The signatures are recorded in FACTEXTRACTIONKIT_INTERFACE 8.0.0.

### 7.1.2 -- 2026-10-28

Patch, version shared with FACTEXTRACTIONKIT_INTERFACE 7.1.2 (R-2). Ruling S-191: a mootai child's start waits for the previous child's graceful stop to end, in both ports, so no child starts before the previous one has exited and there is never a window with two children resident. Rust changes to match: its stop runs on a thread of its own and a start waits for it, and the wait is bounded by the stop's 5 s and kill. The lifecycle paragraph and the Memory paragraph of § The mootai child are restated to match: during a pending stop Rust has no running child, so its sample reads none, and Swift reads the stopping child's own bytes. The 7.1.1 contract sentence on a two-child window is withdrawn. No type or signature change, and no § Known gaps row is added or restored.

### 7.1.1 -- 2026-10-28

Patch, version shared with FACTEXTRACTIONKIT_INTERFACE 7.1.1 (R-2). The Rust mootai child's memory sample reads none while a graceful stop is pending, so both ports meet the old-child-or-none rule of ruling S-173. Swift reads the stopping child's own bytes; Rust reads none until every pending stop has finished, which is up to 5 s per overlapped restart. The Memory paragraph and the lifecycle paragraph of § The mootai child are rewritten to state the Rust overlap as contract: Rust stops the old child on its own thread and may start the next child while that stop is pending, with both resident for up to 5 s, and Swift's stop is synchronous. The graceful-stop overlap row is removed from § Known gaps. No type or signature change.

### 7.1.0 -- 2026-10-27

Minor under VERSIONING.md § 3.3, version shared with FACTEXTRACTIONKIT_INTERFACE 7.1.0 (R-2). The memory sample of the mootai child now carries a stated sampling contract (ruling S-173), in § The mootai child: a sample never waits on the child's stop, kill, reap, launch or inference, and may be None when the sample cannot be taken without waiting. The rule while a stop is pending is that a sample reads the old child or none, never another owner's or a new child's bytes. Swift meets it in full (the actor's stop returns only after the child exits; the sample validates pid and kernel start time). Rust meets the promptness (nonblocking snapshots) but not the rule while a graceful stop overlaps the next start, where a sample can read the replacement's bytes; that overlap stays open in § Known gaps, its row now naming the sampling consequence, and its code anchors are re-pointed to the current lines in both ports. No type or signature change.

### 7.0.4 -- 2026-10-25

Wording: the changelog entries and the contract prose drop the attributions to individuals and the stage labels attached to them; the finding identifiers they cite (K-, R-, R1) stay. A plan label is removed from the score-byte rule, and phrases about the authoring process are reworded. Technical statements and historical version references are preserved. Version shared with FACTEXTRACTIONKIT_INTERFACE 7.0.4 (R-2). No contract change.

### 7.0.3 -- 2026-10-24

Wording: a changelog entry named the model lab's run-plan file by its private path; it names the file by role. No contract change.

### 7.0.2 -- 2026-10-24

Wording: the conformance vector descriptions (`template_projection_v2.json`, `template_v4_conversion_v1.json`, `arctic_span_split_v2.json`, `fact_judge_models_v1.json`) and the generator scripts name the model lab by role, not repository name; § Bonsai vectors says the case values are copied verbatim, not the file. The router config's `seed_runs` paths sit under a `runs/` placeholder for the lab runs folder instead of an absolute machine path; no code reads them. No contract change.

### 7.0.1 -- 2026-10-24

Wording: the model lab is named by role, not repository name; no contract change.

### 7.0.0 -- 2026-10-22

Major under VERSIONING.md § 3.3 (R-223, R-174, R-201 item 3; R-225 limits item 3 to the ModernBERT family): a ModernBERT GLiClass package whose `config.json` sets `extract_text_features` true, which loaded before, is refused as `RuntimeFailure::UnsupportedPackage`, for the pinned classifier and for finder members alike; absent or false still loads. The multilingual encoders (DeBERTa, mT5) are unchanged and still require the flag true (R-225). Both ports end a ModernBERT last label's span at the window's end and take the text features from position 0 (§ Pooling, R-223 item 2). The public Rust `label_window` loses its `extract_text_features` parameter (FACTEXTRACTIONKIT_INTERFACE 7.0.0). § GLiClass runtime keeps only the pinned label limit as a difference between the ports, and the § Known gaps row for the last-span divergence is deleted; K-282 closes. Version shared with FACTEXTRACTIONKIT_INTERFACE 7.0.0 (R-2).

### 6.0.1 -- 2026-10-22

Patch under VERSIONING.md § 3.3: the three notes on the last-span divergence (§ GLiClass runtime, § Pooling, § Known gaps) carry `BUG K-282` until the ruling lands, as R-159 item 10 requires. No behaviour or contract text changes.

### 6.0.0 -- 2026-10-21

Major under VERSIONING.md § 3.3 (R-174, option B): the GLiClass member manifest states its label-pooling mode. A GLiClass member's `member_manifest.json` is `schema_version` 2 and requires `class_token_pooling`, `first` or `average` (§ Finder router package, § Pooling). A schema 1 manifest, a missing field and any other value are refused as `invalid GLiClass finder member`; no port defaults the mode. Swift builds the pool row for both modes and retains the pinned classifier's averaged scores. Rust takes a member's mode from its manifest and refuses a member `config.json` that states a different `class_token_pooling` as an unsupported package (`RuntimeFailure::UnsupportedPackage`), and refuses a `config.json` that does not parse as `AssetMismatch`. Both ports explicitly pin the classifier to `average` (§ Shape); Swift reads no pooling field from `config.json`, and Rust keeps the pin when its pinned `config.json` omits `class_token_pooling` and refuses a pinned config that states a different mode as an unsupported package. The multilingual encoders retain their `average` requirement. The shared vector `kgf_finders_v2.json` gains a `pooling` section with a synthetic `first` member. MAJOR, because a schema 1 package that loaded before is now refused. Version shared with FACTEXTRACTIONKIT_INTERFACE 6.0.0. Same-version corrections, 2026-10-22, with no version change: § Shape and § Pooling now state what each port's code does, including the pinned label limits by port and the last label's span end, where Swift always uses the window's end and Rust's ModernBERT path reads `extract_text_features`; § GLiClass runtime qualifies the cross-port agreement, and § Known gaps lists the one configuration where the ports pool differently. Further same-version corrections, 2026-10-22 (R174-03 and its findings), with no version change: in Rust a `config.json` `class_token_pooling` of `null` counts as absent and skips the agreement check, while a number, bool, array or object fails to decode and is `AssetMismatch` (§ Pooling); a Rust multilingual package windows at its sequence length or the descriptor's `inputLimit`, whichever is smaller (§ Shape, § Long input); the cross-port pooling agreement holds only when the Rust package's `config.json` sets `extract_text_features` false or omits it (§ GLiClass runtime, § Known gaps); the Known gaps rows cite the current Swift and Rust lines; the description and this entry no longer imply that Swift reads a pooling field from `config.json`.

### 5.0.2 -- 2026-10-21

Patch under VERSIONING.md § 3.3: clarifies the R-169 typed-failure statement in § Classifier worker and the compute
ladder's Failure bullet, with no signature change. The finder factories type their own asset-validation failures as
`assetMismatch` (the descriptor's file-coverage check, including a missing asset, the GLiClass tokenizer, the Arctic
standalone and member manifests, the Arctic template library's bytes and digest, and the WordPiece vocabulary).
The missing-asset clarification is scoped to finder-factory validation: the shared Swift `CoreAIModelLoad` loader still
fails a missing model file with `unavailableBackend` before any rung. The manager's catch-all for thrown
non-`RuntimeFailure` load errors is unchanged, including untyped errors thrown by Core AI compilation or `loadFunction`;
existing typed function failures and the native factory's no-classifier refusal are unchanged. The public manifest and
template-library loaders keep their own errors. Version shared with FACTEXTRACTIONKIT_INTERFACE 5.0.2.

### 5.0.1 -- 2026-10-21

Patch under VERSIONING.md § 3.3: corrects the 5.0.0 changelog's integration description. No `Cargo.toml` in the tree
forwards to the retired Rust `inline` feature. The open integration item is AriaMcpKit's `tiny_v1_5` caller dropping
the removed executable argument to match the four-argument constructor, as already recorded in § Known gaps.
No API or behaviour change; the 5.0.0 retirement history and R-169 typed-failure contract remain.
Version shared with FACTEXTRACTIONKIT_INTERFACE 5.0.1.

### 5.0.0 -- 2026-10-21

Major under VERSIONING.md § 3.3: removes public names. R-158's FactExtractionKit share is retired: the parent-side
classifier worker host (Swift `CoreAIClassifierWorker` and `CoreAIClassifierWorkerBackend`, whose only callers were their
tests); the worker-process Tiny initializer (Swift `CoreAINuExtractFactExtractor.init(workerExecutableURL:
workerArgumentsPrefix:...)`, with `CoreAINuExtractWorkerProcess`, `WorkerLifecycle` and the replaced-binary launch check
that guarded it); the orphan `CoreAIRunningImage` and `cancelCurrentRequest`; the Rust `NuExtractWorkerConfig.executable_path`
field and the `tiny_v1_5` executable parameter (now four arguments, no compatibility bridge); and the empty Rust `inline`
feature. The mootai child is the only product host in both ports. Retained: `CoreAIClassifierWorkerLoop`, the protocol
frames and codec, `CoreAIHostedClassifier`, `CoreAINuExtractInlineFactExtractor`, `CoreAIExecutionGate`, the configuration's
`workerArguments`, the mootai child's behaviour and the R-169 typed-failure contract. Stale parent watchdog and breaker
wording is replaced with the mootai semantics (multiplexed slots, one resend, the breaker). The Known-gaps row for the
worker seam's port difference is removed as resolved by the retirement. The open integration item is AriaMcpKit's
`tiny_v1_5` caller, which must drop the removed executable argument to use the four-argument constructor; no
`Cargo.toml` in the tree forwards to the removed Rust `inline` feature. Version shared with FACTEXTRACTIONKIT_INTERFACE 5.0.0.

### 4.0.0 -- 2026-10-20

Major under VERSIONING.md § 3.3: redefines a stated requirement (R-169, feature modelruntime-load-failure; MODELRUNTIMEKIT
3.0.0 is the twin). § Classifier worker and the compute ladder's Failure rule no longer say a failed load is
`unavailableBackend`: the manager rethrows the `RuntimeFailure` the factory threw, unchanged, in both ports, and keeps
`unavailableBackend` for a Swift untyped load error only, so a finder's `unavailable("finder member: <failure>")` now names
the typed reason. Version shared with FACTEXTRACTIONKIT_INTERFACE 4.0.0.

### 3.0.1 -- 2026-10-20

Patch: § Classifier worker, "A replaced binary is never a child": the old daemon left by `--no-restart` no longer
"refuses to start its workers"; it starts the new on-disk `mootai` and its requests fail `malformedResponse` on the
protocol mismatch (K-147). Version shared with FACTEXTRACTIONKIT_INTERFACE 3.0.1, which has no API change.

### 3.0.0 -- 2026-10-20

Major under VERSIONING.md § 3.3: removes public serving surfaces and initializer defaults; version shared with
FACTEXTRACTIONKIT_INTERFACE 3.0.0. Swift removes `CoreAINuExtractWorkerServer`, `CoreAIClassifierWorkerServer` and
`CoreAIClassifierWorker.subcommand` (`coreai-classifier-worker`); `workerArgumentsPrefix` and `argumentsPrefix`
are required, with no `coreai-nuextract-worker` default. The worker-process Tiny initializer stays for
AriaMcpKit's live proof, as do the worker loops and `CoreAINuExtractInlineFactExtractor`, the Tiny engine inside
`mootai serve`.

Rust removes `worker_command::run_from_args`, `NuExtractRuntimeBackendFactory::load`, `NuExtractInline`,
`NuExtractBackend`, `NuExtractWorkerClient`, `NuExtractWorkerConfig::validate`, the worker arm of the runtime host
and all `inline`-gated code. `load_in`, `CandleNuExtract`, `mootai_wire::{load_engine,tiny_answer}`,
`worker_command::{parse_arguments,check_arguments}`, `serve_classifier` and `NuExtractWorkerConfig::tiny_v1_5`
stay. The empty `inline` feature is retained only for an out-of-zone dependent feature; it selects no behaviour.
The Tiny shaped-frame budget and missing-engine-file tests are rehomed onto the mootai host.

Restates the retired `moot-nuextract-worker` binary, the compile-time inline host and
`MOOTX01_FACT_EXTRACTOR_INLINE` as removed product paths. The product constructs one process-wide mootai child in
both ports; Swift's product target is `MootAIProgram` (`MootAICommand`), not `MootCoreAIWorker`. § The mootai child
keeps its heading. Host lifetime, package verification, the parent-process load sentinel, configured child limits
and § Known gaps now describe that product path, the retained Swift worker seam and the open dependent-feature item.
The Rust unavailable-host tests for both request bodies and the changed-file test are rehomed on the mootai host
(`runtime_fact_extractor.rs`'s `mootai_host_tests`). The Jev decision is cited by title and date rather than an
unpublished path. Past changelog entries are unchanged.

### 2.1.0 -- 2026-10-19

- The judge registry keeps each package's template digest beside its loader (Rust) or its package (Swift) and exposes it
  per descriptor (Swift `judgeTemplateSHA256(for:)`, Rust `judge_template_sha256`), so a child judge load can be sent
  for a registered judge.

### 2.0.0 -- 2026-10-19

Major because documented public names were removed (VERSIONING.md: removes or redefines an existing requirement): `NuExtractInline::load`, `worker_command::load_engine` and `worker_command::answer`, the public `MootAIChildLimits` fields (both ports), and the kit's `moot-nuextract-worker` binary.

§ The inline host (§ NuExtract export receipt, fixed prefill shape and host lifetime): an inline host with no engine
answers `unavailable`, and `NuExtractRuntimeBackend.generate` maps every `unavailable` to `unavailableBackend` in both
ports; Swift mapped it to `inferenceFailed`. Both ports test the raw-template and the extraction bodies.

§ The mootai child (what it hosts): the Rust child admits a judge from its own package against the load's digest, as
Swift's does. The § Known gaps row for it is rewritten as current state, not removed.

### 1.47.3 -- 2026-10-17

§ Prompt: `render` names the model lab's reference implementation in `shared/common/tiny_prompt.py` `render` as its reference without a lab
commit pin. No contract change.

### 1.47.2 -- 2026-10-17

§ Template library v4 test data: `template_projection_v2_templates/` holds 40 templates-v4 templates; the 40th is
`pattern` (fact shape, predicate `regularly_does`, bit 39), copied byte for byte from AI model lab commit e3bca4d. The
projection vector's gold cases cover the other 39; the Tiny prompt vector (`tiny_prompt_v2.json`, 120 cases) and the
parser vector (`fact_parser_v2.json`, 513 cases) cover all 40. No contract change.

### 1.47.1 -- 2026-10-16

§ The mootai child (failures): neither port resends a request after a protocol fault, on any of its paths (an
undecodable or out-of-bounds frame, an answer of another protocol version, an answer to no request in flight), stated
as contract; a same-version refusal is not resent either. Both ports test each path.

### 1.47.0 -- 2026-10-14

New § The mootai child: one supervised `mootai serve` child per process for every fact-extraction and classifier
model (Swift `MootAIChild`, Rust `mootai_child::MootAIChild`): requests multiplexed by id and paced by chip slot, a
resend once after a death, a protocol fault failed at once and never resent, the breaker (3 deaths, 300 s), the
watchdogs, the crash report, cancellation that never kills the shared child, the `--gpu-first` restart on a waiting
model, the recycle at the request cap, the idle exit, the restart on a hosting change, the memory owner, and the Tiny
extractor over the child. The product does not construct the child yet; the worker clients and the classifier worker
stay the product's hosts. The wire codes `waiting` and `modelOff` decode to `unavailable` in both ports. § Classifier
worker: the Rust port's classifier client is the mootai child. § Package checks after a load: the count over the
mootai child. § Clocks: the mootai child's limits; the Swift graceful-exit constant named where it lives. § Known
gaps: two Rust rows restated beside the mootai child, and five new rows: the hosted sets (LLMLingua w8a16), the Rust
graceful stop on a thread of its own, judges in the Rust mootai, a protocol refusal under this version, and the
child's failures through `MootAIBackend`. No behaviour removed. Amended in place while unmerged: the limits' settings
sentence (no product setting supplies them yet) and the load timeout's scope (loads and unloads only; classify and
generate take their watchdog from the request's deadline).

### 1.46.0 -- 2026-10-14

The contract states one behaviour for both ports; each port difference moved to the new § Known gaps as a code
defect. § Active native adapters: one Tiny adapter ID for both ports, NuExtract 2 v5 stated as the active NuExtract
recipe. § Tiny shape groups: the combined-request-first rule is the contract again for both ports. § Clocks: the
Arctic selector's 60 s limit, the classifier client's limits and the 5 s worker exit grace are stated for both
ports, the worker exit grace on a graceful stop. Further port differences stated as contract moved to § Known
gaps: the Arctic selector manifest checks, Rust serve's refusal report, a negative Tiny worker bound, the
threshold-mode identity suffix, the pinned classifier label limit; and two not stated before: the missing-relation
outcome, `"engine": null` and when a Bonsai judge's files are checked. § Rust-only provider modules renamed § Provider implementation modules. Version brought to the kit's one
number, shared with the interface (1.46.0). No behaviour removed.

### 1.45.0 -- 2026-10-14

§ Tiny shape groups states each port's behaviour (they differ). § Active native adapters, § NuExtract 2 grouped
native requests, § Rejection reason counts: the Tiny IDs are the adapter IDs each port advertises (they differ); the NuExtract 2 text stays and says the code
refuses that engine. New
§ Rust-only provider modules (`focused_template_router`, `specialized_fact_templates`, `gliclass_multilingual`) and
§ Clocks (the providers' clock reads: deadlines, watchdogs, timings, the Jev pause and the Swift classifier breaker).
Documents corrected to the code; no code change.

### 1.44.1 -- 2026-10-13

Changelog wording: process references removed. No contract change.

### 1.44.0 -- 2026-10-13
§ Wire: the protocol-6 report payloads are ModelRuntimeKit's types (the JSON is unchanged);
`mootai` answers through `MootAIWire` / `mootai_wire` over ModelRuntimeKit's `ModelHost`; the Swift envelope is public.
The engine refusal rule the compute ladder reads is ModelRuntimeKit's `ModelProcessPolicy` (it moved from
CorpusKitProviders). § The compute ladder: under wait an engine refusal is noted process-wide and a GPU rung of any
later fact-chain load ends it with `FactEngineRefusal`; a load label in the GPU-first models starts at the GPU.

### 1.43.0 -- 2026-10-13
Worker protocol 6 (§ Wire): `encode`, `score` and `health` requests and the `encoding`,
`scoring`, `slots` and `loadState` answer fields, served by `mootai` (MODELRUNTIMEKIT_SPEC § The model worker
program); the Tiny and classifier workers refuse the three new operations; shared fixture
`Tests/Conformance/worker_protocol_v6.json`. Every version-5 operation is unchanged; mootx01's workers speak 6.
§ The compute ladder: in a process whose engine refusal rule is wait (CorpusKit `ModelProcessPolicy`, set by
`mootai`), `CoreAIModelLoad` stops at a failed engine rung with `FactEngineRefusal` and loads nothing on the GPU.

### 1.42.0 -- 2026-10-13
Every fact-chain model has a GPU fallback: § The compute ladder replaces § The Neural Engine rule (1.31.0).
Every fact-chain load walks neural-engine, gpu, cpu from its preferred unit, both ports (Swift `CoreAIModelLoad`
on `FactComputeLadder`; Rust `candle_ladder` on `load_on_ladder`, GPU then CPU), and records each fallback
(`FactModelPlacement`, `moot_estate_status` `fact_models`). `RuntimeFailure.engineRefused` is retired: the wire's
`runtimeFailure` names ten. Worker responses gain `placements`; the Tiny's worker child takes `--extractor-unit`.
§ Stage switches: `extractor_unit` (`gpu`, `neural_engine`, default `gpu`). The Rust Arctic loads record Swift's
preferred unit and the port's capability gap, worded apart from a refused rung.

### 1.41.1 -- 2026-10-12
Stage switches: a `receipt_bypass` value other
than `on` or `off` makes every `mootx01 status` fact chain line unavailable in both ports (Swift
`FactChainSwitches.statusLines` now reads the row as Rust `fact_chain_status_lines` does). *Receipt bypass*: a
hand-placed finder package without an install record is admitted the same way.

### 1.41.0 -- 2026-10-12
W-R1 amended, both ports. § Measured-peak receipts of finder
members and judges, *Receipt bypass*: the estate row `fact_extraction.receipt_bypass` (`on`/`off`, default off) admits
a finder member with no receipt, charged its installed file bytes, logging one line per member; a present receipt that
is malformed, symlinked, below the installed bytes or over budget, and a record pin mismatch, are still refused; finder
members only. § Finder router package, Stage switches: the `receipt_bypass` row and its refusal text. The receipt code
and the install gate are otherwise unchanged.

### 1.40.2 -- 2026-10-12
The lab citations name the lab's new layout: the model lab repository and its runs data folder were renamed,
with the scripts in job packages (the lab's run-plan file, in the model lab's runs folder).
Lab commit hashes are unchanged. Wording only.

### 1.40.1 -- 2026-10-07
§ Finder router package, router config: the package case
`router_template_in_two_groups` is also refused by the per-finder label check, so the two-group refusal is gated by the
router config tests in both ports, not by that case.

### 1.40.0 -- 2026-10-07
Both ports. § Finder router, quality levels: an empty `tB`
is "A alone" (accept at `A ≥ tA`, bin 2), and its `bA` must equal `tA`. § Finder router package, level map: the schema
allows the empty `tB` and keeps `schema_version` 1 (why stated there); the shared vector `kgf_level_map_v1.json` gains
an A-alone kind and edges, `kgf_finders_v2.json` the cases `level_map_a_alone`, `level_map_a_alone_with_a_band` and
`router_template_in_two_groups`. Router config: a template listed in two groups refuses the config ("invalid finder
router", package load step 3), so a level map's kind has exactly one group; the 1.39.1 name-order pick is no longer
needed. The placeholder is unchanged and still reproduces today's bins at level 90.

### 1.39.1 -- 2026-10-07
The identity names a kind when its applied rule differs
from the default's, so two levels with equal rules re-extract nothing; the Jev rule is stated as its definition gives it;
the kind list moves with the router in the same change; a level map's group is picked in name order in both ports.

### 1.39.0 -- 2026-10-07
Both ports. § Finder router: quality levels per fact
kind (95, 90, 85, 80, 75; default 90); in bins mode a mapped kind routes by the two-model rule (accept at `A ≥ tA`, or
`A ≥ bA` with a weak variant at its `tB`), which replaces its cut bytes, with the strong variant as its trusted variant;
the fallback to the next looser level, then the bins cut, reported once per build in the log and the status read; curves
mode reads no rule; the execution identity names only kinds whose applied level moved; Jev is never a finder. § Finder
router package: `level-map.json` pinned by the optional `level_map_sha256`, its schema and refusals ("invalid finder level
map"), the shared vector `kgf_level_map_v1.json` and the placeholder `kgf_level_map_placeholder.json` that reproduces
today's bins at level 90. Stage switches: the level rows.

### 1.38.0 -- 2026-10-07
Both ports. § Jev judge, Gate: the host sets `vaultClass` /
`vault_class` when bit 30 is set or the source drawer matches LocusKit's vault-import rule, so an unmarked vault drawer
(older-peer sync, pre-upgrade estate, PostgreSQL estate) never reaches Jev. The `FactSourceAccess` contract and the
gate's rule over it are unchanged.

### 1.37.0 -- 2026-10-07
Both ports. § Jev judge, Gate: the vault-class leg reads LocusKit
operational bit 30 (`isVaultClass` / `is_vault_class`), the vault-class mark; bit 18 is reserved again
(SPEC_LOCKED_ZONE) and is not read. `FactSourceAccess.lockedZone` / `locked_zone` is renamed `vaultClass` /
`vault_class` (FACTEXTRACTIONKIT_INTERFACE 1.35.0). The gate's rule is unchanged.

### 1.36.0 -- 2026-10-06
§ Jev judge, Gate: the vault-class leg reads LocusKit operational bit 18,
which vault import now writes (and the upgrade backfills); vault-class means captured by vault import. The
`FactSourceAccess` contract is unchanged; its `lockedZone` doc names the writer, both ports.

### 1.35.0 -- 2026-10-06
A3. The Rust transport's deadline covers the TLS
handshake and the request write (`JevDeadlineStream`). No live key source, no Jev judge. The pause clock is the
host's in both ports. The in-memory scope of the pause and the refusal is stated.

### 1.34.0 -- 2026-10-06
`FactSourceAccess` carries the capture-time
sensitivity and the gate requires it in the normal tier too. The Jev judge reads the key in force before each
request, pauses 60 s after a path failure (lifted at a batch end) and stops using a key the service refused (401,
403). The Rust transport bounds the lookup and the whole request (30 s), tries each address and stops reading at
`Content-Length`. Below-cut reasons come before the span's parse refusals in both ports. Any future off-device judge
must check the gate before it builds a request.

### 1.33.0 -- 2026-10-06
`FactJudge` returns a `FactJudgment` (local confidence, Jev p(true) with
its cut, or unjudged) and receives the source's `FactSourceAccess`; on-device judges expose `score`. New § Jev judge:
the optional TypeSafe `jev-latest` judge, off by default, its sensitivity gate, request, transport, fallback and
group cuts. A Jev verdict below its cut is not stored (`below_jev_cut`); one at or above it is stored with judge
source `jev`, which the confidence floor does not drop. `ShapedFactRequest.sourceAccess`, `ShapedFactCandidate.judgeSource`.

### 1.32.0 -- 2026-10-06
The judge switch and the threshold-mode setting are rows of the estate's
preferences table, read once the estate is open; `config.json` keeps the package paths only.

### 1.31.6 -- 2026-10-05
Swift finds a speaker header's colon by Unicode scalar, as Rust's `split_once(':')`
does; a `Character` search missed a colon followed by a combining mark. Same change in LocusKit's query copy.

### 1.31.5 -- 2026-10-05
The local extraction validator uses the
shared token definition. Private-use scalars are never alphanumeric. The fixture gains `x` U+F882 `y`.

### 1.31.4 -- 2026-10-05
The shared token definition is stated as the proof's; Swift's
local extraction validator keeps its own, open for a ruling.

### 1.31.3 -- 2026-10-05
Swift
`SourceAttributionProof.groundingTokens` matches Rust `grounding_tokens`:
Alphabetic or numeric runs, full lowercase mapping, final sigma. The shared
fixture `grounding_tokens_v1.json` pins both ports. A whitespace-only subject
is refused in Swift, as Rust's `trim()` refuses it. No signature change.

### 1.31.2 -- 2026-10-05
Swift `SourceAttributionProof` compares text as UTF-8
bytes, as Rust always has. This covers the quote search (`.literal`), the header label against the speaker,
`validatesChunk`'s rebuilt proof, and `validatesFact`'s token sets, subject-as-speaker and attribution
checks. `String ==` had treated canonically equivalent spellings as equal. No signature change.

### 1.31.1 -- 2026-10-05
§ The Neural Engine rule: both ports name a finder member's failure by its wire name (`finder member:
engineRefused`).

### 1.31.0 -- 2026-10-05
§ The Neural Engine rule. Every Core AI compile of the
kit runs under `CoreAIEngineGuard`; a refused compile is `RuntimeFailure.engineRefused` (the eleventh
wire name), never cached or used.

### 1.30.0 -- 2026-10-04
Classifier worker: the standalone Arctic selector, the FDC GLiClass
classifier and LLMLingua's fp16 export run in it as well (`CoreAIHostedClassifier.hosts`; LLMLingua w8a16 stays in
process); worker protocol 5 adds `generate`/`generation` (wire table and its parity with the runtime's generation
types); `RecallCompressionBuilder.build`/`activate` and `LatticeScorerBuilder.build` take `workerExecutableURL`. A
child's death clears the package in flight's compiled cache entries; the inline host's load sentinel; a replaced
binary is never started as a child; pipe ends close-on-exec. New section: KGFact acceptance tolerances, with
`NEAR_TIE_GAP` = 0.1.
- Not contained yet: the CorpusKit span and pair encoders (`CoreAIEntrypointModel`) and LLMLingua's w8a16 export
  still load Core AI in the daemon; on the worker host nothing recovers a refused encoder program.
- The inline host's sentinel is delivered in the macOS build of the inline host only: `ProcessModelRuntime`,
  `CoreAICompiledCache` and `CoreAILoadSentinel` compile on macOS, so iOS recovery needs the iOS cache root (inside
  the app container) and the app's process name, and nothing of it compiles on iOS today.

### 1.29.2 -- 2026-10-04

- Classifier worker: the cooldown excludes sleep, and a negative shaped bound
  is stated per port.

### 1.29.1 -- 2026-10-04

- Classifier worker:
  - The breaker counts deaths with no classification answered: a load answered is not health (finding R1).
  - The cooldown runs on system uptime.
  - The failure paragraph separates a dead child's `inferenceFailed` from a `RuntimeFailure` passed through, and
    states the reload under the load watchdog.
  - The Tiny worker refuses a shaped prompt with a zero bound, and every Tiny and classifier refusal text is stated
    and asserted in both ports.

### 1.29.0 -- 2026-10-04

- Classifier worker:
  - a breaker after three child deaths in a row (`unavailableBackend` for 300 s);
  - a 600 s load watchdog;
  - cancellation never ends the shared child;
  - `F_SETNOSIGPIPE` on both workers' pipes;
  - a bounded graceful stop;
  - every unrequested child end logged;
  - packages registered with their executable rather than a process-wide latest name;
  - one construction for the child and the inline host (`CoreAIHostedClassifier`);
  - the failure names an exhaustive switch in both ports.
- The Rust shaped prompt carries `maximumChunks` and `maximumFacts`, as Swift's does, and both ports omit an absent
  `judgeTemplateSha256` or `deadlineUnixMilliseconds` rather than writing null.
- Not contained yet: the standalone Arctic selector, the FDC classifier and LLMLingua's fp16 Neural Engine path still
  load Core AI in process, and the iOS inline host has no containment or cache clear.

### 1.28.0 -- 2026-10-04

- Classifier worker (new section): under the worker host every Core AI finder member and the Core AI
  judge run in one child (`mootx01 coreai-classifier-worker`), so an engine refusal that aborts Core AI is a typed
  `FactExtractionError`; worker protocol 4 (`classifierLoad`, `classify`, `classifierUnload`; `classification`,
  `acknowledgedPackageId`, `runtimeFailure` with the ten `RuntimeFailure` names); install and upgrade clear the
  compiled cache entries of finder and judge assets.

### 1.27.1 -- 2026-10-03

- The receipt location is refused for a relative asset path or one with a `.` or `..` component
  in both ports, and the receipt is bound to its asset by location only.

### 1.27.0 -- 2026-10-03

- Measured-peak receipts beside a model asset (new section): the GLiClass classifier, LLMLingua-2 and
  the standalone Arctic selector are charged the receipt beside their model asset in both ports, replacing the
  estimates. New `ModelPackageReceipt.url(beside:)` / `path_beside`.

### 1.26.1 -- 2026-10-03

- Zero written with an exponent is not well formed in either port; the float-read
  sentence names every float in the guarded files, not `default_cut` alone.

### 1.26.0 -- 2026-10-03

- With an exponent a number literal carries at most 17 digit characters and an
  exponent of at most 4 characters (`numberBounds.exponentCharacters`, `JSON_NUMBER_EXPONENT_CHARACTERS`), both
  ports; Swift reads `default_cut` through `JSONDecoder`, so both ports read the same bits. The 1.25.0 entry's
  "the strict parse agrees across ports" holds for the accept or refuse verdict only, as stated above.

### 1.25.0 -- 2026-10-03

- The shared well-formed check bounds number literals by their text in both ports
  (`FactJSONKeys.numberBounds`, `JSON_NUMBER_DIGITS` / `JSON_NUMBER_LENGTH` / `JSON_NUMBER_EXPONENT`: 17
  significant digits, 24 digit characters, exponent and effective exponent within ±300), so the strict parse agrees across ports; `mootx01 status` maps the selector's
  architecture as activation does (finder router, Arctic with no router, v1 and unknown architectures refused with
  activation's text).

### 1.24.1 -- 2026-10-03

- The shared well-formed check includes a strict parse of the whole text in both ports
  (Swift's struct decoder skips unknown fields unchecked); the selector architecture read refuses a repeated key
  ("selector manifest repeats a key") and names a parse failure "selector manifest is not JSON" in both ports; status
  reads the architecture first. The 1.24.0 entry's "every reader" means the settings and package manifests listed
  under Stage switches, not member manifests, judge tables, templates or install records.

### 1.24.0 -- 2026-10-03

- The shared well-formed check runs first in every reader of a file both ports read:
  the finder package load, the router config parser and the judge package load join `config.json`,
  `FactJudgeDefaults` and status. The judge package load reads `FactJudgeDefaults` before its struct decode. Minor
  bump: `FactJSONKeys.wellFormed` / `maximumNesting` and `json_is_well_formed` / `JSON_MAXIMUM_NESTING` are public
  API added in 1.23.1.

### 1.23.1 -- 2026-10-03

- The judge manifest and status's selector-manifest read pass the shared well-formed
  check, so a byte-order mark, a trailing comma or nesting past 64 cannot turn the judge on in one port and off in
  the other; `default_cut` -0 reads as 0 in both ports.

### 1.23.0 -- 2026-10-03

- Judge default from the package (both ports): the judge manifest's optional `default_switch`
  (`on`/`off`) is the judge switch when `fact_extraction.judge` is absent, and its optional `default_cut` (0...1) is
  the floor while the estate's `fact_confidence_floor` is unset (`FactJudgeDefaults`; `FactExtractor`
  `defaultConfidenceFloor` / `default_confidence_floor`). The setting always wins; status reports `package` as the
  source. `FactRouterThresholdModeSource` becomes `FactSettingSource`, naming both switches' sources;
  `FactJudgeSwitch` moves into FactExtractionKit.
- `config.json` must be well formed for both parsers (UTF-8, no byte-order mark, no trailing comma,
  nesting at most 64) before the repeat check; `FactJSONKeys.hasDuplicate` / `json_has_duplicate_keys` answer true
  for a key they cannot decode.

### 1.22.1 -- 2026-10-03

- Stage switches: a `config.json` that repeats a key is refused in both ports; one that cannot
  be read or parse has one text in both; a package key must name an existing directory in Swift as in Rust (the
  "Rust: existing" difference is gone); the judge-off wording covers a package installed with the switch off.

### 1.22.0 -- 2026-10-03

- Stage switches (both ports): `fact_extraction.threshold_mode` (`bins` or `curves`) overrides the finder
  package router config's own mode, which applies when the setting is absent, then `bins`; `fact_extraction.judge`
  (`on` or `off`, default `off`) gates the judge stage, so an installed `judge_package` runs only when the switch is
  on, and `on` without a package is refused. `models install` never writes `judge`.
- Router config: a group's `curves` is optional; the curves mode over a group without it is refused naming
  `groups.<group>.curves`. `FactRouterGroup`'s curve fields become one optional `FactRouterCurves`;
  `FactRouterConfig` takes the setting and records `modeSource` and `packageMode`. A threshold mode the setting makes
  differ from the package's joins the execution identity.

### 1.21.1 -- 2026-10-03

- Grounding: a value whose own first or last scalar is glue does not ground; a value with a
  control at its edge is therefore `ungrounded`, not `control_in_evidence`.

### 1.21.0 -- 2026-10-03

- Grounding: a control, bidi control or joiner beside a match, or at a value's own edge, is not a word boundary, and an evidence quote holding a
  control or bidi control is refused with the new reason `control_in_evidence` (both ports; adversarial
  cases 8-10). No span of the acceptance bundle's 200 records holds such a scalar.
- The stop rule walks Unicode scalars in Swift, as Rust walks `char`s, so the two agree on a quote followed by a
  combining mark; the harness checks the rule on each engine's real output.
- A worker that answers a typed timeout stays resident: a scripted-worker test per port (the Rust worker client, the
  Swift Core AI client).

### 1.20.1 -- 2026-10-03

- The request deadline reaches the engine and the worker watchdog (both ports); the Rust worker client keeps a worker
  whose engine answered a typed timeout and gives it up only when the watchdog fires, as Swift does.
- The stop rule (ruling 2026-10-03, Swift primary): the candle engine ends at the first complete JSON object and returns
  that object, as the Core AI engine does; it returned the whole decoded text, whose last token could carry the
  newline after the closing brace.

### 1.20.0 — 2026-10-03

- Observation: `FactExtractionObserver`, `FactExtractionObservation`, `FactRouteExplanation`, `FactRouteGroupDetail`,
  `FactParsedRow`, `FactExtractionStage` (both ports); `SelectedTinyFactExtractor` reports to an optional observer;
  `FactTemplateSelector.routeExplained` / `route_explained` with a default.
- A cancelled batch's prefetch stops before the next request's stage; Rust `prefetch` takes the batch's
  `FactBatchCancellation`.
- A Tiny request's deadline (the work budget's, else 60 s plus 100 ms per output token) reaches the engine and its
  worker client: the engine stops at it between tokens and the worker exchange watchdog is the time left to it plus
  10 s (the flat 60 s only when a request states none). The flat 60 s killed the Core AI worker during a generation to
  the output cap (both ports).

### 1.19.3 — 2026-10-02

- The router's shared vectors are project 2's v2 export, built from the Core AI members' own scores:
  `kgf_router_config_v2.json` and `kgf_router_parity_v2.json` replace the v1 pair (trust unchanged; 24 cut bytes move
  by 1). The package ships `router-config-v2.json` as `router_config.json`.

### 1.19.2 — 2026-10-02

- A Tiny request whose work budget states no deadline gets 60 s plus 100 ms per output token the package allows
  (`RuntimeFactExtractor.defaultDeadlineSeconds(outputLimit:)` / `RuntimeFactExtractor::default_deadline_millis`; 162.4 s
  at the 1,024-token cap), both ports. A runaway generation to the cap took 68 s on the Core AI Tiny, past the flat
  60 s, and failed its whole source on the deadline instead of being that entry's incomplete output.

### 1.19.1 — 2026-10-02

- The router package's guards: ids are ASCII `[a-z0-9_]+` checked byte by byte, a repeated
  JSON key refuses the manifest or the router config, a seed directory that is a link is refused, router config
  integers are bounded below 9·10^15 in both ports, and the prefetch keys a record by its length-prefixed span texts
  (Swift memo keys are UTF-8 bytes). `bin` / `route_bin` return none for a template outside the group.

### 1.19.0 — 2026-10-02

- The finder router replaces the one-finder-per-group gates (contract C4 v3, C16 v3; § Finder router,
  § Finder router package). `FactFinderGate`, `FactFinderList.entries` / `merged` and `finder_entries` /
  `merged_findings` and the `pair` member are removed; a `kgf-finders-v1` package is refused by name.
- `FactTemplateSelector` routes a record pass by pass (`findPasses`, `findPass`, `route`; `FactSelectorPass`,
  `FactRoutedFinding`); single-model selectors conform through `FactSpanListSelector`. The prefetch's find stage runs
  pass by pass.
- New: `FactSignalQuant` / `signal_byte` (the score byte), `FactRouterConfig`, `FactRouterGroup`,
  `FactFinderRouter` / `route_record`, `record_bytes`; shared vectors `signal_quant_v1.json`,
  `kgf_router_config_v1.json`, `kgf_router_parity_v1.json`, `kgf_finders_v2.json` (replacing `kgf_finders_v1.json`).
- Recipe `kgf-finders-selected-tiny-v2`.

### 1.18.0 — 2026-10-02

- A Bonsai judge hashes its pinned files before its model loads, on every load, both ports (§ Package checks after a
  load). In Swift the file roles are hashed again before the judge is built, which reads them. The check ran after the load, so a reload after an idle unload compiled files it had not
  checked first.

### 1.17.0 — 2026-10-02

- Finder members and judges are charged at a measured peak from `export-receipt.json` (`ModelPackageReceipt`), both
  ports; a package without a valid receipt is refused.
- The judge runs through the runtime manager: `FactJudgeRuntime` / `fact_judge_runtime` (descriptor,
  `RuntimeFactJudge`, `FactJudgeRuntimeBackend`, `FactJudgeBackendRegistry`); `FactJudgePackage` exposes its
  directory, its pinned files and a fresh judge (Swift `freshJudge()`, Rust `loader`).
- A judge's `unavailable` passes on as `unavailable`, so the source waits; every other judge error still fails it.
- Rust reads a judge package without loading its model (the model loads on the judge's first call, a failed load
  kept), as Swift compiles on first call; a member or judge whose measured peak exceeds the process budget is
  refused at activation; a judge's receipt is read once and checked against its pin.
- `ShapedFactExtractor.prefetch` / `endPrefetch`, and the selected extractor's stage-ordered prefetch; ending it
  releases the judge's model (`FactJudge.releaseModel` / `release_model`).
- The Rust Bonsai forward waits for the device every 4 layers: 3,398 MiB to 1,960 MiB at the same scores.

### 1.16.1 — 2026-10-02

The candle Qwen2 load refuses zero or non-dividing head counts.

### 1.16.0 — 2026-10-02

- The export receipt's optional `training_id`, which becomes the Tiny descriptor's checkpoint revision.
- The judge manifest's `schema_version` reads by one integer rule in both ports; the install record is excluded from
  a judge package's file set.
- Package checks after a load (new section).
- The candle engine runs the product's Qwen2 forward with one shared embedding table, prefill waits and no mask
  cache: the measured peak on the 4-bit stand-in fell from 3,637 MiB to 1,466 MiB with identical outputs.

### 1.15.5 — 2026-10-02

- 1.15.4's changelog wording corrected; the Rust judges check `max_tokens` before reading any file, as Swift's do.

### 1.15.4 — 2026-10-02

- `max_tokens` must be an integer literal in both ports (Swift accepted `1024.0` before this); a Bonsai judge built
  directly refuses `max_tokens` outside 1...2047 in both ports.

### 1.15.3 — 2026-10-02

- A Bonsai package states `max_tokens`; both ports refuse a longer judge text with one reason
  (the Rust port scored up to 2,047 / 2,048 tokens where Swift refused over 1,024). The stub takes no `max_tokens`.
- Shared vectors 1.1.0 add `extra_cases` (empty field, control characters, over the limit).
- `make test-one-no-features` runs a Rust crate's tests without its moot-test test-features.

### 1.15.2 — 2026-10-02

- The tokenizer rule holds in both ports (Rust refuses a shared or out-of-Int32 id);
  the CPU path's transient f32 copy is one projection.

### 1.15.1 — 2026-10-02

- Which files each port reads as safetensors (Swift runs the heads as an asset); tensors
  and tokenizer ids are checked (non-finite values, negative, oversized or shared ids refuse the package); the
  trust boundary of a judge package; a Rust model that does not load is `InvalidRequest`; Rust CPU parity.

### 1.15.0 — 2026-10-02

- The two Bonsai model judges, `bonsai-heads-v1` and `bonsai-lora-v1`, in both ports: Swift Core AI on the GPU unit,
  Rust candle in process. See "Judge stage", "Bonsai judges".
- The judge manifest gains `runtime` (`coreai` | `candle`, valid only in the port that runs it) and `files` (role →
  path, every one pinned); a Bonsai judge's `prompt_format` is its own rendering id. The stub takes neither; schema
  stays 2.
- Judge package files are hashed as streams.
- Shared vectors `fact_judge_models_v1.json` and the vendored `bonsai_tokenizer_v1.json`; env-gated P(true) parity
  within 0.01 of the lab, measured per port in "Bonsai vectors".
- Arctic finder member export parity, both ports (`MOOT_ARCTIC_FINDER_MEMBER`): WordPiece ids exact; candle within
  0.01 per label (measured 0.0000018); the Core AI fp16 engine member reaches 0.0124 on fact_arctic (2 of 3,800
  values over 0.01), the lab's own round trip of that export, so its per-label bound is a 0.02 drift alarm and the
  contract's bar stays the gate decisions (CONTRACT C14 2.0.5).

### 1.14.0 — 2026-10-02

- Swift Core AI Tiny reuse feeds the rest of a reused prompt through the asset's optional `extend_b`, in chunks of
  its E; an asset without it keeps the `decode_b` feed. See "Prefix reuse through `extend_b`".
- Rust is unchanged: candle has no reuse, every entry is prefilled in full.
- The interleaved measurement: reuse through `extend_b` is 1.7% faster than a full prefill per prompt (median ratio
  0.982); the 9% sequential gap was the shared GPU's load drifting.
- The `extend_b` load check covers Int32 inputs and logits equal to `decode_b`'s; an asset without the function
  loads it as nil (the v11s asset). The receipt of an asset with `extend_b` must be measured on reused prompts.

### 1.13.0 — 2026-10-02

- The Core AI finder members are the fp16 Neural Engine export: Arctic `main_l512` (Int16 ids, Float16 mask), GLiClass
  `embed_l<L>` + `encode_l<L>` (Float16 mask and pool), outputs padded to 32.
- The Swift Arctic and GLiClass factories take the compute unit at load; members default to the Neural Engine, the
  standalone Arctic package and the pinned GLiClass graph to the GPU. A failed load is retried on the same unit, logged
  and thrown; Core AI's own placement of a graph the unit refuses is unreported, so a stack sample proves placement.

### 1.12.0 — 2026-10-02

- Arctic selector span split, rule `arctic-span-split-v2`: from each start the end is the longest prefix that fits
  (binary search over the cuts next to ASCII whitespace, where the count is monotone, then a downward scan of one
  run). The probe over every prefix length could stop short of it: 56 of 18,088 lab source texts split differently.
- The newline and sentence-stop backoff skips a boundary whose span would be over the budget; the final
  over-budget re-check and its error are gone (every end is counted).
- The span rule version is a constant in both ports and part of both selected-Tiny recipes, so sources extracted
  under the v1 split re-extract.
- `arctic_span_split_v1.json` is replaced by `arctic_span_split_v2.json` (generated from the model lab's reference implementation in `shared/common/spans.py` `split`;
  real Arctic vocab cases at budgets 510, 64 and 7).

### 1.11.0 — 2026-10-01

- NuExtract export receipt, fixed prefill shape and host lifetime (new section). Both engines run one prefill shape
  from the receipt beside the model and refuse a longer prompt with needs-subdivision. Swift no longer pads to the
  next multiple of 128.
- The NuExtract admission charge is the receipt's measured peak in both ports, replacing `installed * 3 + 512 MiB`.
- Core AI Tiny accepts precision `q4` as well as `q8`, read from the receipt.
- The inline host loads once per process: `CoreAINuExtractInlineFactExtractor.unload` is removed and the activation
  pins the package.
- Footprint figures in the section are MiB, `/usr/bin/footprint`'s unit (2026-10-02).
- The engines are handed the shape and never read the receipt. Activation verifies the receipt's hash at load, refuses
  a peak below the installed bytes, and reads only a regular file of at most 64 KiB. Integer fields refuse float
  tokens in both ports, and a repeated key keeps its first value.

### 1.10.0 — 2026-10-01

Combines the entries of two development lines (one to 1.9.0, the other to 1.1.3). The two lines numbered some versions independently, so a version number can appear twice below.

### 1.9.0 — 2026-09-30

Contract 2.0.0 C17. § Judge stage: the judge returns a
confidence and never decides; the candidate's confidence is the judge's (0.5
with no judge); `FactJudgment`, the manifest `threshold` and the
`<template>:judge_discard` reason are removed; the manifest is schema 2 and
the stub table keys are `default_confidence` / `confidence`; only a stored
candidate is judged. Payloads carry `confidence` and `finder_confidence`;
`SelectedFactResult` and `extractSelected` are removed. New § Confidence floor
(`FactConfidenceFloor`, `<template>:below_floor`). The shared vector is
`fact_judge_stage_v2.json`. The parser treats a row whose every asked value is
empty or only Unicode White_Space as "nothing here" (§ per-entry parser);
`fact_parser_v2.json` gains a whitespace-row case per template.

### 1.8.0 — 2026-09-30

Per-entry extractor (contract 2.0.0 C5 v2):
- One Tiny call per finder-list entry, with the text-first prompt. The merged multi-template call and the adaptive split are gone.
- Named per-row refusals (`ungrounded` and `missing_required` replace `ungrounded_or_missing_field`; `invalid_birthday_precision` replaces `invalid_variant_precision`), and per-entry `incomplete_output` and `wrong_key`.
- The P5 whole-word grounding rule, with evidence at the same occurrence.
- Core AI prefix reuse with its measurement, and the Rust full prefill with its evidence.
- The `tiny_prompt_v2` and `fact_parser_v2` vectors.
- The Core AI engine reports a stop token before the JSON closes as `needsSubdivision`, as candle does. Swift `RuntimeFactExtractor.generatePrompt` reports an undecodable raw-output envelope as `malformedResponse`, as Rust does.

### 1.7.0 — 2026-09-30

Contract 2.0.0 C4 v2 and C16. Replaced § Template selection rule with
§ Finder list (per-template gates over the GLiClass, Arctic or pair member,
one deduplicated list ordered by confidence, no top-k; the confidences on the
selected extractor's result; the standalone Arctic package's manifest policy
as its own rule) and § GLiClass template selector with § Two finders (the
`kgf-finders-v1` package, its member manifests, validation families and
recipe; a `gliclass-template-selector-v1` package is refused by name). The
GLiClass runtime reads its shape from `member_manifest.json`. § Template
library v4: integer fields accept an integral float in both ports (Rust
`i64`), as do the finder manifests' integer fields (§ Two finders). New shared vectors `kgf_finders_v1.json`,
`arctic_selector_policy_v1.json` and `template_integer_fields_v1.json`;
`gliclass_selector_v1.json` keeps its rewrite, marker and scoring sections.

### 1.6.0 — 2026-09-30

Added § Template library v4 (contract 2.0.0 C1, C1b, C15 v2): factoid and
fact shapes, `fixed`, `extras` and `slot_map`, load validation with the
schema-version and shape refusals (schema_version 1 no longer loads), fixed
fields in render, parse and the storage guard, the birthday date in `value`,
the v3 payload conversion and its shared vector
`template_v4_conversion_v1.json`, and the package refusals. § Template
projection reads slots; its shared vector is now `template_projection_v2.json`
over templates-v4.

### 1.5.0 — 2026-09-30

Added § Judge stage: the `FactJudge` contract, its insertion in
`SelectedTinyFactExtractor` before deduplication with the
`"<template>:judge_discard"` reason, the `fact_extraction.judge_package`
switch (absent is off with an unchanged execution identity; invalid, or
without `selector_package`, turns extraction off), the `judge_manifest.json`
rules, the test-only `stub-judge-v1` judge and the shared vector
`fact_judge_stage_v1.json`.

### 1.4.1 — 2026-09-30

Arctic selector span split: literal special-token text in the source is
ordinary text in both ports. The Rust selector loads `tokenizer.json` with
`encode_special_tokens` on, as Swift `WordPieceTokenizer` has no added-token
matching; `arctic_span_split_v1.json` gains three cases that pin it.

### 1.4.0 — 2026-09-29

Added § Template projection (CONTRACT C15): the `projection` block on every
template definition, its rule, load validation with the four
`FactTemplateLibraryError` projection cases, and the shared vector
`template_projection_v1.json`. The hardcoded projection switch is gone; the
projection, canonical-value and storage-guard entry points take the template
library, the canonical value is optional, and the guard requires the
payload's library digest (GeniusLocusKit restarts an unsettled typed
checkpoint staged under another library). Added
`SelectorTemplatePackage.installedLibrary` / `installed_template_library`,
which refuse a package the Arctic or GLiClass selector would refuse.

### 1.3.0 — 2026-09-29

Added the GLiClass template selector: package manifest and validation rules,
the `<<` rewrite, and architecture dispatch from `selector_package`. Added the
template selection rule with the selector's threshold and top-k (the Arctic
manifest may carry both). A GLiClass package's templates may carry
variants; the selector selects against the library with variants removed, and
a birthday without a variant is valid at any birthday precision. Specified the GLiClass runtime parity: package
shape, the exact reserved markers with `reservedMarker`, HF added-token
handling, Swift windowing and max-pooling, and temperature. Added the shared
vectors `gliclass_prompt_ids_v1.json` and `gliclass_selector_v1.json`, and the
tokenizer fixture.

### 1.2.0 — 2026-09-29

Specified the Arctic selector span split. The Rust port follows the Swift rule:
the budget is 1...510 with no clamping, the boundaries are ASCII `.!?` before
whitespace plus `\n`, and the window comes from a scalar binary search.


### 1.1.3 — 2026-09-28

A speaker-labelled direct clause produces factual modality attributed to the
speaker; quoted modality is reserved for a supplied attribution with no speaker
label. Both ports apply this rule.

### 1.1.2 — 2026-09-28

Removed links to private lab records and lab/test commentary; the contract text is unchanged.

### 1.1.1 — 2026-09-28

State that a template fact's deterministic ID changes with the payload bit,
and that a selector package without bits is refused until rebuilt.

### 1.1.0 — 2026-09-28

Template library bits (ADR-037): the required definition `bit`, load
validation and `FactTemplateLibraryError`, `validate(recordedBits:)`, the
optional `FactTemplatePayload.bit`, `FactExtractor.templateLibrary`, and the
shared `template_bits_v1.json` vector. Both ports.

### 1.0.4 — 2026-09-23

Persist valid facts independently of rejected siblings and keep bounded
rejection reason counts.

### 1.0.3 — 2026-09-23

Document v4 timestamp-wrapper and explicit local alias matching with original
evidence spans and bounded rejection diagnostics.

### 1.0.2 — 2026-09-23

Document bounded per-shape NuExtract 2 prompts and shared budget, coverage and failure semantics.


### 1.0.1 — 2026-09-23

Normalize NuExtract 2 JSON template punctuation across hosts and identify the changed prompt as `nuextract2-fact-values-v3`.

Correct the active native recipe to two literal values plus source-clause
validation; document typed malformed-output handling and complete-only publication.

### 1.0.0 — 2026-09-23

Create the current contract from implemented qualification, shared native-runtime,
shaped extraction and canonical-publication behavior.

## 8.2.0 -- 2026-11-12

- 2026-11-12 — agent-ab5e334ca3efd06a1 (S-477, R-347 item 2, as the commits cite): FactExtractionKit gains the finder loop in both ports (Swift FactFinderLoop, Rust fact_finder_loop), its parameters read from a package's pinned finder_loop.json; not switched on. SPEC and INTERFACE § Finder loop. The finder package and Tiny-over-mootai tests move to the integration group, bodies unchanged.

## 8.2.0 -- 2026-11-12

- 2026-11-12 — agent-a9128f0840d654d6b (no K or R id; Doc-Level patch): FACTEXTRACTIONKIT_SPEC lines that name ai-model-lab and finder-package files carry the external marker (moot #3901), so the landing file-name report skips them. Marker-only change; the text is unchanged.
## 8.2.1 -- 2026-11-12

- 2026-11-12 — agent-a18226d63e359a5ad (S-485, R-347): FactExtractionKit Swift Arctic selector. A nil standalone Arctic main graph now throws unsupportedPackage; a nil finder-member graph stays assetMismatch. SPEC and INTERFACE state both. Swift only, as S-485 item 4 settles (the Rust selectors load through candle and have no nil graph). Public surface: the typed failure for a nil standalone main changes from assetMismatch to unsupportedPackage (the SPEC rule, previously unimplemented in Swift).

## 8.3.0 -- 2026-11-12

- 2026-11-12 — agent-a15b7a32dbf89d501 (S-464, S-475, S-476, S-494, R-316): FactExtractionKit gains the cross-encoder judge, architecture `cross-encoder-judge-v1`, on Core AI (Swift) and candle (Rust). Each claim gets one P(true): the span is packed into premise chunks of at most 400 tokens and the judge takes the maximum over the chunks, rendered as `cross-encoder-nli-chunkmax-v1`. A claim that leaves no premise token in `max_tokens` is refused before any model work. A DeBERTa-v2 `config.json` and its `id2label` entailment column are checked at package load; Rust applies the softmax. The manifest stays schema 2 and defines no `threshold` or `provisional` field. SPEC and INTERFACE take a minor bump under their `Doc-Level` trailers.
- 2026-11-12 — agent-abd5f358479007859 (no K or R id cited): FactExtractionKit's SPEC § Receipt says every model judge package names its export-receipt.json, the cross-encoder judges included, as the judge runtime already requires in both ports. The finder and judge tests get explicit types so the type checker does not search overloads; their assertions are unchanged.

## 8.3.0 -- 2026-11-12

- 2026-11-12 — agent-ada476ebdcdc756f7 (no K or R id cited): FactExtractionKit SPEC and INTERFACE: external markers on the cross-encoder judge's package-file lines, so the landed file-name check skips them; the receipt paragraph says the lab has no measured run for a cross-encoder judge, so its packages carry no export receipt and activation refuses them assetMismatch.

## 8.4.0 -- 2026-11-12

- 2026-11-12 — agent-af3b622a31916081c (S-477, R-347 item 2): the finder loop's pinned vectors and parameters move to the ai-model-lab handover at c49590de, where pattern is an extractor kind; the SHA-256 pins in both ports and the parameters file (now finder_loop_params_r5.json) follow.

## 8.4.1 -- 2026-11-13

- 2026-11-12 — agent-a4d800c4fb9bec02f (S-456): the FactExtractionKit cross-encoder judge and finder-loop vector tests that read committed fixtures or write real packages move to the integration group in both ports (14 Swift and 20 Rust judge tests, 2 Swift and 2 Rust finder-loop tests); claimEscapesAsPythonEnsureASCII and the other finder-loop unit tests stay unit; the SPEC's two sentences name the integration group; test bodies unchanged apart from a Self. qualifier.

## 9.0.0 -- 2026-11-15

- agent-a450e0328001273b6: FactExtractionKit: commit the judge release candidate's reference vectors and the chunkmax-v2 edges fixture, so both ports test the shipped rendering (Removed: trait CrossEncoderLogits (packages/kits/FactExtractionKit/rust-providers/src/cross_encoder_judge.rs), fn entailment_index (packages/kits/FactExtractionKit/rust-providers/src/cross_encoder_judge.rs), struct CandleCrossEncoder (packages/kits/FactExtractionKit/rust-providers/src/cross_encoder_judge.rs), fn entailment_probability (packages/kits/FactExtractionKit/rust-providers/src/cross_encoder_judge_text.rs); Changed: let promptFormat (packages/kits/FactExtractionKit/Sources/FactExtractionKitProviders/CrossEncoderJudge.swift), fn new (packages/kits/FactExtractionKit/rust-providers/src/cross_encoder_judge.rs), fn split_sentences (packages/kits/FactExtractionKit/rust-providers/src/cross_encoder_judge_text.rs), fn padded_feed (packages/kits/FactExtractionKit/rust-providers/src/cross_encoder_judge_text.rs); Added: init init (packages/kits/FactExtractionKit/Sources/FactExtractionKitProviders/CrossEncoderJudge.swift), enum CrossEncoderJudgeMath (packages/kits/FactExtractionKit/Sources/FactExtractionKitProviders/CrossEncoderJudgeMath.swift), func rung (packages/kits/FactExtractionKit/Sources/FactExtractionKitProviders/CrossEncoderJudgeMath.swift), func probability (packages/kits/FactExtractionKit/Sources/FactExtractionKitProviders/CrossEncoderJudgeMath.swift), enum CrossEncoderPromptFormat (packages/kits/FactExtractionKit/Sources/FactExtractionKitProviders/CrossEncoderPromptFormat.swift), let crossEncoderV2Architecture (packages/kits/FactExtractionKit/Sources/FactExtractionKitProviders/FactJudgePackage.swift), let onnxRuntime (packages/kits/FactExtractionKit/Sources/FactExtractionKitProviders/FactJudgePackage.swift), const CROSS_ENCODER_PROMPT_FORMAT_V2 (packages/kits/FactExtractionKit/rust-providers/src/cross_encoder_judge_text.rs), enum CrossEncoderPromptFormat (packages/kits/FactExtractionKit/rust-providers/src/cross_encoder_prompt_format.rs), trait CrossEncoderScorer (packages/kits/FactExtractionKit/rust-providers/src/cross_encoder_scorer.rs), const NOT_THE_JUDGE_SIGNATURE (packages/kits/FactExtractionKit/rust-providers/src/cross_encoder_session_signature.rs), fn check_session_signature (packages/kits/FactExtractionKit/rust-providers/src/cross_encoder_session_signature.rs), const CROSS_ENCODER_V2_ARCHITECTURE (packages/kits/FactExtractionKit/rust-providers/src/fact_judge_package.rs), const JUDGE_RUNTIME_ONNX (packages/kits/FactExtractionKit/rust-providers/src/fact_judge_package.rs), mod cross_encoder_prompt_format (packages/kits/FactExtractionKit/rust-providers/src/lib.rs), mod cross_encoder_scorer (packages/kits/FactExtractionKit/rust-providers/src/lib.rs), mod cross_encoder_session_signature (packages/kits/FactExtractionKit/rust-providers/src/lib.rs), mod onnx_cross_encoder (packages/kits/FactExtractionKit/rust-providers/src/lib.rs), struct OnnxCrossEncoder (packages/kits/FactExtractionKit/rust-providers/src/onnx_cross_encoder.rs))

## 10.0.0 -- 2026-11-16

- agent-a47b5750caf6a62e3: FactExtractionKit: source-named unit tests for CrossEncoderJudgeMath, CrossEncoderPromptFormat and the judge's format-and-rungs init (Swift), and for CrossEncoderPromptFormat's id and cut_line (Rust) (Removed: init init (packages/kits/FactExtractionKit/Sources/FactExtractionKitProviders/CrossEncoderJudge.swift), fn id (packages/kits/FactExtractionKit/rust-providers/src/cross_encoder_prompt_format.rs))
- 2026-11-15 — mootai-ort-path-spec (no K or R id): MOOTX01_CLI_SPEC, FACTEXTRACTIONKIT_SPEC and INTERFACE, and ONNXRUNTIMELIB_INTERFACE document the Rust mootai child's ONNX Runtime library path step, and the MultiEstateMount test citations follow the tests into the integration target.

## 10.0.1 -- 2026-11-16

- 2026-11-16 — agent-a7d377d1de8492141 (no K or R id): FactExtractionKit judge activation: each shipped cross-encoder judge package is checked through the activation descriptor by the validation group (charge equals the receipt's peak; peak at least the installed bytes); FACTEXTRACTIONKIT_SPEC § Measured-peak receipts of finder members and judges states that receipt, its text landing with fek-activation-spec.
- 2026-11-16 — fek-activation-spec (no K or R id): FACTEXTRACTIONKIT_SPEC § Measured-peak receipts of finder members and judges: the shipped int4 cross-encoder judge packages carry export-receipt.json and pass activation; the receipt is the larger of the footprint peak and the installed bytes; patch to the SPEC text, the public twin matches.

## 10.1.0 -- 2026-11-19

- 2026-11-19 — agent-abdf760896a834e79 (S-665, S-667; requests #35467, #35726): FactExtractionKit's start_chip tests now read the load's unit through CoreAIModelLoad.modelStandIn (the requested unit, not a copy), pin that a stub judge with start_chip "tpu" loads, and gate the gpu and absent-chip load expectations on the platform. Tests only; no product behaviour changes.
- 2026-11-19 — fek-judge-start-chip-spec (S-665, S-667, S-644; requests #35467, #35726): FACTEXTRACTIONKIT_SPEC states the compute ladder for the cross-encoder judge's start_chip preference (a GPU-first process moves a neural_engine preference to the GPU) and adds a Known-gaps row for the start_chip port divergence (Rust ignores the key; Swift refuses an invalid value on a model judge). Doc-Level minor per the commit trailers; the corrections are judged patch-class (VERSIONING.md 3.3), and the promoted level is already minor. The row's "no judge loads in both ports" claim and its missing R-159 item 10 id are open with Orc-Moot.

## 10.2.0 -- 2026-11-21

- 2026-11-20 — landed-doc-names: Lines that refer to records kept outside this repository carry an external marker in the analysis documents and in one FactExtractionKit specification row. The wording of each requirement is unchanged.
- 2026-11-20 — agent-a980769b75f142623: The Rust judge package load now refuses a model judge whose manifest names a start_chip other than gpu, neural_engine or cpu, at the point and with the text the Swift port uses; a manifest that names no start_chip, and the stub judge, are unchanged. Rust still picks no compute unit from the key. The FactExtractionKit interface document states the refusal as the same in both ports and says that only Swift's Core AI cross-encoder loads prefer the unit.

## 11.0.0 -- 2026-11-28

- ponqqprqzwyttmosqzqqqmvsprsyptkp: FactExtractionKit: Arctic span ceiling 2046, standalone selector 512-id guard in Rust, training_id renamed weights_id, two Swift warnings cleared
- lnlwktsxwuvzpomoluvwnwozxtkytquu: squash zone/FactExtractionKit
- zylzlwknvytulsvowmnksklxuxplqxym: squash zone/FactExtractionKit

## 12.0.0 -- 2026-12-09

- qltuytrmkltqrmsnowmtquzlrykvxxus: land qltuytrmkltqrmsnowmtquzlrykvxxus (zone/orc)
- mntrkmyzxuntrzrrnvlszkzusunkqrux: land mntrkmyzxuntrzrrnvlszkzusunkqrux (zone/FactExtractionKit)
- uzxmtrolmzvpqkykzmswplyqzrmztwnn: land uzxmtrolmzvpqkykzmswplyqzrmztwnn (zone/FactExtractionKit)
- oxorxunslkzquxwyvsrtspvmtoosxuyo: land oxorxunslkzquxwyvsrtspvmtoosxuyo (zone/FactExtractionKit)
- wwuprslxqnnvvtnutmptmmmyvtslkzws: land wwuprslxqnnvvtnutmptmmmyvtslkzws (zone/FactExtractionKit)
- vrswtoysykzzxkwyuqmuqzzulvwuvpqu: land vrswtoysykzzxkwyuqmuqzzulvwuvpqu (zone/FactExtractionKit)
- xrltwmlwtkvwoovxlosxuuozrukywurt: land xrltwmlwtkvwoovxlosxuuozrukywurt (zone/FactExtractionKit)
- wutmxpulrrrsvkwxxoslttunntyoqnyy: land wutmxpulrrrsvkwxxoslttunntyoqnyy (FactExtractionKit)

## 12.0.1 -- 2026-12-10

- rqutprmpnrunmymltxyuvmomlutlrsyu: docs: FACTEXTRACTIONKIT_SPEC and FACTEXTRACTIONKIT_INTERFACE describe the fp16 Core AI cross-encoder judges (J-v23 fp16 and J-v24 fp16 on coreai, hi/lo embed form read from the asset's inputs, no default_switch) and the GLiClass embed's two input forms (Int32 off the Neural Engine, Float16 hi/lo on it). Doc-Level: minor

## 12.0.2 -- 2026-12-11

- qzzvnrrusnwnqrkrxqyzzqqswmuqkouz: squash zone/orc

## 12.0.3 -- 2026-12-11

- nlnqzuuytkrxnxpssxkrtkztymxoxwwq: squash zone/orc

## 12.0.4 -- 2026-12-11

- swoxtmtvmlnyoqrvmmvpvlxolmpsypus: docs: FactExtractionKit Arctic members read Int16 input_ids or Float16 input_hi/input_lo per length; a wrong-form finder member graph fails the load as assetMismatch (SPEC :1246 closes qrsvvtmm#1); Rust refuses a Core AI Arctic member folder as unsupportedPackage; the fp16 live check reports the load path. LocusKit INTERFACE: Swift verbs and store writes take a required now; Rust _at forms and the staged clockless list as the code has them; SPEC I-6 states the DrawerStore trait defaults return DatabaseUnavailable (zxxtvvrr#1 SPEC half). CROSSENCODER_SPEC names the two-asset packer.

## 12.0.5 -- 2026-12-11

- lpwvoqkwutpurxxznusrqzwrkruunqlz: docs(orc): FACTEXTRACTIONKIT_SPEC states the Arctic finder member's one tokenizer file (Swift: exactly one of vocab.txt or the pinned XLM-R tokenizer.json; both, neither or an unpinned tokenizer.json refused as an invalid Arctic finder member), the XLM-R member's span rules, and the cross-port tokenizer.json difference in Known gaps; ADR 0027 records why. Answers the two SPEC FIX-FORWARD lines of d9fc62dbd8. Doc-Level: minor.

## 12.0.6 -- 2026-12-12

- upsvysrxqqltkokpwustqsxzmkspptvx: land upsvysrxqqltkokpwustqsxzmkspptvx (orc)

## 12.0.7 -- 2026-12-12

- skxqxkzylwvkmpwoptwkzuzzrrvprylu: orc: jin.toml caller_env gains SWIFT_TEST_ARGS, CARGO_TEST_ARGS and NO_TEST_FEATURES on the 154 checks that run make test-one through scripts/moot-test (it reads them at moot-test:44,45,233), so a stray value in the caller's environment is part of the key and a narrowed run never answers for a full one (creator #64551, FactExtractionKit #64526). Existing caller_env lists keep their names. The 28 tooling self-test checks, which drive moot-test with fake runners, are unchanged. Doc-Level: none

## 13.0.0 -- 2026-12-12

- rqxmpvzwyyxsxlnltrqtruumyvkmntmx: FactExtractionKit (scorecard-deps batch): candle 0.11.1, GLiClass and Arctic fp16 finder members, FGW-v1 text features. - fek-candle-0-11-r: candle-core, candle-nn and candle-transformers move from =0.9.2 to =0.11.1 (the macOS metal pins too), with the root Cargo.lock regenerated, so zip 7 can leave the lock once the other candle zones land (security fix-forward). No source call site changed. Pinned results hold: nuextract_qwen2_parity is bit-equal, and judge conformance :206 and :228 pass. The bonsai-heads product scores moved by at most 1.53e-7 on 13 of 22 rows (worst lab gap 1.02521e-5 to 1.02932e-5, bar 0.01); Orc ruled this is not a moved pin. nuextract_fixed_shape_live and the bonsai CPU test have no run on 0.11.1 here and go to validation. - fek-finder-fp16-part2: the fp16 Core AI GLiClass members FGE-v1, FGB-v5 and FGL-v3 load and score; each live gap equals its receipt (0.0097, 0.0179, 0.0361), reported and not gated. The embed inputs move to GliclassWindowInputs+EmbedInputs, with a table test covering both input forms. - fek-fgw-v1-text-features: a GLiClass member may score over its text features (FGW-v1). member_manifest text_features; encode text_mask; the last label span ends at <<SEP>>; boundary, marker and pad ids come from the member tokenizer.json; Swift reads Metaspace BPE through an exact JSON reader; Rust gains the cross-attn head and text projector. Swift FGW-v1 parity is 0.0294, equal to the lab's own fp16 figure, reported and not gated. - fek-fgw-v1-boundary-refusal: package load reads each GLiClass seed member's tokenizer.json and refuses a finder label text holding its boundary tokens as invalid finder labels; kgf_finders_v2 grows from 88 to 92 cases. - fek-fgw-v1-rust-parity: Rust cross-attn on the candle FGW-v1 router package; max gap 9.5e-6 (fact) and 6.7e-6 (factoid) over 198 spans, ids equal. - fek-finder-fp16-part3 (FAL-v8): the Arctic fp16 member FAL-v8 at L512 and L2048 on the Neural Engine; the live test prints its export receipt (measured_peak_bytes 282805615, vs_lab 0.0457); 0 of 698 spans overflow. FIX-FORWARD: Cargo.lock:4044 (sev 3: winapi-util's windows-sys edge moved 0.48.0 to 0.61.2, which candle 0.11.1 does not need) FIX-FORWARD: docs/reference/FACTEXTRACTIONKIT_INTERFACE.md:817-821 (sev 2, boundary, no consumer: NuExtractQwen2 from_gguf and forward take candle-core types, now 0.11.1; the INTERFACE names no version) FIX-FORWARD: packages/kits/FactExtractionKit/Tests/Integration/FactExtractionKitIntegrationTests/GliclassFP16LiveIntegrationTests.swift (sev 2, evidence-missing: no test runs CoreAIRuntimeClassifierFactory.load(descriptor:) or the activation receipt charge on the fp16 GLiClass folders) FIX-FORWARD: packages/kits/FactExtractionKit/Tests/Integration/FactExtractionKitIntegrationTests/ArcticFP16LiveIntegrationTests.swift:48 (sev 2, evidence-missing, boundary: no live run of CoreAIArcticSelectorFactory.load(descriptor:) or the activation charge on the fp16 Arctic member) FIX-FORWARD: packages/kits/FactExtractionKit/Sources/FactExtractionKitProviders/GliclassEncodeInputs.swift:12 (sev 2, boundary: the encode-input refusal is a bare assetMismatch and does not name the declared and expected inputs, as the GLiClass graph row says; RuntimeFailure carries no payload) FIX-FORWARD: packages/kits/FactExtractionKit/Sources/FactExtractionKitProviders/GliclassPromptTokens.swift:17 (sev 2: a repeated <<LABEL>> or <<SEP>> in added_tokens is accepted in Swift and refused in Rust, tokenizer_file.rs:81-85; package load now reaches it) FIX-FORWARD: packages/kits/FactExtractionKit/rust-providers/tests/gliclass_selector_export_parity.rs:150-153,186-194 (sev 2: nothing asserts spans_scored > 0) FIX-FORWARD: packages/kits/FactExtractionKit/rust-providers/tests/gliclass_selector_export_parity.rs:50-52,69-84,150-153 (sev 3: the router_reference.json branch and its over-length skip never run, because the member reference.json governs per Orc #64139; delete them) FIX-FORWARD: packages/kits/FactExtractionKit/rust-providers/tests/gliclass_selector_export_parity.rs:18-84 (sev 3: the loaders belong in tests/support/) FIX-FORWARD: packages/kits/FactExtractionKit/rust-providers/src/gliclass_runtime/gliclass_runtime_shape.rs:22 (sev 3: member_manifest can be pub(crate); for_package goes once AriaMcpKit moves off it) FIX-FORWARD: packages/kits/FactExtractionKit/rust-providers/src/gliclass_runtime/package_shape_config_tests.rs:33-43 (sev 3: the single-use scorer_contract_row! becomes a row in the pairing table) FIX-FORWARD: packages/kits/FactExtractionKit/rust-providers/src/gliclass_runtime/label_window.rs:23 (sev 3: no Rust unit test for the text-features last span or the text mask at gliclass_window_scorer_for_candle_gliclass_scorer.rs:27-35) FIX-FORWARD: packages/kits/FactExtractionKit/rust-providers/src/fact_finders/gliclass_member_boundaries.rs:9 (sev 3: inline contains; widen reserved_marker to take a marker list, as Swift's reservedMarker(in:among:)) FIX-FORWARD: packages/kits/FactExtractionKit/rust-providers/src/fact_finders/gliclass_member_boundaries.rs:1 (sev 3: name the file after its function) FIX-FORWARD: packages/kits/FactExtractionKit/Tests/FactExtractionKitTests/FactFinderPackageConformanceTests.swift:179 (sev 3: the file is at 266 lines; move the boundary test to FactFinderPackageConformanceTests+GliclassBoundaries.swift) FIX-FORWARD: packages/kits/FactExtractionKit/Tests/FactExtractionKitTests/GliclassWindowInputsFormTests.swift (sev 3: it borrows ArcticIDFormTests.Read and read from another suite's file; move them to the shared setup file) FIX-FORWARD: packages/kits/FactExtractionKit/Tests/Integration/FactExtractionKitIntegrationTests/ArcticFP16LiveIntegrationTests.swift:117 (sev 3: move reportReceipt into ArcticFP16LiveIntegrationTests+Receipt.swift) Docs seat: FACTEXTRACTIONKIT_SPEC :761, :763 and :1867-1868 and AGENTS.md:171 still name candle 0.9.2; AGENTS.md:113 names the deleted GliclassScorerCheck.swift; INTERFACE needs a minor update for the FGW-v1 text-features surface. Doc-Level: none

## 14.0.0 -- 2026-12-14

- nzmqzklqouzpuusnovttomtmrvusztqy: land nzmqzklqouzpuusnovttomtmrvusztqy (orc)
- yyrmrltkwyvuvnxzrqptnmtxplovvxnr: land yyrmrltkwyvuvnxzrqptnmtxplovvxnr (orc)
- wurppvwnslznywmvulkmrtspsmzvyktw: land wurppvwnslznywmvulkmrtspsmzvyktw (orc)
- oykymltnmorslknrmosxwtomtpmsxkty: land oykymltnmorslknrmosxwtomtpmsxkty (orc)
- olynvlqrkqxokywwrxukztnovtvkmzkm: orc: FACTEXTRACTIONKIT_SPEC standalone Arctic selector runtime-failure table in both ports
- uqnurmkknkymnwkvxkszzkqwukytmmnu: land uqnurmkknkymnwkvxkszzkqwukytmmnu (orc)
- ovwvotmnqppxuxzkvrzlkntzxnpmyvsl: land ovwvotmnqppxuxzkvrzlkntzxnpmyvsl (FactExtractionKit)
- xqwlxwwrmrwyvzwyuwqkwnmmqqslkotz: orc: designer spec lines for the ONNX and Core AI model loads. CORPUSKIT_SPEC 12.2: the Swift span encoder takes the two-asset fp16 hi/lo Core AI form when both assets are present. ONNXRUNTIMELIB_SPEC 7 follows what tooling-ort-in-release shipped: lib/ holds only the runtime's shared libraries, notices ship in lib/, the writer is mootx01 models ort-library run as the installing user. MODELRUNTIMEKIT_SPEC names the LLMLingua window boundary ids (mBERT 101/102/0, XLM-R 3/3/3). FACTEXTRACTIONKIT_SPEC: the Rust ONNX GLiClass finder member (runtime gliclass-onnx, Float16 base-64 id planes, attention_mask, host-built label_pool, first label-count logits columns) and the GLiClass parity line (own_reference gated at 0.01, lab probabilities reported). Doc-Level: minor
- lvnuxpxusypkqqvytsutsqmtqpptnzok: FactExtractionKit: Rust runs the Arctic and GLiClass finder members in their ONNX form
- wtsputuvnkxyruqvywxkrpnnxzqzpsnt: FactExtractionKit: GLiClass members routed by their own runtime; ONNX member refusals typed per spec
- wunmptzrpvuxvspnlllklnvqynwvzmrx: land wunmptzrpvuxvspnlllklnvqynwvzmrx (orc)
- oworpnovnuxmspzutxzrvrlmxwtstvrk: Root install.sh and install.ps1 refuse a release archive whose lib/ holds an unsafe symlink (absolute, escaping, resolving to a directory, newline in the target in sh, or lib/ itself a link), checked right after unpacking and before anything is copied; in-tree and dangling in-tree links are kept. New Jin check orc-root-install-lib-links-unit (install-lib-links-selftest.sh, 29 passed, receipt e21dc8f8a0d20e5c, also under dash); install.ps1 not run (no pwsh). FACTEXTRACTIONKIT_SPEC: a single-length finder package whose receipt says parity.within_bar false loads and reports its gap beside parity.own_reference.max_abs, gating nothing; true or absent stays gated at 0.01; the multi-length Arctic form stays gated (ADR 0037). ESTATEENCRYPTION_SPEC: rusqlite 0.44 sets extended codes before the open, 0.31 only after. Doc-Level: minor. FIX-FORWARD: install.ps1 Test-OrtLibLinkTarget sev 3: a newline in a link target is not refused (sh refuses it); follows tooling-ort-link-followups. FIX-FORWARD: install.ps1 Assert-OrtLibLinks sev 3: a dangling lib link makes Test-Path false and is not refused. FIX-FORWARD: install.sh low: links are checked after tar -xzf; a member could be written through an earlier link in the same archive. FIX-FORWARD: install.sh:427 share/ cp -R copies links unchecked (same class).
- klkwlvsqxnqurxzxpomltxkzqkyupqvo: land klkwlvsqxnqurxzxpomltxkzqkyupqvo (orc)
- zvwtzvrznxxvuzsvzqvumokltlzpptyr: Specs: a Core AI rung's load is the model open plus the functions the loader takes before it returns; the engine guard covers all of it (a purge at either is cleared and loaded once more), and a function load that throws fails its rung like a failed open (MODELRUNTIMEKIT_SPEC The compute ladder, CORPUSKIT_SPEC The Neural Engine rule, FACTEXTRACTIONKIT_SPEC The compute ladder). jin.toml: corpus-kit-providers-integration passes MOOT_CEM_ONNX_DIR and MOOT_CEM_VOCAB through to CorpusKit's CEM three-plane live test. Doc-Level: minor
- zymuxulpqnkrokvrmwuwrvptvlmrvpro: land zymuxulpqnkrokvrmwuwrvptvlmrvpro (orc)
- mvlztunloywrsvqwlwmovqqoyqrsklsk: land mvlztunloywrsvqwlwmovqqoyqrsklsk (FactExtractionKit)
- vozmqwkvswxqrqyytkmowkltstzlmspu: land vozmqwkvswxqrqyytkmowkltstzlmspu (FactExtractionKit)
- rulvnlwrtysuunwzrszlspwmlqysvyzz: orc: M8 lattice spec text, jin.toml drops MOOT_LATTICE_FP32_COREAI_ASSET and adds the four ServingLib checks, ADR 0040 plugin-repo policy files, M6 one catalog source spec (ADR 0041), the Rust ONNX standalone Arctic selector spec (ADR 0042), and SERVINGLIB_SPEC for the Swift package (sections 3, 4, 5, 7, 11)
- mwprrzxmrvkyvtumvnvvvompkywzwmwu: orc: specs for M4 and M5. ADR 0043 and FACTEXTRACTIONKIT_SPEC/INTERFACE let Rust run cross-encoder-judge-v2 on onnx (split-plane f16 inputs, logits output, support_index), v1 int64/p_true stays; ADR 0042 tense fixed (candle standalone selector stays until the ONNX loader lands); ADR 0044 and SUBSTRATEKERNEL_SPEC 5.10 byte-salt HKDF-SHA256; SERVINGLIB_SPEC 3, 4, 9, 11
- txkwlokzouprqyqpspopvnqwsmouqkzu: FactExtractionKit: the candle form of the Arctic finder member leaves (fek-candle-finders-out, Orc-Moot #68283, M8, ADR 0030; landing set candle-arctic-member with AriaMcpKit amk-arctic-candle-member-out and mootx01 mx-arctic-candle-member-fixtures). arctic-finder-member-v1 loads only the ONNX member (parity receipts FAS-v4, FAL-v8, FAW-v3 in 4bd6c3ddc3); a member folder without model.onnx is refused as assetMismatch. Removed: CandleArcticSelector::load_member, ArcticMemberForm and arctic_member_form, the member branches of the candle selector config and weights, arctic_placement_request, Manifest.temperature (always 1.0 without load_member), with their tests. Kept by the order's keep rule: the standalone arctic-cls-multihead-v1 candle selector (no ONNX twin) and the candle GLiClass engine and gliclass-candle route (FGW-v1 has no own-reference parity receipt). NuExtract candle untouched. Cargo.toml and Cargo.lock unchanged. Rider (FIX-FORWARD from rxmkuywp): the standalone Swift Arctic selector reads its graph inputs through ArcticIDForm.standalone and refuses anything but input_ids and attention_mask as Int32 [1, length] with assetMismatch; Swift only, Rust has no Core AI graph inputs. G4 PASS 51b4e8ca24.
- wyzpovztwlrytkksvltwqkyommmokolu: orc: FACTEXTRACTIONKIT_SPEC describes set candle-arctic-member as published: Rust loads an Arctic finder member only on the ONNX form and refuses a member folder without model.onnx as assetMismatch; the member files table, config.json lines, fp16 paragraph and Known gaps rows lose the candle form. Docs only.
- uoqknuxulpkunrvywwzpwxwvkvpzskpx: FactExtractionKit M8/M4: GLiClass candle out (set gliclass-candle-out); standalone Arctic selector ONNX loader (OnnxArcticSelector, float16 split planes) with its review fixes; JM-v2 cross-encoder judge loads on ONNX Runtime; no-candle build receipts. FIX-FORWARD: FactExtractionKit INTERFACE wording for OnnxArcticSelector/OnnxArcticMember, the JM-v2 ONNX load and the GLiClass candle-out (Doc-Level major) follows in the zone's next squash as a docs request.
- omytmqttukwotsopksrtsrvomvommpmm: orc: designer specs, jin.toml and SDK.MD for M4, M5, M8 and the db.key race, on develop 8a2f8fdc60. jin.toml: fact-extraction-kit-providers-integration stops passing MOOT_GLICLASS_CANDLE_MEMBER and passes MOOT_ARCTIC_ONNX_SELECTOR and MOOT_CROSS_ENCODER_JUDGE_V24_ONNX; the four ServingLib checks also cover SubstrateKernel, IntellectusLib and SubstrateTypes (fixes Nagatha spkuxrstowuwpzqkxuwqwwysktqnlqto#1); EstateEncryption's harness lane gets three checks, swift-EstateEncryption-harness-unit and -harness-zone (--traits HarnessKeyfile) and estate-encryption-harness-unit (--features harness-keyfile), since make test-one never reaches the Swift or Rust runner on a Jin team (EstateEncryption #69361). Designer specs: FACTEXTRACTIONKIT_SPEC Rust GLiClass members on ONNX only, standalone selector head order from the manifest (ADR 0045), v2 judge token-id refusal; SERVINGLIB_SPEC 3, 4, 11; ADR 0046 and PERSISTENCEKIT_SPEC ensure_install_key through EstateEncryption custody; ESTATEENCRYPTION_SPEC 8.6 step 4 and 8.5 load adopt a backup folder a racing first starter made after one more check, 8.3 and 8.7 in line (ADR 0047), SPEC 10 and INTERFACE test commands as jin.toml runs them; CROSSENCODER SPEC and INTERFACE without the candle pair scorer, manifests apple and onnx only; ENCODER_MODEL_PACKAGING Rust packages are the ONNX exports; LOOPBACKHTTP_SPEC 8 socket code Unix only. SDK.MD lists ServingLib under moot-system. Doc-Level: major
- ntksvsllqzuyskpqsmnloqsnkvtnzssn: FactExtractionKit: ONNX finder members in every build, weights-file and inputs/id_split checks; standalone selector reads head order from the manifest
- vrsvvvokqzpyzvqlrnrkymqwkvsznuvz: FactExtractionKit SPEC and INTERFACE: the Rust standalone Arctic selector runs on OnnxArcticSelector only; CandleArcticSelector, graph_length and padded_inputs leave the interface; OnnxArcticMember and the arctic_selector exports are listed; the candle Known gaps row closes.
- qrmskwsvmpvyqxxotyoykomrvuxmlpln: FactExtractionKit: public selector admission check, required selector receipt, test-support builders
- qkntzrluppsoxtvtnowrtlltvqomsqst: orc: FACTEXTRACTIONKIT_INTERFACE lists onnx_arctic_selector_files and the test-support module (model_naming_weights, onnx_protobuf, OnnxSelectorFolder) and drops the stale candle label on gliclass_runtime; jin.toml aria-mcp-integration passes ORT_DYLIB_PATH through so AriaMcpKit's ORT-gated real-selector contract test runs when ONNX Runtime is set.
- tstkoyklvlppotsuroxspztwppovzmxp: land tstkoyklvlppotsuroxspztwppovzmxp (FactExtractionKit)
- xvnwlqqowummktyqpsvrspmluouvmusz: orc: specs after serve-through. ADR 0048: no package re-exports ServingLib's types; ARIA_MCP_INTERFACE 2.2, 2.3, 13.4, 14.1, 14.2.1, 14.5, 15.1, 15.2 and MOOTINTENTKIT_SPEC 3 name ServingLib as the home of the moved types. ADR 0049: ServingLib keeps the ProviderVersionVector type and the host owns its values (SERVINGLIB_SPEC 4 item 6, 5). ADR 0050: ServingLib's loopback_host_vectors.json is the source of the Host table (7). FACTEXTRACTIONKIT_SPEC: the finder package span_budget range is 1...2046, and the Rust v2 judge runs J-v24 fp16 on onnx with its export receipt.
- zpmymxlouunpzwqzszsvxoyytmrrvvqk: squash zone/orc
- qvsowsqzmpomksuwkzqzzswlslvtsomx: squash zone/orc
- spxuwppwqkrmtnvoqotloxnqpxvsktsm: squash zone/orc
- yspmktlsmuvsvtonvovkuptrszlqpoms: land yspmktlsmuvsvtonvovkuptrszlqpoms (orc)
- pwqwqvnvxptpqqkvtzowonxwwnxtsyys: orc: Core AI compile signs read in the child's own process (ADR 0060) and the GLK serve line names its unit and provider (ADR 0061); a missing or purged compiled entry is compiled ahead, never loaded again in a request, and the purge clear goes through AIModelCache.deleteEntries (ADR 0062, 0063); Windows installs over an earlier LOCALAPPDATA Programs install move PATH, keep the old files and print one line, and upgrade re-points tasks, client entries and ort_library (ADR 0064); ONNXRUNTIMELIB 7/8 carry the Windows ML catalog provider choices (ADR 0065). Root install.ps1 refuses an archive missing mootx01.exe, mootai.exe or DirectML.dll before placing anything and checks mootai.exe's signature up front (fixes yspmktls#1), and takes an earlier LOCALAPPDATA Programs mootx01 off the user and session PATH with the removable-folders line. install.ps1 not run here (no pwsh); its PowerShell 5.1 parse and install cases go to gammaAI through creator (rule 18).
- upvypwnttlstzswrnvkmoumzurstusoy: land upvypwnttlstzswrnvkmoumzurstusoy (orc)
- nqrmxosmnrutnnkxtlpryqwrmoqsqkzu: orc: spec and ADRs for the ONNX provider lists and the Windows installers. ADR 0074: each list of a rung starts a fresh session with the caller's settings, and a build or configure failure is that list's error (ONNXRUNTIMELIB_SPEC 8). ADR 0075: a placement record names the unit and carries no provider list name. FACTEXTRACTIONKIT: J-v23's ONNX form needs no vitisai block. MODELRUNTIMEKIT_SPEC: mootai compile usage as mx-install-compile built it, and the mootai status line (ADR 0056 built: a load ends only on its answer or the child's exit). ARIA_MCP_SPEC 6.4: a synthesized reply carries the request's id and a relayed body is written as sent (ADR 0068); ADR 0076. INSTALLER_INTERFACE: both PowerShell installers stop running services before they place binaries.

## 15.0.0 -- 2026-12-15

- swuqxrtymvmrumwpuvswzlxlooxsmqzm: land swuqxrtymvmrumwpuvswzlxlooxsmqzm (FactExtractionKit)
- tqsslunkrmxwvyqoywpklovxyvkvuxpo: land tqsslunkrmxwvyqoywpklovxyvkvuxpo (orc)

## 16.0.0 -- 2026-12-15

- owsrznysowlnnuowutzxmlvrntnrrsko: land owsrznysowlnnuowutzxmlvrntnrrsko (FactExtractionKit)

## 16.0.1 -- 2026-12-15

- kupxxvnypqstppmztsowkvlmyovkonzw: orc: spec text for sets walk-norung and onnx-provider-lists follow-ups (ADR 0092-0097), install.sh records and removes what it places in a custom layout, the estate tree home rule, and jin.toml MOOT_NUEXTRACT_ONNX_TINY

## 17.0.0 -- 2026-12-15

- nsrzpmxpklqxxqwkupnsunoovymyvkut: land nsrzpmxpklqxxqwkupnsunoovymyvkut (FactExtractionKit)

## 17.0.1 -- 2026-12-15

- suvlnzqlxkmwvvpurrxqoltsnkzyvnzt: orc: spec and root installers for sets tiny-serve-compile and walk-entry-at-use (ADR 0100-0109), install.ps1 Path kind rule, estate-tree spec, docs pass

## 18.0.0 -- 2026-12-16

- ypxwmpukyzlxmynklwvsyuqylxmxvtwo: land ypxwmpukyzlxmynklwvsyuqylxmxvtwo (FactExtractionKit)

## 18.0.1 -- 2026-12-16

- nzmnxokomlrrsswzokpunlpxpuovzvpp: land nzmnxokomlrrsswzokpunlpxpuovzvpp (orc)

## 18.0.2 -- 2026-12-16

- toovylmuqmkqvvxnymvvmnnxxxxmqprm: land toovylmuqmkqvvxnymvvmnnxxxxmqprm (orc)

## 18.0.3 -- 2026-12-16

- uszmymrykmnytzxsznlnslouotkmyszp: orc: ADR 0113 uninstall picker pre-check, ADR 0114 Rust ONNX finder/judge with no runtime reads unavailableBackend (MRK SPEC), ADR 0115 upgrade PATH kind warning (INSTALLER_INTERFACE), FEK SPEC Tiny extractor compile status, ARIA_MCP_INTERFACE result keys in UTF-8 byte order both ports

## 18.0.4 -- 2026-12-16

- mxzntoosyprqylvllxskkzlvuwnwqzzk: land mxzntoosyprqylvllxskkzlvuwnwqzzk (orc)

## 18.0.4 -- 2026-12-16

- tsvvmkotuqyvwqmqwykrxxpypqrvsyur: land tsvvmkotuqyvwqmqwykrxxpypqrvsyur (orc)

## 18.0.5 -- 2026-12-16

- qtotqyvywklurzsxrlwozorpssmxtywx: land qtotqyvywklurzsxrlwozorpssmxtywx (orc)

## 18.0.6 -- 2026-12-16

- vuxzvzoywlnmyvknlqopskorowqyrnpv: land vuxzvzoywlnmyvknlqopskorowqyrnpv (orc)

## 18.0.7 -- 2026-12-16

- kynxtvnsotzotqslowkntkwknpwtvqtp: docs: designer specs after set main-hash-size and mootx01 mtunlltu, and the client-config backup rule. INSTALLER_INTERFACE: backupExisting copies to <name>.bak-YYYYMMDD-HHMMSS in UTC in both ports, keeps a copy already there and fails the call before the write when the copy fails, Status for the port gaps (ADR 0135); --no-restore answers the offer before the daemon in both ports so its Rust Status goes, restoreMemories takes yes:, Swift SweepStep and HarnessMemorySettingsParseError rows with their Rust twins, disable harness-memory refuses a settings file that is not JSON with exit 1 in both ports, Status for the false Rust --yes advice on that line. MODELRUNTIMEKIT_SPEC: rung_unit is the providers crate's public unit mapping, Status for the FEK and CorpusKit copies; refusal_clear_ending builds the refusal ending, CorpusKit included; ONNXRUNTIMELIB_SPEC § 8 and the FEK compile-ahead Status name onnx_compiled_entry, and an unlistable plan folder naming the graph makes the entry unreadable (ADR 0136). Doc-Level: minor

## 18.0.8 -- 2026-12-16

- owmvuwqvylmklnnpvlouqlxmszmzskvo: docs: designer specs for set walk-entry-at-use. CORPUSKIT_SPEC 12.2: outside a capture a Swift walk that opens no rung ends modelUnavailable and a skip then failed lower rung ends loadFailed, as Rust; inside a capture Swift passes ModelCompileAhead.Waiting through, its reason "compiled entry missing; compiling ahead" when no rung was tried and each unit reason in walk order when a lower rung failed (ADR 0141). FACTEXTRACTIONKIT_SPEC and MODELRUNTIMEKIT_SPEC: the Rust Tiny serving-child load runs inside compile_ahead::load_at_use under nuextract on the shared queue, Rust compiles its Tiny by model name through that closure, and Rust mootai bench loads uncaptured; Status lines until built (ADR 0142). Doc-Level: minor

## 18.0.9 -- 2026-12-17

- xltnkvxuwksxxwytrxlxttoxmmwuynqw: docs: designer specs after set walk-entry-at-use and mootx01 wwpnxmzv. INSTALLER_INTERFACE matches the harness-memory enable, disable, uninstall and backups (ADR 0143, 0144); harness restore treats a slug or name as one path segment on every OS, skipping backslash and colon names in both ports, and a failed estate listing prints its reason (ADR 0146, 0148). CORPUSKIT_SPEC and CORPUSKIT_INTERFACE skip and no-rung wording; MODELRUNTIMEKIT_SPEC and FACTEXTRACTIONKIT_SPEC ADR 0142 Status out; the Rust Tiny no-rung walk and an ONNX Runtime that does not initialize answer the host Failed with their reasons through one ModelRuntimeKit mapping (ADR 0145, 0147). Doc-Level: major

## 18.0.10 -- 2026-12-17

- vospsnlsnzqtsusyksvovzwtqntlxrmt: docs: the Rust Tiny host Status lines in MODELRUNTIMEKIT_SPEC and FACTEXTRACTIONKIT_SPEC name what TinyEngine answers (Failed with the walk reasons or the runtime status, captured or not) and that tiny_backend still gives Failed("unavailableBackend"); graphs whose geometry the loader refuses are an asset failure that ends a captured walk off (ADR 0149). Doc-Level: minor

## 18.0.11 -- 2026-12-17

- smwlyyyxkuqxzotppvpoupyqznxnzyyv: docs: the spec follows the code just landed. The Core AI cache folder is the bundle identifier, else the process name (CoreAICompiledCache.cacheFolderName; MODELRUNTIMEKIT_SPEC, INSTALLER_INTERFACE install clear and load sentinel; ADR 0150). The worker program Tiny loader gives a no-rung walk Failed with its reasons and registers through mootai_wire::walk_backend_loader, so a runtime that does not start keeps its status (MODELRUNTIMEKIT_SPEC, FACTEXTRACTIONKIT_SPEC; ADR 0151). The ONNX Tiny geometry check, the whole load check, is an asset failure, built (ADR 0149 Status). Loaders that name the rung by ModelComputeUnit take its directory through unit_cache_dir_from_default. INSTALLER_INTERFACE harness-memory rows follow the strict settings read, the hook-path directory stop and the step callback, and ingest matches a restored file estate row by its exact location string (ADR 0152). Doc-Level: minor

## 18.0.12 -- 2026-12-21

- olvuxsmltpkrxmyrxmwxnmvynykttkvt: land olvuxsmltpkrxmyrxmwxnmvynykttkvt (orc)

## 18.0.13 -- 2026-12-23

- qqryvuskrlvxwxwmvyvpupkzsrvmwtmt: land qqryvuskrlvxwxwmvyvpupkzsrvmwtmt (orc)

## 19.0.0 -- 2026-12-26

- moyxtpzsmnrkztupkltvtvysrslllppz: land moyxtpzsmnrkztupkltvtvysrslllppz (FactExtractionKit)

## 19.1.0 -- 2026-12-28

- nlwskpmtnozpwxuskwsxpzotqpsmskot: land nlwskpmtnozpwxuskwsxpzotqpsmskot (FactExtractionKit)
- konzouuzqwpklwwottvzzvqmnszxokoy: land konzouuzqwpklwwottvzzvqmnszxokoy (orc)

## 19.1.1 -- 2026-12-28

- xzslrvrwyvzxpynvwxksvtxrwzspzppx: orc: ADRs 0323-0327 and their spec lines: new estate files take the requested posture, the identify-first maintenance open Status, the LoRA base package layout with one adapter for both runtimes, the FactExtractionKit base row, the product extractor on the resident base with base and adapters shipped as defaults, community contract 1.4.0 with reason code posture-mismatch, and the INSTALLER/MRK lines for the base and adapter kinds. Doc-Level: minor

## 20.0.0 -- 2026-12-28

- uxwkzqwsppllrqnlnsymqmlkvprwyrou: FactExtractionKit: template adapter table routes a template to the resident base by choice (picked base, serveBase) and drops the default move; Swift live generation refuses a run whose base placement, bundle id, OS build or main.hash misses its MOOT_LORA_EXPECT value; the NuExtract runtime backend refuses an identity failure with unsupportedPackage before checking assets; NuExtract decode names its exit and the Swift Qwen tokenizer matches the Rust tokenizers reference (extractor batch with ModelRuntimeKit)
- nmznspsmvtmyumrnxwytrlqrwrzxpwmt: land nmznspsmvtmyumrnxwytrlqrwrzxpwmt (orc)

## 21.0.0 -- 2026-12-28

- nmwwwroylnsxpnpwnqrsyqyrtlttnmml: land nmwwwroylnsxpnpwnqrsyqyrtlttnmml (FactExtractionKit)
