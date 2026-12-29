---
title: ModelRuntimeKit Specification
version: 21.0.0
status: current
date: 2026-12-28
description: "Implemented native package identity, process admission, lazy lifecycle and backend request contracts."
implementation_status: implemented
authors: MOOTx01 maintainers
languages: [swift, rust]
spec_type: kit
---

# ModelRuntimeKit specification

ModelRuntimeKit owns package validation, native-engine lifetime, resource admission,
request serialization, cancellation and idle release. The product owns one process
manager and injects it into feature adapters across estates. The Kit does not own
estate data, extraction meaning, quality tiers, provider election, synchronization
or downloads. See the [interface](MODELRUNTIMEKIT_INTERFACE.md) for implemented operations.

## Package identity and loading

`ModelPackageDescriptor` binds checkpoint revision, named assets with exact hashes
and byte lengths, tokenizer hash, architecture, precision, backend ABI, adapter
version, supported task kinds/languages and input/output/resource limits.
`derivedPackageID` / `derived_package_id` identifies this immutable descriptor: the
lowercase hex SHA-256 of the descriptor's canonical JSON, the same bytes in both ports. That JSON leaves out
`packageID`, reduces each asset to `name`, `sha256` and `bytes` (no path), sorts the assets by name and the task kinds
and languages as strings, and writes every object's keys sorted, with no whitespace. Strings are escaped as Swift's
`JSONSerialization` escapes them: `"` and `\` with a backslash, `/` as `\/`, the control characters backspace, form
feed, tab, line feed and carriage return as `\b`, `\f`, `\t`, `\n`, `\r`, every other control character below
U+0020 as `\u00xx` in lowercase hex, and everything else (DEL U+007F and all non-ASCII, U+2028 included) as raw UTF-8.
Rust writes the same form, never its JSON library's key order, which a build feature can change; one test vector in
both ports pins these bytes.
Task kinds and languages are ASCII. `validateIdentity` / `validate_identity` refuses a descriptor that holds a
non-ASCII task kind or language, in both ports, so neither port folds two Unicode spellings of one character into one
string and both ports derive the same id. A descriptor read from disk is checked before its task kinds and languages
become sets: a Swift `Set<String>` merges canonically equivalent strings (U+212A KELVIN SIGN equals `K`), so Swift's
`Decodable` init checks the decoded arrays, and it refuses with the same error case and text as `validateIdentity` and
as Rust's refusal of the same file. A descriptor built in code from a set is trusted program input; building one from
canonically equivalent strings is a caller error, not refused. No estate stores a derived package id: the id is
computed at registration, and the install record keeps the manifest's id. Status: the ASCII rule and the decode-time
check are in ModelRuntimeKit's package-id change, not yet on develop.
The descriptor's whole-number fields decode alike in both ports. Each takes a JSON number whose value is a whole number
in the field's range, however it is written (`3`, `3.0` and `3e0` are all 3). The ranges: `inputLimit` and
`outputLimit` are counts, 0 through 2^53; `installedBytes`, `estimatedPeakBytes` and each asset's `bytes` run from
-2^53 through 2^53 (ADR 0285, which replaces ADR 0278's ranges). Every form is read exactly, as written, through
SubstrateTypes' whole-number reader (SUBSTRATETYPES_SPEC § 5.15), in both ports: no form is read through a double or
rounded to one, and the whole-number and range checks apply to the exact value. `-0` and `-0.0` decode as 0 (ADR
0292). The shared test vectors hold the edges, each with one outcome in both ports: 2^53 written as an integer and as
`9007199254740992.0` decodes; 2^53+1 written as an integer, `9007199254740993.0` and `9007199254740994.0` do not (each
is above the range); `4503599627370497.5` does not (a fraction, between 2^52 and 2^53, where a read through a double
would see a whole number). A number with a fraction, at any magnitude, or one outside its field's range (a negative
limit included), does not decode, with each port's decode error, wherever the descriptor is read: from disk, or as a
`classifierLoad` frame on the mootai wire,
which is then a frame that does not decode, as a negative Tiny work bound is, and not the identity refusal. No
producer writes one. Swift's `JSONDecoder` gives a `Decodable` init no number text, so in Swift the exact read runs
as a pass over the raw bytes before `JSONDecoder`, at ModelRuntimeKit's two entries: the `classifierLoad` frame
reader, and one public decode from bytes to a descriptor, which every caller that reads a descriptor file uses
(the mootai program's bench command included). A direct `JSONDecoder` decode of `ModelPackageDescriptor` (its `Decodable`
conformance) skips that pass and applies only the `Codable` read and the range check (ADR 0297). The public decode
is `ModelPackageDescriptor.decodeJSON(_:)` in Swift and `ModelPackageDescriptor::decode_json` in Rust; a Swift
refusal is a `DecodingError.dataCorrupted` whose coding path ends at the refused field. Rust reads the number text
through serde_json's text entries: `decode_json`, `from_slice` and `from_str`. A descriptor is read from its JSON
text in both ports. A Rust `serde_json::Value` already holds a number with a fraction as an `f64`, so a descriptor
decoded from a `Value` (`from_value`) cannot be read exactly, and it is not a supported way to read a descriptor
(ADR 0298). Status: the Swift pass, the public bytes decode and the bench's move onto it are in ModelRuntimeKit's and
mootx01's changes, not yet on develop. `validateIdentity` keeps its value rules (a positive `inputLimit`, a non-negative `outputLimit`,
the byte rules): they check what decodes, and in Swift they also check a descriptor built in code, whose `Int` limits
can be negative (ADR 0274). Every load path runs `validateIdentity` / `validate_identity` before its loader, Swift
`ModelHost.loadBackend` and its Rust twin included, so a descriptor whose `inputLimit` is zero or negative never
reaches a loader; the mootai bench command reports that refusal as its `unsupportedPackage` refusal in both ports
and keeps no check of its own (ADR 0299). Status: the host load path does not yet run `validateIdentity`, until
ModelRuntimeKit's change is on develop. Status: Swift decodes a negative limit, Rust refuses a whole number written with a
point or exponent, both ports decode an integer-form value above 2^53, and neither reads through SubstrateTypes'
reader, until ModelRuntimeKit's change and its move onto that reader are on develop.
Descriptor identity is checked at registration; assets are validated for loading,
before the factory loads them and again after it returns: a file that differs from
its descriptor after the load (changed while the backend read or compiled it) fails
the session with `assetMismatch`, and the backend is unloaded and never used. A
backend whose model loads after the factory returns (a worker process, an engine
compiled on first use) re-verifies itself after each such load (FACTEXTRACTIONKIT_SPEC
§ Package checks after a load). Replacing bytes at an unchanged path does not
preserve package compatibility.

**Installed packages.** A package `mootx01 models install` placed carries its
install record, `model-package.json` at the package root (`InstalledModelPackage`):
`schema_version` 1, the package id, kind, runtime, the release tarball's sha256, the
weights ID, and every file with its sha256 and byte size, as the models manifest
pinned them. Activation verifies such a directory against its record before it builds
any descriptor: exactly the listed files (plus the record), none a symlink or another
non-regular file, each of its pinned size, checked before it is read so an oversized
file is never read, then of its pinned sha256, streamed and read no further than the
pin. A difference names the file and refuses the package. A directory without a
record (a hand-set development path) is not checked against one; its descriptor's
own hashes still bind the load.

**Base and adapter packages (ADR 0317).** The record's kind is also `base` or `adapter` for the resident base and its
LoRA adapters (§ Resident base with LoRA adapters). `mootx01 models install` is the one writer of these records too,
in both ports: a models manifest entry of either kind carries a runtime, url, sha256, weights ID and files like any
entry. The manifest may be a local one, with `file` tarball URLs. Install runs the same fetch, tarball sha256, member,
exact-file and record steps, then validates the package:
- **A base:** its `base-manifest.json` reads (`LoRABaseManifest`).
- **An adapter:** its `runtime-lora-v1` manifest reads, and each `tensors` entry matches the safetensors header and
  byte length.

The check of an adapter against a base stays at load. A base's weights ID digest is its `checkpoint_sha256`; an
adapter's is the sha256 of `adapter.safetensors`; install refuses a manifest entry whose weights ID digest part disagrees. A base
or adapter writes no `fact_extraction` key. Either may be marked `default` (ADR 0326): `--defaults` and the upgrade
step install a port's default base and every default adapter for its runtimes. A port takes at most one default base;
default adapters have no count limit, since each is its own package id. No other route writes these records.

**Weights ID.** `<name>@<sha256>`: the identity of the exact weights a package
carries, digest included (`ModelWeightsID`). The name is 1...200
characters of `A-Z a-z 0-9 . _ - / +`; the digest is 64 lowercase hex characters.
Where the package states one in its export receipt, it is the descriptor's
`checkpointRevision`.

**Integer rule.** The models manifest, the install record, the judge manifest
(`schema_version`, `max_tokens`) and the standalone Arctic selector manifest read an
integer only from a JSON integer literal within 64 bits (`JSONIntegerLiteral` /
`json_integer_literal`, or serde's integer types): `2.0`, `2e0`, a boolean, a string or
a larger literal is not an integer. The finder package and finder member manifests
read an integral float as its integer, alike in both ports, by their own rule
(FACTEXTRACTIONKIT_SPEC). The installed
record and the models manifest also keep the first value of a repeated key in both
ports (`FirstWinsValue` in Rust, `JSONSerialization` in Swift).

Capabilities are metadata and do not load weights. A registered, configured,
compatible provider may remain lazy-ready while unloaded. Paused packages cannot
be admitted. Architecture/backend support comes from compiled factories; a new
weight file does not install a new backend. The base product supplies values and
the manager; provider products supply native bindings and feature adapters.

## Admission and lifetime

A reservation binds package, owner, priority, request scratch bytes and deadline.
Admission accounts for the package's estimated resident charge, outstanding leases
and registered external allocations. A request that does not fit first unloads idle
backends (loaded, no lease, not busy, neither loading nor unloading), least recently used first
with ties by package ID, only as many as it needs: an idle backend's charge is held past
its use, and a request that needs the memory takes precedence over keeping it warm. Each
stays charged until its unload returns. When every idle backend together would not make
room, nothing is unloaded and the request returns `resourceDenied`; admission never
silently expands the process budget. A reserve or session for a package that is still
unloading is refused with `resourceDenied` until its unload returns: admission does not
wait for an unload, as it waits for no charge to be released, and the caller retries. Session acquisition lazily validates
and loads the package and reuses the registered resident backend across leases.

Deadlines are wall-clock instants: the manager compares a reservation's or a request's deadline with the current
time when it is reserved, when a session is acquired, and before and after each serialized call, and fails with
`deadlineExceeded`; a backend's last use is stamped with the current time. Idle release and status take `now`
from the caller.

Calls to one backend are serialized: the manager runs one call (classify or generate) per registered package at a
time, whatever the backend does inside the call, such as an actor that can be re-entered while it waits. A resident base
is not a backend of the manager and follows its own rule (§ Resident base with LoRA adapters, The steps). Foreground waiters take priority at request
boundaries; running inference is not arbitrarily preempted. `status` does not wait for
a backend inside one of these calls, nor for one whose unload is running (see the observed-memory paragraph below). Request IDs,
deadlines and session ownership govern cancellation. Adapters release reservations on every
success/failure path. Idle release unloads unused engines without deleting package
registration. A runtime lease is process-local and is not distributed worker ownership.

**Charges are measured peaks (1.5.0).** In the product every package the KGFact chain
loads is charged its measured peak: the extractor's, each finder member's and the judge's
`export-receipt.json` (`measured_peak_bytes`, FACTEXTRACTIONKIT_SPEC § Measured-peak receipts of
finder members and judges) when it carries one; a receipt never refuses a load except for
tampering (ADR 0161, ADR 0164). The lattice classifier (LATTICELIB_SPEC § 11), LLMLingua-2 and the
standalone Arctic selector are charged the same way from the receipt beside their model asset
(§ Receipts beside a model asset); `LLMLinguaProfile`
no longer carries an admission estimate. The judge is a backend like every member (backend ABI
`fact-judge-v1`): it registers, is admitted, loads, is unloaded when idle and is evicted by the
admission above, so the chain's memory is all in this ledger. With every charge measured, the
fact-extraction batch's stage order (GENIUSLOCUSKIT_SPEC § Fact extraction batch prefetch) is what
keeps the models from evicting one another per source: admission unloads an idle model once per
stage, not once per source. `unloadIfIdle(packageID:)` / `unload_if_idle` unloads one idle backend
(loaded, no lease, not busy, neither loading nor unloading) at once, keeping its registration and charged
until its unload returns, and reports whether it did. The batch's judge calls it when the batch is
done (`FactJudge.releaseModel`): the next batch needs the judge last, so admission does not unload
the Tiny worker, the least recently used, to load the next batch's finders.

Installed asset bytes, estimated admission bytes and observed memory are distinct.
Status includes optional parent/worker observations and separate external estimates
and samples. Missing measurements are unknown, not zero, and a sampled resident
value is not a peak measurement. External allocations include a worker-included
flag to avoid double accounting. The interface permits existing encoder owners to
participate without rewriting their inference numerics; it does not certify that
every external allocation in every host has a measured observation.

**Busy and unloading backends are unobserved.** A loaded backend that is inside a serialized call
(classify or generate) is skipped by `status`: `status` never waits for it, and its
memory is unknown, never zero. A loaded backend is also unobserved when its sampler
returns no sample, or a sample with neither resident nor worker bytes; a sample carrying
either value counts as observed. `unobservedBackends` (Rust `unobserved_backends`) counts
the loaded backends with no observation, busy and unloading ones included. `observedResidentBytes` and
`observedWorkerBytes` (Rust `observed_resident_bytes` and `observed_worker_bytes`) are sums
over the observed backends only, each summing the values present, with a negative value
counted as zero. When no loaded backend supplied a field, that field stays nil (`None`).
`physicalCopies`, `loadedPackages`, `reservedBytes` and the queue and active counts still
include busy backends. A backend whose unload is running is skipped by `status` in the
same way, in both ports: it is not sampled, it is counted in `unobservedBackends`, and it
stays in `loadedPackages`, `physicalCopies` and `reservedBytes` until its unload returns.
Status: built in both ports on zone ModelRuntimeKit, not yet on develop; until it is, Rust drops the
backend from `loadedPackages` and `physicalCopies` when its unload starts, and Swift samples it. Reserved bytes are admission accounting, not an observation.

A backend's memory sampler (Swift `observedMemory(now:)`, Rust `observed_memory(now_millis)`)
returns promptly and never waits on inference. `status` is a snapshot taken at the caller's
`now`, not one atomic instant, so its sampled values and its counters may reflect slightly
different moments. `status` has no deadline of its own and is not bounded overall; the only
guarantee is that it never waits for a backend's inference. A sampler that breaks the
prompt-return contract can still hold `status`, and Rust `status` also takes the manager
lock, which a slow session load holds.

## Device budget and native host

The operator may change the process budget through `setMemoryBudget` /
`set_memory_budget`; nonpositive values and values below already accounted bytes
are refused. The preference `runtime_memory_budget_bytes` is stored as a positive
Int64 JSON scalar in the product configuration directory's
`runtime-memory-budget.json`. Both ports accept one positive JSON integer literal within Int64, optionally surrounded by JSON whitespace; signs, leading zeros, fractions, exponents, quotes and a BOM are refused. Invalid or nonpositive values and read failures other than a missing file are refused with `resourceDenied` / `ResourceDenied`, while a missing file means no preference. Both ports write the bare decimal digits with no surrounding whitespace or trailing newline. Writes fail only with `resourceDenied` / `ResourceDenied` on a nonpositive value or filesystem failure, and a nonpositive write creates nothing; apply passes read errors and budget-setter refusals through. It is a device/process preference, not a synced estate
quality setting. Absence preserves the existing default. The Swift process owner
defaults to the smaller of one quarter of physical memory and 4 GiB; there is no
automatic increase to admit the NuExtract2 development package.

`RuntimeHostPolicy` is inline or worker. The product fixes host support at build
composition; model tier or preference changes cannot create an unavailable host.
The macOS NuExtract owner is always worker, through its own `mootai` child: Swift
`ProcessModelRuntime.hostPolicy` and Rust `process_model_runtime.rs` pass `worker`.
Nothing in the product passes inline; only tests construct a manager with it. Mobile eligibility controls omit unsupported execution choices;
artifact readability is independent of local inference eligibility. Contract tests
do not establish native iOS hardware execution.

## Request and feature boundary

The manager exposes classification and structured-generation operations through
`ModelRuntimeBackend`. Classification carries ordered labels and request-specific
task recipe; catalogs, thresholds and domain coverage remain with the caller.
Generation carries rendered bytes and an output-token limit and returns bytes,
stop reason and optional token counts. The descriptor input limit is checked
against rendered/text bytes for classification and generation alike, before
the request queues and before the backend runs; input over it is refused as
`requestLimitExceeded` in both ports, not `inferenceFailed`, because the same
input is refused every time (the caller-error checks below come first and answer
`inferenceFailed`).
A classification with no labels, with more labels than the request's `limit`
(the request's, not the descriptor's), with a `limit` of zero or below (Rust's
`limit` is unsigned, so zero), or with two labels of one ID
is refused as `inferenceFailed`: it is a caller error that no product caller
makes (finder packages fix their labels at load; the lattice duty sends 14-label
chunks), so the backend's own label refusals are not reached through the
manager. Where a descriptor's input limit is tighter than its backend's (a
finder member's 64 KiB against the GLiClass 131,072 bytes), the descriptor's
applies first, with the same `requestLimitExceeded`.
Native adapters separately enforce tokenizer/context limits. A generic token-scoring manager operation is not implemented: LLMLingua-2 token scoring is a provider
(`LLMLinguaRuntimeTokenScorer`, ContextDistillLib's `TokenScorer`) that reserves, opens a session and calls
`generate` like any other consumer.

**Checks around a backend call.** The manager runs these in this order in both ports; a difference is stated.
- *Before the request queues.* The session must be live, for a package that supports the task kind and holds a loaded
  backend (`unsupportedPackage`), and the request's deadline must not have passed (`deadlineExceeded`). Swift judges
  the session first and Rust the deadline first; a package with no loaded backend is `unsupportedPackage` in Swift
  and `unavailableBackend` in Rust. Then, for a classification, the label checks above (`inferenceFailed`); for a
  generation, a `maximumOutputTokens` outside 1...the descriptor's `outputLimit` (`inferenceFailed`); for both, input
  over the descriptor's `inputLimit` (`requestLimitExceeded`). A request carrying an ID already in flight is then
  refused `inferenceFailed`. Because the token-range check comes before the input check, a generation with both faults
  answers `inferenceFailed`.
- *While queued.* A cancel or a released lease ends the request `cancelled`, and a passed deadline ends it
  `deadlineExceeded`. On its turn the cancel flag is read first, then the deadline. In Swift, a backend that a refused
  run dropped while the request waited answers `unsupportedPackage` (§ The compute ladder).
- *After the backend returns.* First a cancel requested meanwhile (`cancelled`), then a deadline that has passed
  (`deadlineExceeded`), then the output: a classification whose result carries another request ID, a `coveredLabels`
  above the request's label count (Swift also below 0), a score that is not finite, or scores whose label IDs are not
  the request's leading labels in order; a generation whose `outputTokens` exceeds `maximumOutputTokens` (Swift
  also: `outputTokens` or `inputTokens` below 0, which Rust's unsigned counts cannot be). Each is `inferenceFailed`.
- *When the backend throws.* A `RuntimeFailure` is rethrown unchanged, and none of the checks above runs. Swift maps
  a `ModelEngineRefusal` to `resourceDenied` and drops the backend (§ The compute ladder), and any other error to
  `inferenceFailed`; Rust's backend traits return only `RuntimeFailure`, so it has neither case.

FactExtractionKitProviders maps Tiny and NuExtract2 templates through this same
manager into their own `mootai` children (this kit's `MootAIChild`, one child per model, § The mootai child). NuExtract2 has a distinct
package discriminator, Qwen2 engine and ABI, not Tiny's cache layout. Runtime
`requestLimitExceeded` and `malformedOutput` preserve subdivision and malformed
response handling at the fact boundary rather than collapsing into successful
empty extraction. `reservedMarker` refuses a request whose text or label holds a
marker string the backend's prompt grammar reserves (for GLiClass `<<LABEL>>`,
`<<SEP>>`, `[CLS]`, `[SEP]`), before tokenization; FactExtractionKit's generation
boundary and GLiClass selector report it as an invalid request. Model bytes remain untrusted until domain parsing/grounding.

## Limits

The F16 NuExtract2 package is denied under the default 4 GiB allowance.
Small/Medium/Large quality profiles, multilingual claims, deployment ceilings and
real device/container behavior require their own qualification.

## The compute ladder (1.8.0)

A backend load that fails is a failure only when every unit of the model's compute ladder has failed
(neural-engine, gpu, cpu from the preferred unit, each fallback recorded). The ladder is this kit's, in both ports
(ADR 0002): Swift `ModelComputeLadder.load`, Rust `walk_under_rule` (the one Rust walk; **Rust ONNX sessions**,
below) with `rung_reason` wording a rung's error. Each rung is a fresh load on
its `ModelComputeUnit`. A walk that lands on a unit is recorded as a `ModelPlacement` in `ModelPlacements`, which
names that unit, with each rung it passed in the fallback reason. A compile's load pinned to one unit (`mootai
compile`, a compile ahead; Models compile at install, not on first use, below) is a walk too, and one that lands is
recorded the same way: requested from the model's preferred unit, on the pinned unit, with the fallback reason
`<preferred>: pinned compile of <unit>` when the two differ and none when they are the same, in both ports (ADR 0137).
A walk that lands nowhere leaves no placement: its
record is the model's load state (§ The model worker program, Four load states), waiting with its reason when an
engine refusal under the wait rule ended it, or when, inside a compile-ahead capture, it skipped a rung for a missing
compiled entry and queued that unit's compile ahead, even if a lower rung then failed, unless a rung failed on the asset
itself (Rust ONNX sessions, below; ADR 0117); and off with the failure otherwise (a walk's no-rung failure: in Rust
with the reason of each rung it tried, Rust ONNX sessions, below, ADR 0088; in Swift with the reason of each rung a
walk outside any capture skipped, Models compile at install, not on first use, below, ADR 0137). A Core AI asset
loads through this kit's `CoreAIModelLoad` (Swift `ModelRuntimeKitProviders`; the Rust port has no Core AI), which
guards the engine rung and, under the wait rule, ends the load with `ModelEngineRefusal` on an engine refusal.
Its caller may give the engine rung a same-rung retry (`CoreAIModelLoad.load(engineRetryDelays:)`, a list of delays,
empty by default; ADR 0086): an engine refusal on that rung (the Swift set of § The model worker program, "An engine
refusal is the Neural Engine's": `transient` text, the engine guard's refusal and `KernelError` included) is tried on the engine again
after each delay in turn, so the rung has one try more than the list has delays. Only the last try's refusal is the
rung's: only it is recorded, noted for the process and, under wait, ends the load. Any other engine failure is not
retried and walks on. CorpusKit's encoders pass 500 ms and 1,500 ms (CORPUSKIT_SPEC § 12.2, Load policy); the fact
chain's, the lattice classifier's and LLMLingua's loaders pass none.
The same engine-only retry is public on its own as `CoreAIModelLoad.loadOnEngine(_:by:cacheRoot:engineRetryDelays:_:)`,
and the ladder's engine rung calls it. It loads the assets on the Neural Engine only, under the guard the caller passes
(nil runs unguarded), and asks the compile closure for the engine options alone, never the GPU's or the CPU's. It tries
once more than the list has delays, waiting each delay in turn before the next try, and only while the error is an
engine refusal that stops a waiting load: in the refusal set above, and not Core AI's GPU-fallback refusal. Any other
error is thrown at once. At exhaustion the last refusal is thrown as raised, not wrapped in `ModelEngineRefusal`.
Nothing is recorded or noted for the process. A pinned compile-ahead that meets a purged compiled program throws
`CoreAIPurgedCompiledProgram` at once, as the engine rung does. CorpusKit's engine re-attempt calls it (CORPUSKIT_SPEC
§ 12.2).
A rung's load is the whole load the caller needs: the model open and the functions the loader takes from it
(`loadFunction`) before it returns. A model with several assets loads them all on one unit, because a placement names
one unit per model: a rung's load opens every asset of the model under that rung's one guard, and a rung where any
of them fails is a failed rung. A unit's compiled entry counts as unreadable when any asset's entry for it is
(Swift: `CoreAIModelLoad.unitEntry`; Rust: the providers crate's `assets_compiled_entry`; § The model worker program, Models compile at install, not on first use; ADR 0127). Otherwise it counts as in place
only when every asset's entry for it is, and as nothing to check only when no asset's entry has anything to check. Any
other mix is a missing entry: one
asset's entry missing, or one in place beside one with nothing to check, so the rung is never loaded without its
check and the unit is compiled ahead (ADR 0099). Two such models: CorpusKit's span encoder, a Core AI embed
and encode pair, which Swift loads through `CoreAIModelLoad`'s multi-asset load (one walk and one placement for the
model's assets); and the Rust ONNX Tiny's two graphs (FACTEXTRACTIONKIT_SPEC § The ONNX Tiny (Rust)). The engine rung's guard (`CoreAIModelLoad.engineGuard`) covers all of it, because
a purged Neural Engine program can surface at a function load as well as at the open: a load that throws the purge
signature at either has its entry cleared under the guard's rule (CORPUSKIT_SPEC § The Neural Engine rule), and that
unit is then a missing entry: it is not loaded again in that request, and `mootai` compiles it ahead (§ The model
worker program, Models compile at install, not on first use).
A function load that throws on any rung fails that rung, as a failed open does. Every loader that uses
`CoreAIModelLoad` (the fact chain's, the lattice classifier's, LLMLingua's) takes its functions inside the rung. Each
kit sets its own models' preferred units: the fact chain's in FACTEXTRACTIONKIT_SPEC § The compute ladder, the
lattice classifier's in LATTICELIB_SPEC § 11. `session(packageID:reservation:)` rethrows a `RuntimeFailure` that the factory's load threw, unchanged,
in both ports: an `unsupportedPackage`, `assetMismatch`, `inferenceFailed` or other typed failure reaches the
caller as itself. A load error that is neither a `RuntimeFailure` nor an engine refusal (below) is
`unavailableBackend`, since it carries no typed reason; in Swift, `CoreAIModelLoad` classes Core AI's open failure for a file that is not a model (`CoreAIDelegates.AIModelCacheError`,
code 3) as `assetMismatch` before it reaches the manager, so `session` rethrows it as `assetMismatch`; the Rust factory's signature makes that case unreachable. A file that changed during the load is
`assetMismatch` in both ports. Nothing is retried by the manager: the next request loads again.
`RuntimeFailure.engineRefused` (1.7.0) is retired: a refused engine is a rung of the loader's ladder, recorded as
every rung is: in the placement's fallback reason when the walk moves past it, and in the model's load state when it
ends the load (above).
An engine refusal that ends a backend's load or run (Swift `ModelEngineRefusal`, Rust `ModelHostError::EngineRefused`)
carries its reason, so it is not the untyped case. It reaches the caller as `resourceDenied` in both ports, as
LLMLingua's loader gives it under the Wait rule (§ The model worker program, "Under Wait"). That covers every backend
path: the in-process `session(packageID:reservation:)` / `session` and Rust's `load_registered_backend`, and over the
mootai wire the `classifierLoad`, `classify` and `generate` answers, each with `runtimeFailure` `resourceDenied`
beside its `errorCode` `waiting`. The `errorCode` is the package's load-state code when the answer is made, so a run
whose backend another load replaced while it ran answers `resourceDenied` with no `errorCode`: the package is not
waiting, and its new backend stays. A refusal on a run counts like one at load (the model is dropped and `waiting`)
where the port's runtime can refuse a run, which is Swift's Core AI. Rust's ONNX backends have no engine refusal on a
run: the engine check guards loads only, and a failed run is `inferenceFailed`.
The in-process manager has no load states, so there "dropped" means unloaded: the refused `classify` or `generate`
answers `resourceDenied`, and the manager unloads that backend and removes its loaded entry. It does this even though
sessions and leases still name the package, and while the unload runs the package counts as unloading. Its
registration stays, and its charge stays until the unload returns, as for an idle release. A run on a session
acquired before the drop, including one queued behind the refused run, answers `unsupportedPackage`, as a run does on
any session whose package has no loaded backend. A new session (`session(packageID:reservation:)` / `session`) loads
the package again, as after a refused load. An open lease keeps its own charge after the unload returns, until its
owner releases it, as every lease does.
A backend that forwards to the mootai child (`MootAIBackend`) is dropped the same way. Its run is refused when the
child's final answer to its `classify` or `generate`, after the parent's restart and resend (§ The mootai child,
Refusals), is `runtimeFailure` `resourceDenied` beside `errorCode` `waiting`. The backend reports that answer to the
manager as an engine refusal, so the manager answers `resourceDenied` and drops it. Any other `resourceDenied` from the
child is not an engine refusal and drops nothing: one with no `errorCode`, such as the child's own admission refusal
or a run whose backend was replaced. This drop is Swift's alone. A Rust child never gives that answer to a `classify`
or `generate`: its ONNX runs have no engine refusal (above), and a package it holds no backend for answers
`unsupportedPackage` (§ The mootai child, Refusals). So Rust's `MootAIBackend` has nothing to drop and carries no
such rule.
`encode` and `score` serve hosted models, not backends, and carry no `RuntimeFailure`: a refusal there answers
`errorCode` `waiting` with no `runtimeFailure`, in both ports.

Swift's LLMLingua factory asks for one unit and never moves: `LLMLinguaCoreAIBackendFactory(options:)` loads with
the options given (the fact chain's ladder passes each rung's), or its form's preference when none (the fp16 split
the engine, the single graph the GPU; `prefersNeuralEngine(precision:)`), with no same-unit retry. Its loader
`LLMLinguaHostRegistration.loadBackend` moves down the ladder: `CoreAIModelLoad` from the form's preferred unit (the
engine for the fp16 split, the GPU for w8a16 and fp32) through each lower unit, the whole factory load being the
rung. It sets no engine guard; a process that wants one sets `CoreAIModelLoad.engineGuard` before it calls. Rust
`LLMLinguaOnnxBackendFactory` walks the Rust ONNX ladder through the core crate's one walk
(`model_runtime_kit::walk_under_rule`, below), as every Rust ONNX loader does, from the engine for the fp16 form and
from the GPU for the int8 form, as Swift's split and quantized forms prefer; on macOS its engine session is checked by the
caller's `with_engine_check`, a refused plan dropped and its Core ML plans removed by the rung outcome's clear (below).
It takes its model cache directory as every Rust ONNX loader does (below). `load_placed` returns the placement (`LLMLinguaPlacement`);
`load` logs it once.

**Rust ONNX sessions (ADR 0052).** A Rust ONNX session walks the ladder on every platform: the NPU (the
`neural-engine` rung), then the GPU, then the CPU, from the model's preferred unit, each rung a fresh session and
each fallback recorded. The CPU is the last rung and never the only one: no loader pins a model to the CPU provider.
A rung registers the execution-provider lists OnnxRuntimeLib holds for its unit on the platform (ONNXRUNTIMELIB_SPEC
§ 8), each list `error_on_failure`: a list whose provider the loaded library lacks is skipped, and that is not a
refusal (CORPUSKIT_SPEC § The Neural Engine rule); a list whose provider refuses the graph fails; the rung tries its
next list, and fails when it has none left. A rung whose every provider the library lacks is the capability gap
`no <unit> provider in this library` (ONNXRUNTIMELIB_SPEC § 8). A runtime that cannot list the providers it carries
is a rung with no backend too: the loader turns OnnxRuntimeLib's providers error into the walk's absent outcome, as it
does a gap, and the recorded reason is ONNX Runtime's status, never the gap's wording (ADR 0081). A walk that loads
nothing ends in this order (ADR 0088, ADR 0117). Inside a compile-ahead capture, a walk that skipped a rung for a
missing compiled entry (§ The model worker program, Models compile at install, not on first use) waits on the compile
ahead it queued, whether it then tried no rung or a lower rung failed, its reason then naming each rung in walk order
(`gpu: compiled entry missing; compiling ahead; cpu: <failure>`). Two endings come before that wait. A lower rung
that failed on the asset itself, an ONNX Runtime invalid-model failure (the model file missing or not a model, such as
`ModelProto does not have a graph`; in Swift, a file Core AI reports as not a model, `RuntimeFailure.assetMismatch`,
since Swift's `CoreAIModelLoad` refuses a missing asset file before any walk, as `unavailableBackend`), or graphs that
opened but whose geometry the loader's check refused, `assetMismatch` (the ONNX Tiny's pair, whose check states that
failure class and whose pair walk passes it through: FACTEXTRACTIONKIT_SPEC § The ONNX Tiny (Rust), The two graphs;
ADR 0149, ADR 0156), ends the walk on that failure, off, and
the walk tries no further rung: every unit loads the same asset, so the queued compile cannot land. And a walk whose
every tried rung was absent ends with the no-rung failure below. Every missing unit is queued either way, those below
the asset failure included. Outside a capture no compile ahead is coming (ADR 0108), and a walk in which a rung failed
ends on the last failed rung, as that loader's failed load does.
Otherwise it ends with a failure of its
own, the walk's no-rung failure (`WalkFailure::NoRung`): every rung it tried was absent, or no unit of the ladder is in
the port. Every Rust ONNX loader gives that failure to its caller as `unavailableBackend`: there is nothing to run the
model on, and nothing is wrong with the package or the request. A span encoder's or pair scorer's loader, and the
ONNX Tiny loaders (FACTEXTRACTIONKIT_SPEC § The ONNX Tiny (Rust): the fact chain's, and the model worker program's
`OnnxTinyPackage::tiny_backend`), answer their host in `ModelHostError`, which
has no such case: there the failure is `Failed` with the loader's text, so the model is `off` with the walk's reasons,
never `waiting` (§ The model worker program, Load states). The Tiny's text is the walk's reasons, whether its load ran
inside a compile-ahead capture or outside one (`mootai bench`), as the Swift Tiny's no-rung load is `off` with its
reasons; it reaches that `Failed` through ModelRuntimeKit's one public mapping of a walk failure to `ModelHostError`
(ADR 0145). A Tiny whose ONNX Runtime does not initialize ends its load before the walk in the no-rung failure, its
reason the runtime's status, as the fact chain's judge does, so its host gets `Failed` with that status, captured or
not (ADR 0147). In the model worker program the Tiny's loader (`OnnxTinyPackage::tiny_backend`) returns the walk's
failure itself (`WalkFailure`) and registers through `mootai_wire::walk_backend_loader` (ADR 0151, ADR 0156). Inside the compile-ahead capture
that loader opens, a walk that noted a waiting waits on its compile; any other walk failure reaches the host through
the same public mapping, so a no-rung failure is `Failed` with its text, the runtime's status included, and a refusal
under the Wait rule leaves the model waiting. The worker's other loaders return a `RuntimeFailure` and register
through `mootai_wire::backend_loader` (the fact chain's selector, members and judges; the lattice classifier) or
`mootai_wire::backend_loader_with_refusal` (LLMLingua-2). A `RuntimeFailure` carries no text, so inside the capture
their no-rung walk is `Failed` with the reasons the walk recorded, and a runtime that does not initialize, which
records none, is `Failed("unavailableBackend")`. The no-rung failure carries the walk's reasons, each
rung as `<unit>: <reason>` joined by `; `, and the model's load state records them with it, so a runtime that cannot
list its providers shows ONNX Runtime's status there. A skipped rung is neither absent nor failed, so a walk
that skipped one and found every rung it tried absent ends with the no-rung failure, and the skipped unit is still
compiled ahead, by the capture's queue or, after a walk outside any capture, by the next `mootai compile`: the CPU rung is always tried and always has the CPU provider, so a tried rung found absent with nothing
loaded means the runtime has nothing to run the model on, and a compile through it would fail the same way. On Windows and Linux a failed NPU rung moves the walk
to the GPU rung. On macOS the NPU rung is Core ML on the engine, and a refused engine plan there is an engine
refusal (below), not a failed rung. The CPU rung registers the CPU provider alone. No loader keeps a provider list of its own:
each opens a rung's session through OnnxRuntimeLib (ONNXRUNTIMELIB_SPEC § 8, One rung's session; ADR 0072). No loader
keeps a walk of its own either: the walk across rungs is one public function of this kit's core crate
(`model_runtime_kit::walk_under_rule`), which applies the wait rule and a GPU-first start (below) and records the
placement (ADR 0075). Its caller passes the engine refusal rule, read when the caller opens (CORPUSKIT_SPEC § The
Neural Engine rule), and the two calls that ask whether its process has met an engine refusal and note one
(LLMLingua passes the process's own; a test passes its own). The walk's start unit is the process's, in both ports
(ADR 0098): the model's preferred unit, moved to the GPU when the process's GPU-first set (`--gpu-first`) names the
model's load label or, in Rust, its package id, then moved down to the process's start unit (`--start-unit`) when that
is lower on the ladder. Both are settings of the serving process, set once from its arguments before its first load.
Rust's walk reads them itself (`process_policy::start_unit_for`). In Swift, `CoreAIModelLoad.load` takes them as
arguments that default to the process's (`ModelProcessPolicy.gpuFirstModels`, `ModelProcessPolicy.startUnit`), and
the host applies them to a hosted span encoder or pair scorer before its loader runs (`ModelHost.startingUnit(for:)`),
so CorpusKit's Swift encoders pass an empty set and no start unit of their own. A loader turns
OnnxRuntimeLib's rung error into the walk's rung outcome for a unit (`rung_error_to_rung_failure`), names the
OnnxRuntimeLib unit it opens a rung on (`rung_unit(unit)`: each model compute unit to OnnxRuntimeLib's unit of the
same name), and reads a unit's compiled entry (`onnx_compiled_entry(unit, cache, model)`, or, for a rung on the
loader's default cache directory, `onnx_compiled_entry_from_default(unit, default, model)`, which resolves the rung's
directory from the default the caller passes and never reads the default itself), through these public
functions of the providers crate (`model_runtime_kit_providers`), so a gap, an engine refusal, a failed rung, a rung's
unit and a compiled entry read the same in every loader (ADR 0136); every loader maps its units through `rung_unit`
and keeps no copy of the mapping. The entry read chooses the platform itself: on macOS the engine and GPU rungs read Core ML's entry in the
model cache directory (`coreml_entry`) and the CPU rung has none. Core ML's entry for a graph is in place when a plan
folder of that directory names the graph and holds a compiled partition (ONNXRUNTIMELIB_SPEC § 8, A plan folder), so
the entry read and the refusal's clear (below) count the same folders; it is missing when no plan folder does or the
directory does not exist, and unreadable when the directory cannot be listed, a plan folder in it that names the graph
cannot be listed, or a compiled partition's model in it cannot be read (unless another partition or plan folder holds
a compiled model), or the loader could not have the directory (`default_cache_dir` failed, ONNXRUNTIMELIB_SPEC § 8, One
model cache directory), so the rung is tried and, when it fails, its own error is its reason, OnnxRuntimeLib's
cache-directory error for a directory the loader could not have (§ The model worker program, Models compile at
install, not on first use; ADR 0127, ADR 0131). On
every other platform no
unit has one, so its rung
has nothing to check (§ The model worker program, Models compile at install, not on first use), until this spec
names the VitisAI and Linux NPU providers' cache layouts (ADR 0096).
The loader passes the rung outcome the model cache directory it opened the rung with and the graph's path too, and on
an engine refusal the outcome removes the refused Core ML entry through OnnxRuntimeLib's `remove_cached_graph` before it
returns the refusal: every loader clears a refused session build the same way, in a walk or out of one, and none clears
one of its own (ADR 0095). The refusal's reason then ends with what the clear did, built in one place, the providers
crate's public `refusal_clear_ending`, which CorpusKit's engine check also ends its refusal with, so no loader keeps a
copy of the text (CORPUSKIT_SPEC § The Neural Engine rule; ADR 0136):
`; the plan was discarded and <n> cache entries removed`, or, when the clear fails,
`; the plan was discarded; its cache entries could not be removed: <error>`, `<error>` being OnnxRuntimeLib's error
text. A clear that fails leaves the refusal a refusal (ADR 0106). An engine check that refuses a session already opened
(the caller's `with_engine_check`; CORPUSKIT_SPEC § The Neural Engine rule) makes its refusal itself, so the rung
outcome never reads it: the check clears that plan too, LLMLingua-2's through the same clear as the rung outcome and
CorpusKit's through `remove_cached_graph`, with the same ending (ADR 0106). The CPU rung ignores the cache directory
(ONNXRUNTIMELIB_SPEC § 8). Every loader takes its model cache directory from OnnxRuntimeLib's `default_cache_dir`
and its rung's directory from OnnxRuntimeLib's one function for a rung's directory, `rung_cache_dir_from_default`
(ONNXRUNTIMELIB_SPEC § 8, One model cache directory): a loader that names its rung by `ModelComputeUnit` reaches it
through this kit's providers crate's public `unit_cache_dir_from_default`, which maps the unit through `rung_unit`
and calls it, and a loader that names its rung by OnnxRuntimeLib's unit calls it directly. Each reads the rung's
compiled entry with the same result: when
`default_cache_dir` fails, the engine and GPU rungs fail with its error, a providers error, which the rung outcome reads
as absent like every providers error, so the walk goes on down to the CPU rung, and the CPU rung loads as it would with
a directory (ADR 0126).
The placement names the unit; it carries no provider list name, and a seam that reports a provider reports the list
name OnnxRuntimeLib returns (ONNXRUNTIMELIB_SPEC § 8). Every Rust ONNX loader walks this ladder: CorpusKit's
span encoder and pair scorer (CORPUSKIT_SPEC § 12.5a), LLMLingua-2 (above), the fact chain's selector, members and
judges (FACTEXTRACTIONKIT_SPEC § The compute ladder) and the lattice classifier (LATTICELIB_SPEC § 11). A Rust model
prefers the unit its Swift twin prefers. Which providers a rung finds depends on the library the release carries
(ONNXRUNTIMELIB_SPEC § 7) and, for the Windows NPU providers, on the Windows ML catalog (ONNXRUNTIMELIB_SPEC § 8).
Built: CorpusKit's span encoder and pair scorer, LLMLingua-2, the fact chain's loaders and the lattice classifier read
their entries through `onnx_compiled_entry_from_default` (a fact chain pair ladder combining its two graphs' entries
with `assets_compiled_entry`), which takes the directory through `unit_cache_dir_from_default`; LLMLingua-2, the fact
chain's loaders and the lattice classifier open their rung's session in the directory `unit_cache_dir_from_default`
gives, and CorpusKit's span encoder and pair scorer, which name the rung by OnnxRuntimeLib's unit, in the one
OnnxRuntimeLib's `rung_cache_dir_from_default` gives; all keep `default_cache_dir`'s error for the engine and GPU rungs (ADR 0131). Built: the
one rule-aware walk in the core crate (`model_runtime_kit::walk_under_rule`, taking the caller's engine refusal rule),
with every rung opened through OnnxRuntimeLib (`onnx_runtime_lib::open_rung_session`) and its outcome read through
`rung_error_to_rung_failure`, for CorpusKit's span encoder and pair scorer, LLMLingua-2, the fact chain's selector,
members, judge and ONNX Tiny (its prefill and decode graphs on one rung, FACTEXTRACTIONKIT_SPEC § The ONNX Tiny
(Rust)), and the lattice classifier; the all-absent failure (`WalkFailure::NoRung`, carrying the walk's reasons), which
every loader gives as `unavailableBackend`, CorpusKit's span encoder and pair scorer as their
`EncoderError::ModelUnavailable` with the model id and the walk's reasons (CORPUSKIT_SPEC § 12.5a), and the Tiny's load
inside a compile-ahead capture as `ModelHostError::Failed` with the walk's reasons; the rung outcome's
clear of a refused session build, and each engine check's clear of its own refusal; the clear's result at the end of
the refusal's reason, for the rung outcome and LLMLingua-2's engine check.

**Token ids on the engine.** The Neural Engine refuses Int32 inputs, so a package built for it takes its token ids
as Float16 digit planes, split on the host by the shared token-id split (Swift `TokenIDSplit`, Rust `TokenIdSplit`,
core module). `hiLo` gives two planes, id = hi × 256 + lo, for Core AI exports (ids 0…524,287). `base64` gives three
planes, id = (high × 64 + mid) × 64 + low, for ONNX exports (ids 0…8,388,607). Every digit is at most 2047, which
Float16 holds exactly. The split also returns the planes as Float16 (Swift `float16Planes`; Rust
`TokenIdSplitF16Planes::f16_planes` in the providers crate, since the core crate carries no float16 type), converting
each digit by value. An id below 0 or past the form's bound is `inferenceFailed`; nothing wraps. LLMLingua's fp16
Core AI form: `embed_l512` takes Float16 `input_hi`, `input_lo` [1, 512] and returns `embeddings`; `encode_l512`
takes `embeddings` and Float16 `attention_mask` [1, 512] and returns `keep_logit` [1, 512]. LLMLingua's fp16 ONNX
form takes Float16 `input_high`, `input_mid`, `input_low` and `attention_mask` [1, 512] and returns `keep_logit`;
any other input on it is `unsupportedPackage`. Both ports refuse a window id at or past the vocabulary bound
(119,647 mBERT, 250,102 XLM-R) with `inferenceFailed`. Swift's opt-in live checks `COLSmallCoreAILiveTests` (mBERT)
and `COLLargeCoreAILiveTests` (XLM-R large) load the model lab's handed fp16 packages through
`LLMLinguaCoreAIBackendFactory` on the Neural Engine and match the record's keep decisions. Rust has both checks
(`col_small_live_tests` and `col_large_live_tests`, both in the providers `integration` program, `rust/providers/tests/integration/`); the Rust COL large check asserts the kept positions on the three short
record texts, the set the Swift check asserts, and reports the long text's decisions and the worst gap to the record's
logits without gating them. Its report also carries the CPU build figure and the NPU figure of record (VitisAI, fp16).

**Window boundary ids.** Every LLMLingua window is right-padded to 512. It starts, ends and pads with the
model tokenizer's own special ids, the ones the model was trained on (ADR 0035): mBERT `[CLS]` 101, `[SEP]` 102 and
pad 0; XLM-R `<s>` 0, `</s>` 2 and `<pad>` 1. A window never carries the unknown id as a boundary. Both ports send
these ids, the ONNX export (`export_llmlingua_onnx.py`) frames its reference window with them, and a handed package's
reference is computed on windows built the same way. A reference built with other boundary ids compares different inputs, and its gap is not a port
defect. Upstream LLMLingua-2's recorded XLM-R dataset windows frame with 3, 3 and 3. The product departs from them
on purpose (ADR 0035), so a conformance check against those recordings compares the body ids only and asserts the
0, 2, 1 framing itself. The ids are host input, not package shape: the backend ABI
(`onnx-llmlingua2-token-scores-v2`) and the adapter and recipe labels keep their versions.

**Refusal order.** Each port's LLMLingua loader judges the package before it looks for its files: the identity rule
first (§ Package identity and loading), then the precision, then the files. A descriptor the identity rule refuses is
`unsupportedPackage` before the precision is read. A precision no form
serves is `unsupportedPackage` whatever the package's assets: Swift's `loadBackend` refuses it before
`modelLocations()`, and Rust's `load_llmlingua_onnx_backend` refuses it before it looks for the `ort-library` asset.
Only then is a missing file `assetMismatch`: Swift's model and tokenizer (`modelLocations()`); Rust's `ort-library`
asset (the ONNX Runtime library the session runs on) and its one `.onnx` model.

**XLM-R tokenizer pin.** Both ports refuse an XLM-R `tokenizer.json` that is not the pinned asset before they build
a tokenizer from it. The pin is: a 250,002-entry Unigram vocabulary with `<unk>` at 3 and no byte fallback, each entry
a non-empty piece with a finite score; a Precompiled normalizer whose charsmap is canonical base64 (no non-zero
trailing bits: `AB==` is refused, in both ports) with a trie length that fits its
data and NUL-terminated UTF-8 replacement strings; WhitespaceSplit then Metaspace (`▁`, `prepend_scheme` `always`,
`add_prefix_space` absent or true) pre-tokenization, with null truncation and padding; the five added tokens `<s>` 0,
`<pad>` 1, `</s>` 2, `<unk>` 3 and `<mask>` 250001 with their expected flags, the vocabulary carrying the same pieces
at those ids; and a TemplateProcessing post-processor that frames `<s>`, the sequence, `</s>`. Swift's
`LLMLinguaXLMTokenizer.init(tokenizerURL:)` throws `TokenizerError.invalidAsset` with the failed check's message.
Rust's `check_xlm_tokenizer_pin` (`model_runtime_kit`, the core crate) returns `Err` with the same message for a failed
check, or a read or parse message for a file that cannot be read or parsed; it loads no tokenizer and no weights. The
Rust XLM-R scorer (`LLMLinguaRuntimeTokenScorer::new`, architecture `llmlingua2-xlmr-onnx`) runs it first and answers
a refusal `AssetMismatch`; the Swift scorer lets the `invalidAsset` error through.

## The model worker program, mootai (1.9.0; 1.11.0: built standalone, both ports, on ModelRuntimeKit)

Status (1.11.0): `mootai` is built standalone in both ports (Swift product `mootai`; Rust `[[bin]] mootai`). Built: worker protocol 6 (§ The mootai wire), per-chip slots with pull
pacing, the four load states, the no-GPU-after-refusal rule, `--gpu-first`, and the Rust CPU thread setting. Not yet
built: the roles, memory profiles and degrade, and a recycle that starts the fresh worker beside the old one (as built,
a model's child exits when idle and is recycled once its requests in flight have answered: § The mootai child,
Lifecycle and limits). mootx01 starts it: each product
process constructs one process-wide `MootAIChild`, which supervises one `mootai serve` child for each model the
process runs (§ The mootai child); the classifier and NuExtract worker subcommands of the product binary are gone.
Built (ADR 0054): one child per model, and moving a model down a unit after its child dies on a load or a run
(`mootai serve --start-unit`), so the Wait rule's bar (below) covers only the refused model. Built (ADR 0056): a
load and an unload end only on their answer or the child's exit, and no setting bounds them. Built (ADR 0058, 0062): the compile call (Swift
`ModelCompileAhead.compile`, Rust `compile_ahead::compile`), which also takes span encoders and pair scorers by model
id; in the serving child, the entry check and the compile-ahead queue for runtime backends and for span encoders and
pair scorers, whose loads walk this kit's ladder through `CoreAIModelLoad.load` (CORPUSKIT_SPEC); and a model with no
unit in place recorded waiting, with the reason
`compiled entry missing; compiling ahead`, or, when the walk skipped a unit and a lower unit then failed, with every
unit's reason in walk order joined by "; ", unless that lower unit failed on the asset itself (Swift
`RuntimeFailure.assetMismatch`, among them a file Core AI reports as not a model (`CoreAIDelegates.AIModelCacheError`
code 3); Rust `RungFailure::Asset` (an asset-class refusal: NoSuchFile, InvalidProtobuf, InvalidGraph)), which ends the model off with that
failure while the missing units stay queued, in both ports. Built (ADR 0077): the engine rung reads its own Core AI
entry through Core AI's lookup. Built: `mootai compile` and the install's call to it, the compile's GPU unit
barred after an engine refusal in its process, and the install's GPU rerun in a fresh `mootai` after a barred unit
(ADR 0079). Built: the GPU rung's entry check, through the same unit-taking Core AI lookup as the engine rung, so a
compile ahead compiles the GPU unit too; the CPU rung has no entry. Built (ADR 0080, 0082), in both ports: the check
again when a compile ahead ends. `mootai serve` subscribes the host it builds to the shared compile-ahead queue, so a
waiting model clears when its compile lands and a model running lower moves up between requests. Built (ADR 0107),
in Swift: the compile by model name with the caller's load of one unit, through which the serving child compiles a
missing Tiny unit ahead under `nuextract`.

**The SDK: ModelRuntimeKit owns the logic (1.11.0).** ModelRuntimeKit is the reusable model SDK, so any
product links it (an iOS app links it directly). It owns:
- **`ModelProcessPolicy` / `process_policy`:** the engine refusal rule, the GPU-first models, and Rust's ONNX Runtime
  thread count.
- **`ModelHost`**, in small pieces with no pipe or process code: `ChipLanes` (one running and one waiting slot per
  chip, in arrival order, work past the two refused rather than queued); the four load states (`ModelLoadStatus`);
  and hosting for span encoders, pair scorers, runtime backends (classify, generate) and an opaque hosted model (the
  Tiny extractor). Concurrent first calls of one kind and key share one load, in both ports: each kind keeps one
  in-flight load, a call that finds it joins it and runs no loader, the leader alone stores the model and records its
  placement, and every joiner gets that same value (encode and score run on it). A failure is recorded as before and
  reaches every joiner; once the load ends, success or failure, a later call is governed by the recorded load state
  (an unloaded backend loads again).
  A hosted model holds one value per model (1.17.0). A request for another type (exact type: Swift the `M` the
  value was first requested as equal to this `M`, Rust `downcast`) fails whether the first load is in flight or stored: Swift
  `ModelHostError.hostedAsAnotherType(model)`, Rust `Failed("<model>: hosted as another type")`. Its `make` is not
  called, nothing is recorded, and the stored value is kept. A joiner of another type whose in-flight load fails gets
  that load's own error; one whose load succeeds fails with the type error.
  `unloadAll(within:)` / `unload_all_within` (1.17.0) unloads every stored backend and forgets its state, and
  discards every backend load in flight when it is called: a discarded load stores nothing and records no state, unloads
  the backend it produced, and fails its leader and every joiner with `ModelHostError.unloaded` /
  `ModelHostError::Unloaded` (the package id), whether the loader succeeded or failed. It waits for those loads to end
  for at most the caller's `within` / `deadline` (a `Duration`, measured on the monotonic clock from the call, stored
  backends' unloads included); a load still running then is abandoned and its package id is returned, the ids sorted
  ascending (`[String]` / `Vec<String>`, empty when every discarded load ended in time). An abandoned load stays
  discarded, so it stores nothing whenever it ends. Once it returns no stored backend is held, every discarded load that
  ended has unloaded what it built, and each such package loads again on a call made after its load ends. A load that
  starts after `unloadAll(within:)` is called is not discarded; a call that joins a discarded load before it ends gets
  `unloaded` too. A Rust loader that panics is recorded off, unless its load was discarded, which records nothing and
  fails its joiners `Unloaded`. In Rust a load's discard check, its store or failure record, and its unlisting run under
  one host lock, so a call made after an unload never joins a load that has already settled (Swift gets the same from
  the actor). A cancelled Swift caller of `unloadAll(within:)` stops waiting at once and reports every discarded load
  still running; a Rust deadline past what `Instant` can represent waits without bound. Span encoders, pair scorers and
  hosted models are not unloaded by it.
  `unloadBackend(_:)` / `unload_backend` (1.17.0, one name and one meaning in both ports) unloads one package's stored
  backend, forgets its state, and discards that package's backend load in flight on the same terms: the load stores
  and records nothing, unloads what it built, fails its leader and every joiner with `unloaded`, and the package loads
  again on a call made after the load ends. It returns without waiting for that load. Other packages' backends and
  loads are untouched. The discard is per package: each package carries the epoch its loads were last discarded at,
  and a load listed before that mark is discarded.

The host loads models only through loaders it is given, behind its own protocols (`HostedSpanEncoder`,
`HostedPairScorer`, `ModelRuntimeBackend`). The kits that own the models supply them, and the product registers them
(ADR 0002):
- CorpusKitProviders' `CorpusKitHosting` / `hosting`: the span encoder and the pair scorer;
- FactExtractionKitProviders: the Tiny extractor, the Arctic selector, the finder members and the judges;
- LatticeLibProviders: the lattice classifier (LATTICELIB_SPEC § 11);
- this kit's own providers: LLMLingua-2.

Each loader serves only the architectures of its own kit's models, and no model is served by two loaders.
A kit registers a loader as `ModelBackendRegistration` / `BackendRegistration` (a name, which packages it matches, its load) and a wire operation it serves as `MootAIOperation`. A package loads through the one registration that matches it, through `backends` when none matches, and is not hosted when two or more match. A request no registered operation serves is answered at once, `modelOff`, and takes no slot.
ModelRuntimeKit still depends only on libs.

The ladders read the host's rule from ModelRuntimeKit: CorpusKit's encoders (`EngineLoadPolicy`,
`OnnxGraphSet`), this kit's Core AI load (`CoreAIModelLoad`, which the fact chain's and LLMLingua's Swift loaders
use; § The compute ladder) and LLMLingua's Rust ONNX loader. Merging CorpusKit's encoder ladder into ModelRuntimeKit
is still planned.

An engine refusal is the Neural Engine's: Core AI's, and Core ML's on macOS. Only a failure of the neural-engine
rung's load can be one, and each port names its set by the error (ADR 0087):
- Swift (`ModelProcessPolicy.isEngineRefusal`): a `ModelEngineRefusal`; an error whose text says `transient`, as
  Core AI's resource refusal (`Code=54 "no ANE resources (transient; retry)"`) does and as the engine guard's refusal
  (`CoreAIEngineRefusal`, the form `Code=54` takes, since Core AI logs it and throws nothing) does; and an error whose
  text names `KernelError`, which is how Core AI fails an engine load while another process holds the engine.
- Rust, on macOS's Core ML NPU rung: Core ML's `Failed to create MLModel` … `execution plan`, the same contention
  (`process_policy::is_coreml_contention`, read through `rung_error_to_rung_failure`), and a plan the caller's engine
  check finds refused in the process log (CORPUSKIT_SPEC § The Neural Engine rule).

Any other engine failure is a failed rung: an asset exported without the ladder's entrypoints, the purge signature
(CORPUSKIT_SPEC § The Neural Engine rule), any other error Core AI throws. A refused engine program followed by a
GPU load in the same process aborts it in Apple's MPSGraph (§ The mootai child, Why a child), except after Core AI's
own GPU fallback (Under Wait, below). An ONNX NPU provider on
Windows or Linux that fails a load is a failed rung, not an engine refusal, and the walk goes on to the GPU rung.

Under Wait:
- An engine refusal ends that model's load and is noted for the whole process (`noteEngineRefusal`).
- From then on, every GPU rung of those ladders in the process is refused the same way (`gpuLoadBarredReason`), so
  the process performs no GPU load after a refusal. The process is the model's own child (§ The model worker program,
  One child per model), so this bars only the refused model. That model goes on GPU-first in a fresh child for the
  same run (§ The mootai child, Refusals), and no other model is touched.
- Core AI's own GPU fallback is not such a stop (Swift, `CoreAIModelLoad`). When a compile for the engine fails, Core
  AI compiles the whole graph for the GPU itself, throws nothing, and MPSGraph logs `Full compile with ANE as
  preferred device failed` (measured by the ModelRuntimeKit order, with no abort after it). A refusal whose evidence
  carries that line is recorded as a failed engine rung, is not noted for the process, and the ladder walks on to a
  fresh GPU load in the same child: Core AI has already compiled for the GPU there. The engine guard hands over
  every marker line it read (CORPUSKIT_SPEC § The Neural Engine rule), so the line is seen wherever it falls in the
  log. A refusal without it stops the load as above. A load failure Core AI throws outside the set above is a failed
  rung.
- LLMLingua's loader gives a refusal or a barred GPU rung as `ResourceDenied`. In Rust the two stops are one failure,
  so its waiting reason is the fixed `LOAD_STOPPED_BY_REFUSAL_RULE` text (a `mootai_wire` constant). Swift's carries the evidence: the engine's
  refusal text, or `gpuLoadBarredReason`. The state, error code and restart hint agree across ports; the reason text
  does not.
- Known exclusion: the Rust candle ladders outside this kit have no engine rung and do not read the rule, so a candle
  Metal load can follow an engine refusal in the same process. The providers crate builds no candle backend, and the
  Rust token scorer accepts only the onnx architectures.

A refusal on a run (a shape first used after the load) counts like one at load: the model is dropped and `waiting`. A
fact-chain model or a Rust backend starts GPU-first when its load label or package id is named in `--gpu-first`; that
is the value its waiting reason gives.

This kit's `MootAIWire` / `mootai_wire` translates protocol 6 to the host and back, still with no
pipe code. The executables keep only main, argument parsing and the pipe loop.

**As built.** `mootai [serve] [--span-encoder <dir>] [--pair-scorer <dir>] [--gpu-first <model>]...
[--start-unit <gpu|cpu>]` and, after `--`,
the Tiny extractor's options (Swift `CoreAINuExtractWorkerConfiguration.workerArguments`, Rust `NuExtractWorkerConfig::worker_arguments()`; the parent's `MootAIChild` appends them). Rust also
takes `[--threads <n>]`: the ONNX Runtime intra-op count, defaulting to 75% of the cores (at least 1), for every
session the process makes.

`mootai compile <package-dir>... [--unit neural-engine|gpu|cpu]... [--selector <finder-dir>]` compiles each installed
package's models on each named unit, every unit when none is named (Models compile at install, not on first use,
below): a finder's or a judge's, and the span encoders and pair scorer of the required-model list, which the product
runs in `mootai` (§ The mootai child, The product's encoders; ADR 0157). Both ports take a package folder named for
the required span encoder or pair scorer (`arctic-embed-s-w60`, `ms-marco-minilm-l6-cross-v1`) without an install
record and compile it through CorpusKit's host loaders, on every unit asked. Status: `minilm-l6-v2-w60` (linux only) has no
host loader in the Rust `mootai` yet. `--selector` names the installed finder package a judge compiles against. Before each compile it
prints `compiling <model> on <unit>`, and after it one line per unit, `<model> on <unit>: <outcome>`, where the outcome
is `compiled`, `already compiled`, `nothing to compile`, `barred by an engine refusal` or `failed, <reason>`. A package
it cannot read gets a `failed` line for each unit. It exits 0 whatever the outcomes, and 64 on a usage error (no
package directory, an unknown unit or argument).

`barred by an engine refusal` is the GPU's alone (ADR 0079). After an engine refusal in a process, that process makes
no GPU load (§ The compute ladder, Under Wait), so a GPU unit on the model's ladder that comes after a refusal in the
same `mootai compile` is not compiled and reads `<model> on gpu: barred by an engine refusal`, in both ports. A unit
that is not on the model's ladder is `nothing to compile`, refusal or not. So is a unit on the ladder whose engine
keeps no compiled entry to check (Models compile at install, not on first use, below): the CPU rung of a Rust ONNX
session, and today, off macOS, every Rust ONNX unit, since a provider's own compile cache there is not read yet. A
unit whose entry is unreadable (below) is never `nothing to compile`: it is compiled as a missing unit is, so its line
reads `compiled` when the load succeeds and `failed, <reason>` when it does not, the reason then naming why the entry
could not be read, such as OnnxRuntimeLib's cache-directory error (ADR 0127). The CPU is never barred. A Rust finder, judge or Tiny model whose ONNX Runtime does not initialize fails its load before any
walk, in the no-rung failure (§ The compute ladder: there is nothing to run the model on), so every named unit reads
`<model> on <unit>: failed, <reason>`, the CPU included; `nothing to compile` is only for a unit a walk reaches
(ADR 0114). The compile loads through the loader the model worker program registers, and `<reason>` is the first line
of the error that loader gives its host: `unavailableBackend` for a finder or judge, whose loader returns a
`RuntimeFailure`, which carries no text, and the runtime's status for the Tiny, whose loader returns the walk's failure
(§ The compute ladder; ADR 0151, ADR 0154). So the compile line and the host's `Failed` name the same failure. `mootai compile`
does not compile the barred unit again itself: the installer does, in a fresh `mootai` (INSTALLER_INTERFACE, Compiled
ahead of use).

It hosts:
- the Arctic span encoder and the MiniLM pair scorer;
- every package the registered loaders serve (above); in Rust a judge needs an estate's activation and is otherwise
  `off`;
- the Tiny extractor, through the Tiny worker's loop and engine.

Nothing is copied. How requests run:
- A request runs on the lane of the chip its model runs on: where it loaded, or before the load the unit the load
  starts at.
- A third request for a full lane is answered at once with `noSlot`.
- `health`, a malformed request, and a request for a model that is waiting or off take no slot.

Load states:
- An engine refusal leaves the model `waiting`, its reason naming the `--gpu-first` value to restart with.
  That value is read with `ModelLoadStatus.gpuFirstValue` (Swift) / `ModelLoadStatus::gpu_first_value` (Rust):
  nil / `None` in any other state, when the hint has no closing quote, or when the value is empty. A refusal reason
  may contain the hint text (the value is read after its last occurrence); a model id or load label must not contain
  it. The value ends at the reason's last quote, so text after it is ignored. Both ports search the reason literally,
  Rust by byte and Swift by Unicode scalar, so they agree on every reason, including a model id that opens with a
  combining mark.
- A model the process does not host, or whose load failed any other way (such as an asset exported without the
  ladder's entrypoints), is `off`.
- A model started GPU-first reports `runningLower`.

Measured 2026-10-13 on this Mac, with the Neural Engine held by another process, in both ports:
- Arctic and MiniLM were `waiting`; no GPU load followed and the process did not abort.
- Restarted with both GPU-first, they ran on the GPU with the same answers in both ports (MiniLM 6.14 / −10.73;
  Arctic vectors equal to three decimals).

**Bench (1.12.0).** `mootai bench --kind encoder|pair|classifier|nuextract --inputs <file> [--model <path>]
[--repeat N] [--stress] [--gpu-first <model>]...` (Rust also takes `[--threads N]`; nuextract takes the worker's
options after `--`). It prints one JSON object. The timed items run at least as long as the stack sample (its 2 s and a 0.5 s margin),
so the sample always sees them run: `items` is `inputs × repeats` or more.

The workload is ModelRuntimeKit's `ModelBench` / `model_bench`; the extractor's is FactExtractionKitProviders'
`benchExtraction` / `bench_extraction`. The clock is passed in. A run is:
- **The first call,** timed as `loadSeconds`. It loads the model, and for an encoder, a scorer or the extractor it also
  runs the first input.
- **Then `inputs × repeats` timed items, or more** until they have run the sample's length, reported as `msPerItemMedian` and `msPerItemP95`, nearest rank, over the
  items that succeeded.
- **`failures` and `firstFailure`.**
- **The host's `loadState`.** It carries the unit, a fallback, a refusal (`waiting`) or `off`.

The executable adds the process facts:
- **`peakResidentBytes`,** the process's peak resident size, in bytes. On unix it is from `getrusage`. On Windows it is
  the process's `PeakWorkingSetSize` from `GetProcessMemoryInfo` on the current process.
- **`stackSample`,** on macOS only: frames counted in a two-second `sample` of the process (`/usr/bin/sample`), taken once the load has succeeded. It is absent on
  every other platform, because the frames it counts are the Neural Engine's and Metal's. Only
  the call graph section is counted: not the summary sections after it, nor the `Binary Images` list, which names the
  engine's frameworks whether they ran or not. Neural Engine frames are `ANERegionCallOpHandler`,
  `H11ANE`, `ANEServices`, `AppleNeuralEngine` and `_ANEClient`; GPU frames are `MTLCommandBuffer`, `AGXMetal`,
  `IOGPU` and `MTLDevice`. A placement is the load path; the sample is the proof.
- **`stressProcess`.** Under `--stress`, a second `mootai bench --hold` with the same arguments, less any
  `--gpu-first` and its value, in either form (`--gpu-first <model>` or `--gpu-first=<model>`), loads the model on the Neural Engine 5 s ahead of the run. It then runs the workload pass after pass,
  pausing a second after a pass whose model is waiting or off. It holds the model until the bench kills it on any exit
  path, or until its parent has gone. On unix the holder sees its parent go when its parent pid changes. On Windows the
  bench adds `--parent <its pid>` to the hold arguments. At start the holder opens that process for `SYNCHRONIZE` and
  `PROCESS_QUERY_LIMITED_INFORMATION`; it exits if the open fails, if the process was created after the holder (a
  reused pid), if either creation time cannot be read, or if no `--parent` was given. Between passes it exits once the process handle is signalled (`WaitForSingleObject(handle, 0)` returns
  `WAIT_OBJECT_0`) or the wait fails (`WAIT_FAILED`). The Swift port is macOS only and unchanged.
  The `--stress` to `--hold` rewrite and the `--gpu-first` drop apply only in flag position, before any `--`: option
  values and the options forwarded after `--` (the nuextract worker's) reach the holder verbatim. Both ports do this.

Inputs are one per line:
- encoder: a text;
- pair: query and passage on one line, separated by a tab;
- classifier: `--model` is a package descriptor JSON file, and each line is a JSON object (`text`, `labels` [`id`,
  `text`], `multiLabel`, `taskRecipe`, `limit`);
- nuextract: a prompt, bounded at 2,048 input tokens.

**One program runs every model.** `mootai` is a separate executable in each port: Swift on Core AI, Rust on ONNX
Runtime. The daemon (`mootx01`) contains no model code once the build is wired in. `mootai` holds models and the text
it is given, never estate data: it never opens a database. `MootAIChild` is macOS only; there are no child processes on iOS.

**One child per model (ADR 0054).** The daemon runs each model in its own `mootai` child over a private pipe (no
listener, no socket) and serves every estate it hosts through those children. Separate daemon processes each have
their own children. So a crash, a hang or a kill ends only that model's child, and no other model is touched; the
daemon restarts it. Bob, 2026-12-14: "Each model should run as a child process so a kill doesn't impact other
models".

**The daemon owns the queue and the pace.** Durable work stays in each estate's queues. The daemon reads records,
applies the sensitivity checks, sends text, and marks work done only when results return, so a worker crash loses
nothing: the daemon resends. `mootai` buffers only the request running and at most one waiting per chip.

**Slots per chip, pull pacing.** `mootai` has one running and one waiting slot for each of the Neural Engine, the GPU
and the CPU, so different chips work at once. Every reply reports the free slots per chip; the daemon sends exactly
that many next requests. The only thread setting is the CPU thread count (target 60-80% of the machine); the Neural
Engine and GPU are reached only by requests in flight.

**`mootai` alone places models, one model at a time (ADR 0054).** Requests name a model, never a chip. For every
model, Core AI on Apple and ONNX Runtime on Windows and Linux alike, a run tries the NPU. If that fails it falls back
to the GPU for that run, and if that fails, to the CPU. Every step is recorded, and the fallback is that model's
alone. A failure includes a child that dies on the load or the run: the daemon restarts that model's child one unit
lower for the same run (`mootai serve --start-unit gpu`, then `cpu`; § The mootai child, Failures). No GPU load
follows an engine refusal in the same process (that sequence aborts it in Apple's MPSGraph), so after a refusal the
model goes on GPU-first in a fresh child; Core AI's own GPU fallback is the one exception (§ The compute ladder,
Under Wait). A better unit is retried later, between requests and never mid-request (ADR 0080); until the check after
a compile ahead is built, that is when the model's child starts again (§ The model worker program, Status).

**A failed load is detected, never timed (ADR 0054, ADR 0056).** A load in a model's child, the compile it runs
included, fails only on what happened, and the parent sees both signs: the engine returned an error (Core AI's
`loadFunction` error, an ONNX Runtime session error), which the child answers; or the model's child exited (VitisAI's
access violation, 0xC0000005, ends it on Windows), which ends its pipe. Either fails the rung, and the model goes on at
the next unit for that run. No timer, idle period or deadline marks a load or a compile failed, and no test decides
one failed by elapsed time: a load still compiling is still loading. The `within` of `unloadAll(within:)` /
`unload_all_within` is no such deadline: the call itself discards the loads it finds, and the bound only ends its
caller's wait. A load still running then is returned as abandoned and is recorded as nothing, failed included.

**What a Core AI compile reports (ADR 0059, ADR 0060).** The ModelRuntimeKit order measured these three signs on
macOS, each read by its exact phrase in the child's own process:
- **The load throws** (for example `NSCocoaErrorDomain` 3840, within milliseconds). The rung fails.
- **The engine guard reads the MPSGraph refusal line in the child's own log** (`CoreAIEngineGuard`; CORPUSKIT_SPEC
  § The Neural Engine rule). That is the engine refusal, and it follows the Wait rule (§ The compute ladder). A
  compiler rejection shows as this same line. The child's own debug log carries
  `[proxy compileModel:...] returned success=0 ... compiler Code=1` in the same millisecond, nothing is thrown, and the
  model would otherwise load on the GPU.
- **The child aborts on a corrupt program** (`LLVM ERROR` "cannot unwrap empty odiec_module_t", exit 134, nothing
  thrown). That is a child death on the load, and the model moves down a unit (ADR 0054).

Nothing outside the child's own process is read. A user who is not an administrator cannot stream aned's log (`log`
refuses it, exit 77), and the compiler process exits after every compile, before aned logs the outcome, so its end
says nothing. A held compile reports nothing: no error, fault or exit appeared in a 2.5 h hold, and the compiler runs
one network at a time for the whole Mac. So a held compile is still compiling, and no timer ends it. At install, the
install waits for it (INSTALLER_INTERFACE, Compiled ahead of use). At use, only that model waits, and no request waits
on it (Models compile at install, not on first use, below). Open: the engine refusal (`Code=54`) has not been provoked
live. It needs a multi-GB model held for minutes.

**Four load states, and the daemon never gives up.** Every model is: running on its preferred unit; running lower
(recorded); waiting for resources (work stays queued and is retried); or off (missing or broken, reported). Waiting is
never surfaced to a caller as a failure.

**Preferences.** Memory profile: `auto` (default; `mootai` decides), `low`, `medium`, `high`. Degrade: on (default;
`mootai` steps down within the profile and reports each step) or off (it never substitutes; it reports that it cannot
run as configured, the daemon warns the user, and the work waits).

**Lifecycle and caches.** A worker exits when idle and is recycled while busy (a fresh worker starts beside it and
takes over before the old one exits); the limits are settings.

**Models compile at install, not on first use (ADR 0058).** `mootx01 install`, `mootx01 upgrade` and
`mootx01 models install` compile every installed model ahead of use, in both engines (INSTALLER_INTERFACE, The install
routine). Each model is compiled on each unit of its ladder the machine has, into the persistent cache its load at use
reads (Core AI's compiled cache; for ONNX Runtime, the provider's own compile cache where it keeps one). A unit that
loads from its compiled entry is not compiled again (a Core AI load from the cache took 68 ms). One whose load meets
the purge signature is cleared and compiled (CORPUSKIT_SPEC § The Neural Engine rule). The install's clear of stale
Core AI entries (Compiled Core AI cache, INSTALLER_INTERFACE) runs first, so what it removed is compiled afresh. So a
first use loads
from the cache: J-v23 on the NPU compiles in 9,415 s and loads from the cache in 9.7 s. The compile runs in `mootai`,
the program that loads the model at use, because Core AI keeps its compiled entries per process, in the process's
cache folder (§ When an entry goes missing, An OS update; § The mootai child, A death clears the package's compiled
entries). A compile fails as any load does, on an engine error or the
child's exit, never on time (A failed load is detected, never timed, above).

A load at use never compiles inside a request. Before a rung loads, it checks that the model's compiled entry for
that unit is in place: for Core AI, the entry that unit's own load reads, inside the asset's directory of
INSTALLER_INTERFACE, Compiled Core AI cache. An entry counts for a unit only when that unit's load reads it. Core AI
keeps one entry per unit: the engine's and the GPU's each sit under their own options key in the asset's directory,
with the same contents, and only Core AI's lookup for that unit's options (`AIModelCache.model(for:options:)`, which
compiles nothing) tells them apart, so a Core AI rung's check asks that lookup (ADR 0077). The GPU rung therefore has
an entry to check, and the install compiles it. A unit whose
engine keeps no compiled entry has nothing to check. A unit whose engine keeps one that cannot be read has an
unreadable entry (`ModelCompiledEntry`'s fourth value, beside in place, missing and nothing to check): in Swift, Core
AI's entry path cannot be read, or the asset's `main.hash` is missing, cannot be read or is not 32 bytes; for a Rust
ONNX session on macOS, the model cache directory or a plan folder in it that names the graph cannot be listed, or a
compiled partition's model in it cannot be read, or the
loader could not have the directory because `default_cache_dir` failed (§ The compute ladder, Rust ONNX sessions). A
Core AI lookup that fails reads as missing. Every walk tries an unreadable rung: it is never skipped and never
compiled ahead from a walk, so the rung's own failure, such as OnnxRuntimeLib's cache-directory error, is its reason,
and a compile treats it as missing (`mootai compile`, above; ADR 0127, ADR 0131). For Rust ONNX sessions the one entry read is Core ML's on macOS (`onnx_compiled_entry`, § The compute
ladder, Rust ONNX sessions); a provider's own compile cache off macOS (VitisAI, the Linux NPU providers) is not read
yet, so those rungs have nothing to check and compile at their first load. When an entry is missing, that rung is not
tried now. The model
goes on at the next unit whose entry is in place, recorded as running lower, and `mootai` compiles the missing unit
ahead, out of any request, as the install does. The better unit is retried later, between requests, when that
compile ends (below). The rung is skipped by every walk, inside a compile-ahead capture or outside one (ADR 0108).
Only a captured walk, a serving child's load, queues the missing unit, with the reason `<unit>: compiled entry missing;
compiling ahead`. A walk outside any capture (a load in a process that is not a serving child: CorpusKit's non-hosted
open, in a product that links the kits directly and has no child, such as an iOS app) skips the rung with the
reason `<unit>: compiled entry missing; not compiled at use` and queues nothing. A product process's encoder lanes
make no such walk: their span encoders and pair scorer load in their `mootai` children, inside the serving capture
(§ The mootai child, The product's encoders; ADR 0157). Status: GeniusLocusKit's lanes in `mootx01` and
`mootx01-daemon` still load them in process, outside any capture, so a Swift lane skips its Neural Engine and GPU
rungs on every load and places on the CPU, and its engine re-attempt answers `stayed`. An ONNX unit's plan is compiled for
it by the next `mootai compile` (the install, `mootx01 upgrade`, `mootx01 models install`), since every process reads
OnnxRuntimeLib's one model cache directory, or by the linking product's own call to the compile (Rust
`compile_ahead::compile`). A Core AI entry is read only in the cache folder of the process that loads (When an entry
goes missing, An OS update; ADR 0150), so a `mootai compile` fills only `mootai`'s: a Core AI walk in another process
finds an entry only when that process compiles it itself (Swift `ModelCompileAhead.compile`, as the install calls it).
The product compiles only in `mootai`, so a bundled product app, which loads in its own process and compiles nothing,
keeps no entry of its own (ADR 0153). Such a walk
that tried no rung ends with the no-rung failure, since no compile ahead is coming for it to wait on. Swift's is
`ModelComputeLadder.NoRung`, the twin of Rust's `WalkFailure::NoRung`: its reason joins each skipped unit's
`<unit>: compiled entry missing; not compiled at use` with `; `, as Rust's does. `CoreAIModelLoad` throws it to its
caller as it is, since `RuntimeFailure` carries no text: the model host records the model off with that reason, and
where the failure is classed as a `RuntimeFailure`, as the child's answer on the wire is, it is `unavailableBackend`,
as Rust's host classes a loader's failure that names no `RuntimeFailure` (ADR 0139). A Swift walk inside a capture
never ends with it: there the walk waits on the compile it queued (ADR 0137). A model held to
one live load per process (the Swift Core AI Tiny, FACTEXTRACTIONKIT_SPEC § Compiled at install) is not compiled ahead
in a child that holds it live: that compile is refused `resourceDenied` and recorded, and the unit is compiled by the
next `mootai compile`, or ahead in a child that holds no live load of it (ADR 0084). A compile ahead is queued under,
and its outcomes name, the model name the host records the model's load state under: a runtime package's id, a span
encoder's or pair scorer's model id, the Tiny's `nuextract`; so the check when it ends (below) matches the host's
record. A model the child loads from its start options rather than from a package descriptor (the Tiny) compiles
through a compile by model name that takes the caller's load of one unit (Swift
`ModelCompileAhead.compile(model:units:announce:_:)`), the same pinned compile of each unit the descriptor and
span-encoder compiles run. A load the model's claim refuses is the outcome `failed("resourceDenied")`, as any failed
compile load is `failed` with its reason; the outcomes gain no case for it (ADR 0107). Rust compiles its Tiny by model
name through the compile closure the Tiny's load passes to `compile_ahead::load_at_use` under `nuextract`, since on
macOS the Tiny's NPU and GPU rungs read Core ML's compiled entry (FACTEXTRACTIONKIT_SPEC § Compiled at install;
ADR 0142). A model with no
unit in place is waiting, with the reason `compiled entry missing; compiling ahead`. A walk that skipped a unit for
a missing entry and then failed a lower unit is waiting too, with every unit's reason in walk order joined by "; "
(for example `gpu: compiled entry missing; compiling ahead; cpu: <failure>`); the host marks it as waiting on a
compile, and only a marked wait clears when a compile lands, so a wait on an engine refusal never clears. A lower
unit that fails on the asset itself (in Swift, a file Core AI reports as not a model
(`CoreAIDelegates.AIModelCacheError` code 3), classed `RuntimeFailure.assetMismatch`; in Rust, a model file missing or
not a model, `RungFailure::Asset` (an asset-class refusal: NoSuchFile, InvalidProtobuf, InvalidGraph), or graphs
whose geometry the loader's check refused (§ The compute ladder, Rust ONNX sessions; ADR 0149)) is the
exception: the walk tries no further unit and the model is off with that failure, while every missing unit is still
queued for its compile. Swift meets no missing file in a walk: `CoreAIModelLoad` refuses a model whose asset file is
missing before the walk, as `unavailableBackend`. Built: this asset-class stop, in both ports, the refused geometry
included. The child answers its requests
`waiting` (§ The mootai child, Answers), which is not a failure: the work stays in the caller's queue and is sent
again (The daemon owns the queue and the pace, above), and the host holds no work of its own. When a compile ahead
of a unit ends `compiled` or `already compiled`, that unit's entry counts as in place: the compile has just read it,
so the host does not read it again (ADR 0082). The host hears of the landing through the shared compile-ahead queue,
to which `mootai serve` subscribes the host it builds, in both ports (Swift
`ModelHost.recheckingAfterCompiles(on: ModelCompileAheadQueue.shared)`, Rust
`ModelHost::recheck_after_compiles_on(&CompileAheadQueue::shared())`). A bench host and `mootai compile` do not
subscribe, so a landing there moves nothing. A compile that lands while the model's load is in flight is kept and
applied when that load settles. Then:
- a waiting model loads on that unit, and the next request sent runs there;
- a model running lower moves up to it between requests (ADR 0080): once its requests in flight have answered, and
  before it takes the next one, its child is restarted and loads on the better unit, as a refusal's restart waits for
  the requests in flight (§ The mootai child, Refusals). No request moves mid-request, and none waits for the child to
  exit idle. The restart would end any compile still running or queued in that child, so a move-up waits while the
  model's compile-ahead queue holds a job for it, and happens once the last of them ends (ADR 0082). When more than one
  unit lands before then, the move-up goes to the best of them: a later landing of a worse unit never replaces a
  better target. The parent learns
  of a landing from an answer's load state, so a model that is idle when its compile lands serves one more request on
  the lower unit before it moves.
- A model in its GPU-first set (§ The mootai child, Refusals) does not move up to the engine: the set lasts until its
  child exits idle, and a restart to move up keeps it.
- A landing, and a move-up held for the model's queued compiles, lasts only while the model runs lower than the
  landed unit. When the model's state changes to anything else (an engine refusal's waiting, off, or running on that
  unit or a better one), the landing is dropped. A discarded load (`unloadAll(within:)`, `unloadBackend(_:)`, above)
  settles nothing, so a landing kept for it is dropped when it ends, unless another load of the
  model is then in flight, which keeps it. Either way, the model's next load reads its own entries, so nothing that
  landed is lost (ADR 0099).

**When an entry goes missing (measured by the ModelRuntimeKit order, ADR 0062).** Core AI never recompiles on its own
while the product's entry is in place: a load with the entry present is a cache hit. An entry goes missing in five
ways, and each takes the rule above:
- **A refused Core ML plan (Rust ONNX sessions).** The clear after an engine refusal removes the graph's plans, the
  rung outcome's for a refused session build and an engine check's for a refusal it makes itself, so `coreml_entry`
  reads the graph missing (§ Rust ONNX sessions; ADR 0095, ADR 0106).
- **A death clears it** (§ The mootai child).
- **An OS update.** The entry's path holds the OS build:
  `~/Library/Caches/coreai-cache/<kern.osversion>/<folder>/<main.hash>/<options key>/`. `<folder>` is the process's
  cache folder: its bundle identifier when it has one, else its process name (`CoreAICompiledCache.cacheFolderName`;
  ADR 0150). A test run under `xcodebuild` reads `com.apple.dt.xctest.tool`; the product's processes are bare
  executables, so each reads its own name. After an update every entry
  made before it reads as missing, and every model runs lower or waits while `mootai` compiles it again.
- **A storage purge.** Core AI marks the entry purgeable, so macOS may remove it under storage pressure.
- **A purge of aned's copy.** aned keeps its own copy of the program, which the user cannot read. When macOS purges
  that copy while the product's entry stays, every engine load fails within milliseconds with the purge signature. The
  engine guard clears the product's entry and aned's copy and loads nothing more in that request (CORPUSKIT_SPEC § The
  Neural Engine rule), so the unit is a missing entry. The clear is ModelRuntimeKitProviders'
  `CoreAICompiledCache.purge`, the one clear for this case; the public purge and the ladder's counted form run the
  same two steps. The steps are: Core AI's `AIModelCache.deleteEntries`, which drops aned's copy, and then the removal
  of the asset's directory under the product's cache folder, the same exact-path removal a refusal's clear makes.
  `deleteEntries` alone leaves the product's entry in place, and every later load then reads it again and fails
  (measured by the ModelRuntimeKit order; ADR 0235). The purge needs no entry in place, and it returns the asset
  directories it purged, as the INTERFACE states. The directory holds every unit's entry (ADR 0077), so the purge
  leaves the GPU's entry missing too. The ladder's own clear (`CoreAIModelLoad`, after an engine failure that is not a
  refusal) runs only where the cleared units are compiled again out of any request: in the serving child's
  compile-ahead scope, which records the units missing and compiles each again, the GPU included; and in a pinned
  compile (`mootai compile`, ADR 0093), which retries the pinned unit once after a purge, whether its entry started in
  place or missing, and then compiles again every other unit whose entry was in place before the load and is missing
  after it. A pinned compile purged twice fails with `purged compiled program: <assets>; assets cleared: N[; cleared
  again: M][; clear failed: X][; clear failed again: Y]`. N counts assets: when the first clear succeeds, every asset
  in the package; when it throws, only the assets whose compiled entry that clear removed and of which no copy
  remains in any OS-version folder, so an asset with no entry is not counted. M counts the compiled entries the
  second clear removed, those removed before a throw included (0 when it found none). X and Y are the first and
  second clears' failures, each asset's failure within one clear joined by "; ". Anywhere else the purged entry stays and the load
  walks on to the next unit, since a cleared entry there would be compiled by the next load, inside a request.

No load inside a request compiles.

The purge of aned's copy above takes the cache root (in the product `~/Library/Caches/coreai-cache`) and touches
nothing outside it: it removes the asset's directory under every OS-version folder of that root's cache folder,
since an older OS's folder is never read again, and it runs `deleteEntries` only for the product's default root, so
a test that passes a scratch root gets the directory removal alone and never reaches the real cache (ADR 0251). In a
pinned compile's purged-twice text, a failed `deleteEntries` never zeroes the counts and shows only in its own
clause: an asset whose delete failed but whose entry the clear removed still counts in N (ADR 0271). An asset whose
delete succeeded but whose entry stayed is not counted in N: it shows under its clear's failure clause (ADR 0299).
The counts are Swift's alone, since Rust has no purge.

**Standalone.** `mootai` runs without the daemon for testing and qualification: `mootai bench` drives a model with a
fixed workload and reports placement (stack-sampled), speed, memory and refusals.

## The mootai child (from FactExtractionKit, ADR 0002)

This section and the two after it come here from FactExtractionKit unchanged in behaviour (ADR 0002): the bytes
on the pipe do not change, and the protocol stays at version 6. The child, its wire and its worker loop depend on no
kit; they record placements and load states in this kit's own types.

**Why a child.** Core AI caches a Neural Engine model as a precompiled graph with no original module. When the
engine refuses a program (ANE Code=54), MPSGraph asserts "Unable to use cached specializations and original module
not available" and the process dies with SIGABRT. Nothing is thrown, so no in-process path can turn the refusal into
a typed error. A model that runs in the child can therefore kill only the child.

**What it is.** One supervised `mootai serve` child per model (§ The model worker program, One child per model;
ADR 0054), over a private pipe, in worker protocol 6 (§ The mootai wire); the child answers through `MootAIWire` /
`mootai_wire`. Swift `MootAIChild` (macOS) and Rust `mootai_child::MootAIChild` are the parent's side: a router keyed
by package id or model name over one model child each (Swift `MootAIModelChild`, Rust `pub(crate)` `model_child`),
which owns that model's process, breaker, GPU-first set, start unit and reap. In Swift `host`, `childLaunches` and
`stopIfUnused` are async. Cloning a Rust `MootAIChild` shares its children; a child is killed when the last clone
and every backend over it have gone. The child is the product host in both ports. Swift's
`ProcessModelRuntime.installMootAIChild` installs it in the process-wide `mootaiChild` slot; `tinyFactory` and
`ProductNativeFactory` both use that slot. The `mootai` product's Swift target is `MootAIProgram`
(`MootAICommand`), and Rust's is the `mootai` binary in `apps/mootx01/rust`. The Tiny engine inside the Swift child
is `CoreAINuExtractInlineFactExtractor`, reached through `MootAIWire`, not a compile-time alternative parent host.
Rust's `mootai serve` records the ONNX Runtime library path `recall_compression.ort_library` from the product
configuration directory before it answers a frame (MOOTX01_CLI_SPEC), so the Rust ONNX judge loads in the child
without `ORT_DYLIB_PATH`; a library named only in a transient estate's own settings does not reach the child.

**The executable.** MootAIChild is refused at init (unavailable, mootai executable is unavailable) unless its path
is a regular file with at least one exec bit set (owner, group or other), symlinks followed. A directory, or a file
with no exec bit, is refused in both ports. The check starts no process.

**What it hosts.** Two kinds of model:
- Packages loaded through the child (`backend(descriptor:judgeTemplateSHA256:)` / `backend`), each a
  `ModelRuntimeBackend` (`MootAIBackend`): `classify` for the finder members, the Arctic selector, the lattice
  classifier and the judges, `generate` for LLMLingua's token scores from either export, fp16 or w8a16 (ADR 0155).
  A package's own backend in the child refuses the task it does not serve. The child admits a package only when a registered loader serves its architecture
  (§ The model worker program), and hashes every listed file again (`validateAssets`) before that loader builds the
  backend, so a reload in a new child runs the bytes the manager admitted. A package whose descriptor differs from
  the one sent is refused (`assetMismatch`). The loader's own checks follow; a judge is read again from its directory
  against the digest sent (FACTEXTRACTIONKIT_SPEC § Judge stage). The hosted sets differ by port (§ Known gaps). A
  package the child refuses fails the load with the child's `RuntimeFailure`. A package no registered loader serves is
  refused `unsupportedPackage`. A package that a kit's registration matches loads only in the child: when the process
  has no mootai child installed, its load fails `unavailableBackend` in both ports, as the Tiny's does, and the
  process does not load it itself.
- Models named in the child's start options (`MootAIHosting`): the span encoder's directory (`--span-encoder`), the
  pair scorer's (`--pair-scorer`) and the Tiny extractor's configuration, its worker options after `--` (Swift
  `CoreAINuExtractWorkerConfiguration.workerArguments`, Rust `NuExtractWorkerConfig::worker_arguments()`, each port's
  own worker options). Each model in the GPU-first set adds `--gpu-first <value>`, sorted, so a restart's arguments do
  not depend on the order the models were refused in, and a child moved down after a death adds
  `--start-unit <gpu|cpu>` (Failures, below), all before `--` and the worker options
  (`MootAIHosting.arguments(gpuFirst:startUnit:)`). Without the extractor's options mootai answers every
  extraction `modelOff`.

**The product's encoders (ADR 0157).** A product process (`mootx01`, `mootx01-daemon`, both ports) runs the span
encoder of each encoder lane, and its pair scorer, in a `mootai` child, as every other model runs (§ The model worker
program, One child per model). A lane's encodings go to the child hosting that model as `encode` and its pair
scoring as `score` (§ The mootai wire), through CorpusKitProviders' encoder and scorer over the child
(CORPUSKIT_SPEC § 12.4), and the process loads no encoder or scorer itself. With no mootai child installed they are
off, as a registered package's load is, and the process does not load them itself. A lane's compute unit
(GENIUSLOCUSKIT_SPEC § Encoder compute units and lanes) is the unit its model's child starts at: no start unit for
`neural-engine`, `--start-unit gpu` or `--start-unit cpu` for the others. When the two lanes name the same unit, one
child serves both; when they differ, each lane's model runs in its own child. From its start the child places and
moves the model as it does every hosted model: GPU-first after an engine refusal, one unit down after a death, and
up again between requests when a compile ahead ends (ADR 0158):
- **One child per model and requested unit.** A lane's child is keyed by its model and the unit the lane requests,
  so two lanes that request different units run the same model in two children. `ModelPlacements` are kept per
  child, so each child's placement of the model is its own.
- **The requested unit is a ceiling.** A lane's unit is the operator's opt-out from the units above it
  (GENIUSLOCUSKIT_SPEC § Encoder compute units and lanes), so the child never places the model above it. A model
  moved down after a death moves up only as far as the requested unit: a compile that lands on a unit above it is
  dropped, as a landing is when the model already runs on that unit or a better one.
- **An idle exit returns the child to the requested unit.** The GPU-first set and the unit a death moved the model
  down to are cleared, as for every model (Lifecycle and limits, below), and the next child starts on the unit the
  lane requests.
- **A dead mark ends the child.** A span encoder or pair scorer inside the child that marks its model dead
  (CORPUSKIT_SPEC § 12.2) ends that child as a watchdog's kill does: the request that met it fails, the child's other
  requests in flight are resent as after a death (Failures, Any other death), and the next request starts a fresh
  child on the same unit, which loads the model again.

Status: no product process sends `encode` or `score` yet; GeniusLocusKit's lanes load their encoders in process
(§ The model worker program, Models compile at install, not on first use), and the router keys a child by package
id or model name alone.

**Requests.** Many requests are in flight at once. Request ids come from one counter that runs across children, and
answers are matched to requests by id, so an answer from a replaced child can never match its successor's request.
Each request is paced by slot: every answer's `slots` gives the free slots per chip, and a send to a model whose chip
is known (its load state `running` or `runningLower`) takes one until the next answer reports again. Before the
first answer a chip has 2 (ModelRuntimeKit's slots per chip). A request for a chip with no free slot waits for an
answer; with nothing in flight the count is stale, so the request is sent and the child decides. A model with no
known chip (not loaded yet, waiting, off) is sent, and the child places it. An answer `noSlot` is resent after the
next answer, or after 50 ms when nothing else is in flight. An unload and a `health` take no slot.

**Packages in the child.** A package is loaded in the child before its first request and again in every new child:
a request whose package is not loaded in the running child loads it first. One load per package runs at a time; a
second caller waits for the first. A load answered by a child that has since been replaced does not count as loaded
in its successor. A request for a package not loaded through the child is `unsupportedPackage`. An unload forgets the
package and, when it is loaded in the running child, sends `classifierUnload`; a failed unload ends nothing more, as
the next child does not load the package. A child left hosting nothing (no package, no start option, nothing in
flight) is stopped.

**Watchdogs.** A classification or generation waits for the time left to its deadline (capped at a day) plus 10 s
(the child's exchange timeout and grace, both ports; Rust `mootai_child::exchange_timeout` and `EXCHANGE_GRACE`).
The Tiny's extraction waits for its client's request timeout (60 s by default), its shaped prompt for the budget's
deadline plus the grace or that timeout. An `encode` or a `score` that loads its model in the child (the first one a
child receives for that model) has no watchdog, as a load has none (ADR 0158); every later one waits 30 s for each
text it encodes or passage it scores, plus the grace (ADR 0160). Status: not built, as no product process sends
either yet. A load and an unload have no watchdog: each ends on its answer or the
child's exit (§ The model worker program, A failed load is detected, never timed). A `health` waits 30 s. A request
past its watchdog fails `timedOut` and the child is killed, since it may be wedged on the engine; its other requests
in flight are resent as after a death.

**Failures.** A child the parent did not choose to end is logged (Swift: OSLog `com.mootx01.kit`, category this
kit's module name, with its process id and exit status or signal; Rust: stderr, with its launch serial and
crash signal) and counted toward the breaker.
- **A death while that model's load or run is in flight** (its pipe ended or a write to it failed) moves the model
  down a unit: its child is restarted one unit below the unit it died on (or the unit it started at), with
  `--start-unit gpu` after the NPU and `--start-unit cpu` after the GPU, and its requests in flight are resent to
  it, uncounted. A death on the CPU, the last unit, fails them with `inferenceFailed` ("mootai child died on its last
  unit (cpu): <reason>").
- **Any other death** (a watchdog killed the child, or it died with no load or run in flight, which includes a child
  that exited between requests) fails nothing by itself: its requests in flight are resent once to a fresh child on
  the same unit. A second death of the same request fails it with `inferenceFailed` ("mootai child died twice on
  one request: <reason>").
- A resend that finds the child in its kill phase still unreaped past its reap deadline is refused (Lifecycle and
  limits, below).
- **A protocol fault** (a frame that does not decode or whose length is out of bounds, an answer of another protocol
  version, an answer to no request in flight) ends the child and fails its requests in flight at once with
  `malformedResponse` ("mootai answered out of protocol: <reason>"). Neither port resends a request after a protocol
  fault, on any of its paths: a fresh child of the same executable would answer the same way. A mootai refusal
  answered under this protocol's own version is not resent either; in Swift it fails as an ordinary error answer
  (§ Known gaps). A mootai of another build refuses this parent's protocol with a frame of its
  own version, which is such a fault. The mootai child is its own executable, not the running image, and no check that it
  is the running image applies to it; the protocol version catches a child of another build.
- **The breaker.** Each model's child has its own: `maximumDeathsInARow` (3) children of that model ended in a row
  with no work answered between them open it, and it fails only that model's requests. Work
  is an answer with no error to a classification, a generation or a Tiny request; an answered load, unload or
  `health` does not count, since a refusal can strike on the first prediction after a load that worked. While it is
  open every request fails at once with `unavailableBackend`, until `cooldownSeconds` (300 s) after the last death,
  on a clock that never runs backwards (Swift system uptime, Rust a monotonic clock); a negative interval counts as
  elapsed. After that one start is allowed, and its death reopens the breaker at once.
- **The crash report.** A child that ended by itself (its pipe ended or a write failed, and it exited within 1 s)
  with a crash signal (SIGABRT, SIGSEGV, SIGBUS, SIGILL, SIGTRAP: `crashSignals` / `CRASH_SIGNALS`) reports every
  package with a classification or generation in flight, once each, to `onChildDeath` (Rust: the
  `MootAIDeathReport`), so the product can clear their compiled caches before the next load
  (A death clears the package's compiled entries, below). A load in flight carries no package to the
  report. A child the parent killed, and one ended by a signal someone sends, report nothing.

**Answers.** An answer with no error is returned. One that names a `RuntimeFailure` is that failure (an unknown name
is `malformedResponse`). Every other error answer is the child's own failure carrying its wire code and text:
`waiting` (the Neural Engine refused the model), `modelOff` (the child hosts no such model), `unavailable`, or another
code. The child's error answer reaches the caller as `MootAIFailure.answered(code:message:)` / `Answered`. Each kit's client maps that failure to its own error. FactExtractionKit's maps it to `FactExtractionError` by
`fromWire` / `from_wire`: `waiting` and `modelOff` decode to `unavailable`, as `unavailable` does, so the work stays
queued; an unknown or absent code is `inferenceFailed` (FACTEXTRACTIONKIT_SPEC § The Tiny extractor over the child).
Through `MootAIBackend` the failure reaches the manager as the failure-mapping row of § Known gaps states.

**Refusals.** An answer `waiting` whose model's load state names a `--gpu-first` value (ModelRuntimeKit's
`ModelLoadStatus.gpuFirstValue` / `gpu_first_value`) adds that value to that model's GPU-first set and restarts
that model's child once its requests in flight have answered; the request is resent. No other model's child is
touched. Each value restarts the child at most once per request. A model refused again is returned as the child answered (Answers, above): a `classifierLoad`, `classify`
or `generate` answer names `resourceDenied`. Beside an `errorCode` `waiting` it is the engine refusal of § The compute
ladder, and the manager drops the model; with no `errorCode` the caller gets `resourceDenied` as itself. An answer that names no
`RuntimeFailure` (the Tiny's, `encode`, `score`) is `waiting`, which FactExtractionKit reads as `unavailable`. The GPU-first set lasts until the child exits
idle, so the Neural Engine is tried again only between batches. The restart comes from the refused request's own
`waiting` answer. A `classify` or `generate` for a package the child holds no backend for (one it dropped after a
refused run, or one whose load was refused) answers `runtimeFailure` `unsupportedPackage` with no `errorCode`, in
both ports. It reaches the caller as that failure and restarts nothing. An identity refusal of a `classifierLoad`
(§ The mootai wire) answers the same way, whatever the package's state: `runtimeFailure` `unsupportedPackage` with
no `errorCode`, so it restarts nothing, even for a package waiting with a GPU-first value. A package marked dead is
no exception: its identity refusal carries no `errorCode` `dead`, so the parent keeps the child. The package's state
still shows in `loadState` (ADR 0303). Status: the answer without an `errorCode` is in ModelRuntimeKit's
identity-refusal fix-forward, not yet on develop.

**Cancellation.** A cancelled caller stops waiting (Swift `CancellationError`; Rust `RuntimeFailure::Cancelled`).
A request already in the child runs to its deadline-bounded answer, which is dropped. A model's child is never
killed for a cancellation: it holds that model's other requests. Swift's `MootAIBackend.cancel` does nothing.

**Lifecycle and limits.** The child starts on the first request. A change of hosting (`host`) restarts it once its
requests in flight have answered. `MootAIChildLimits` bounds it; the host passes the values, and any value that is
not positive (Rust: zero) takes its default. The product supplies these limits from its process settings; Swift's
`ProcessModelRuntime.mootAIChildConfiguration` reads `mootaiIdleSeconds` and `mootaiMaximumRequests` when it
installs the process-wide child:
- `idleSeconds` / `idle` (120 s): with nothing in flight that long, the child exits; its memory returns and the
  model's GPU-first set and start unit are cleared, so its next child starts on the preferred unit again (for an
  encoder lane's model, the unit the lane requests: The product's encoders, above).
- `maximumRequests` / `maximum_requests` (256): after that many answers the child is recycled once its requests in
  flight have answered, and the next request starts a fresh one. Core AI does not return an unloaded engine's memory
  to the process (six load-run-unload cycles grew 129 MiB to 4,457 MiB), so a long-running child is replaced rather
  than trusted to shrink.

No limit bounds a load or an unload (ADR 0056). A compile runs at install, or ahead of use for a unit whose entry is
missing, never inside a request (§ The model worker program, Models compile at install, not on first use). A compile
has been measured at 9,415 s (J-v23 on the NPU; 9.7 s from the compiled cache), so elapsed time says nothing about a
fault.

Every stop closes the child's stdin once the frames already queued to it are written (Swift queues the close behind
the writes; Rust drops the frame sender); a write the child does not read keeps it open. A stop the parent chooses (a
restart, a recycle, an idle exit, nothing left to host) is graceful: the child exits on the end of file, killed if it
has not exited 5 s after the stop began. Every other stop has no graceful exit. A watchdog
expiry or a protocol fault (§ Failures) goes straight to the kill phase: Swift sends the SIGKILL at once, and Rust polls the
child's exit before it signals. A death by a pipe that ended or a failed write first gives the child up to 1 s to exit by
itself, and only then enters the kill phase, so a child that exits within that second is not killed (Swift `hasEnded(within: 1)`
in `childEnded`, before `stop(graceful: false)`; Rust `crash_signal_if_ended` with `ENDED_WITHIN`, before `child_ended`).
Rust's SIGKILL is sent at most once, only after a nonblocking reap poll that reads the child still running, and a poll that errors sends none and leaves the
kill to a later poll that reads the child running (a `waitpid` error other than `ECHILD` leaves the exit unknown, and the pid may have been reused, so a SIGKILL after one
could reach an unrelated process). A Rust child whose reap polls keep failing with such an error is therefore never
signalled, and stays pending and unreaped. An `ECHILD` poll is the other case: it means another process reaped this
parent's child, so the stop completes with no signal and no further wait. After any kill the reap has a deadline equal to
the graceful-exit period, 5 s (Swift `MootAIProcess.gracefulExitSeconds`, Rust `GRACEFUL_EXIT`). The graceful period is
counted from the stop request. The reap deadline is counted in Swift from the SIGKILL, which goes as the kill phase begins, and in Rust
from the end of the kill phase's first look: the SIGKILL when that look read the child running, the same point with no
signal when its poll failed, and the first attempt when the child's handle was busy (once the graceful period is over).
The deadline bounds how long a start waits before it is refused; it does not bound the reap. A child still unreaped at that
deadline stays counted as resident and pending, and its reap goes on in the background for as long as the child takes
to exit, which may be indefinitely: a detached task in Swift; in Rust the stop's own thread, or a fallback stop that takes
over if the OS refuses to start that thread or if the stop thread unwinds before confirming the exit, and that the child's
idle watcher (where one is running; a stop handed over on unwind or after a failed launch may have none) and the lifecycle
calls advance with nonblocking polls. The count drops when the child's exit is confirmed. Swift's actor is released at the deadline, so no other call
is held past it. In both ports no child of a model starts before that model's previous child has exited: there is no
overlap window and never two children of one model resident. While a child is pending, a start waits for the stop. Once the
reap deadline has expired with the child still unreaped, a start fails at once with `MootAIFailure.previousChildNotExited`
(Rust `MootAIFailure::PreviousChildNotExited`), which names the previous child's pid and the seconds waited; it
launches no child and does not wait. The refusal does not release the barrier: the child stays pending, and every
later start is refused the same way until the child's exit is confirmed. A start therefore waits at most the stop's own
time before it is launched or refused: about 10 s after a graceful stop (its 5 s, then the kill phase and the reap deadline),
and 5 s after a stop that kills at once (a watchdog or a protocol fault, counted from the end of its first look), and about 6 s after
a pipe-ended death, whose up-to-1 s crash check comes first. Once the child is reaped, the next
start launches one child. Teardown has no later start to refuse, but its wait for the reap is bounded.
The `deinit` of a Swift child waits up to its reap deadline. Dropping the last clone of a Rust child starts
a fresh teardown reap deadline of the same length as the graceful-exit period (5 s), counted from the end
of its own first teardown look, not by reusing a retained stop's already-armed deadline. A retained stop can
therefore receive one fresh teardown-period wait even after its original stop deadline has expired. Its graceful period is
not waited out either: the teardown signals at the first look that reads the child running, and arms its deadline after that look. A Rust
teardown signals under the same rule, only after a reap poll reads the child running, and a poll that fails ends its
wait with no signal; a Rust child still running at its teardown deadline goes to a detached reaper thread. A Swift teardown
returns at the deadline whether or not the child has been reaped. Swift waits for a stop on the actor, which runs on its own
serial executor (a serial dispatch queue, not part of the public type), so the stop's blocking waits
hold no thread of Swift's shared cooperative pool. Rust normally runs the stop on a thread
of its own, and a start waits for the stop to end. If the OS refuses that thread, the stop is kept in the child's state as a fallback stop that keeps the stop's graceful period
(counted from the stop request, as on the thread route) and then follows the same grace, kill, deadline and confirmed-reap rules
without a thread. If the thread unwinds before confirming the exit, the stop is kept as a retained fallback with no graceful
period: any graceful period still running is discarded, its first poll is a kill-phase look, and it keeps any SIGKILL already
sent and any reap deadline already armed, so it never signals twice or re-arms. Both fallbacks run without a thread:
the idle watcher running for the child (which stays until that stop ends; a stop handed over on unwind or after a failed
launch may have none, and then only the lifecycle calls advance it) and each lifecycle call poll it, taking the child's handle with
`try_lock` and asking the OS with a nonblocking `try_wait`, so no poll blocks on a lock or on an exit. A poll that
cannot take the handle makes no progress, and the periods above are observed at the polls (the idle watcher looks at
most 1 s apart), so a refusal can come that much after the deadline. A memory sample polls once, nonblocking, and only the running child: it makes one `try_wait` on the child in the state (never on a
stopping child) and never advances a fallback stop. Rust fails closed on
the reap: a kill signal that fails, and any error from the nonblocking reap poll other than `ECHILD` (a `waitpid` error
such as `EINTR` or `EINVAL`), are not an exit, so the child stays pending and unreaped and the poll is repeated; only a
poll that reports the exit, or `ECHILD`, confirms the reap. `ECHILD` is the one error read as an exit: another process
reaped this parent's child, so nothing is signalled and no further wait is made. An error from a reap poll other than
`ECHILD` also withholds the SIGKILL, as above: the kill goes with a later poll that reads the child still running, while the reap
deadline keeps running from the end of the kill phase's first look, so a start is refused at the deadline even if no
SIGKILL has yet been sent. A fallback stop from a refused thread keeps the stop's graceful period: its kill phase, and so its reap deadline, begin at
its first poll once that period is over (its first poll at all for a stop that kills at once). A retained fallback from an
unwind has no graceful period, so its first poll is a kill-phase look. Either way a poll that finds the child's handle busy
starts the deadline too, once the kill phase is due, and the SIGKILL goes with the first poll that reads the child still
running, at most once. The pipe the
parent writes is marked `F_SETNOSIGPIPE` on macOS, so a write to a child that died fails with EPIPE rather than raising SIGPIPE in the parent.

**Memory.** Whoever asks for the child's memory registers as an owner (a package id at its load, the Tiny's
`nuextract` at its first request), in order. Only the first owner is told the child's resident bytes (its
`workerBytes`); the others get none, so the manager's sum counts the one process once. Swift reads them from the
kernel on macOS; Rust on macOS and from `/proc/<pid>/status` on Linux. A memory sample never waits on the child's
stop, kill, reap, launch or inference. While a stop is pending, both ports read the old child's bytes or none, never another owner's or a
new child's bytes. Swift reads the stopping child's own bytes: the sample stays attached to a child until the child has exited, a child still
unreaped past its reap deadline included, and validates the attached child's pid and kernel start time against a live
process. Rust has no running child while a stop is pending, graceful or after a kill: the stop takes the child out of
the state, and no start installs a new one until the child's exit is confirmed: a start refused past the reap deadline
launches nothing, and the stop stays pending. So a Rust sample reads none for as long as a stop runs or a killed child
stays pending, and never waits for either (it only try-locks the state and the running child's handle, and does not advance a fallback stop). Rust meets the promptness (nonblocking snapshots, `try_lock` with `WouldBlock` read as no
sample, and the pid read only after `try_wait` shows the child still running).
The sample may be None when the sample cannot be taken without waiting. `health()` asks the running child for its
slots and load states and adds its resident bytes (`MootAIHealth`); its round trip waits for the answer, but
its resident bytes are sampled without waiting. With no child running it is nil and none is started.


**A death clears the package's compiled entries.** A child that crashes by itself (SIGABRT, Core AI's abort on a
refused program, or SIGSEGV, SIGBUS, SIGILL, SIGTRAP) while it holds one package's load or request reports that package
(the product's `MootAIChild.onChildDeath`), and the
product removes that package's Core AI cache entries
(`ProcessModelRuntime.clearCompiledCache(after:)`) by the exact-path rule install uses (INSTALLER_INTERFACE, Model
packages: the entry names of the `.aimodel/main.hash` files the descriptor lists, under every OS-version directory and
the product's process names, no link followed, a directory that cannot be read refused), so the next load compiles
afresh instead of reusing the refused program. Only the package in flight is cleared, not the others the child held.
A child the parent kills (a watchdog, an answer out of protocol), one found dead between requests, and one that exits
or is ended by a signal someone sends (SIGINT from a Ctrl-C on the process group, SIGTERM, SIGHUP, SIGKILL) clear
nothing: none of those is an engine refusal. A clear that fails is logged (there is no caller to refuse to). The Rust
port has no compiled Core AI cache to clear; its product still has a mootai client.

**No LLMLingua load in a product process (ADR 0155).** Both LLMLingua Core AI exports, fp16 and w8a16, load in the
mootai child (What it hosts, above), so no product process (`mootx01`, `mootx01-daemon`) runs a Core AI load of
LLMLingua itself. An engine abort on that load can end only the child, and the child's death clears the package's
entries (A death clears the package's compiled entries, above). The product keeps no load sentinel. The w8a16 load
walks from the GPU to the CPU in the serving child: a missing GPU entry is skipped and compiled ahead in that child
while the model runs on the CPU, and the model moves up when the compile ends (§ The model worker program, Models
compile at install, not on first use). The Tiny engine actor retains an optional `aroundLoad` callback for embedders;
the product runs that engine inside the mootai child. Status: the product factory still loads the w8a16 export in the
parent (`ProductNativeFactory.load`, `llmlinguaBackend`), between the `begin` and `end` of `CoreAILoadGuard` over
`CoreAILoadSentinel`, which writes a file per load under `<user Caches>/mootx01-coreai-loads/` (package id, writer's
process id and name, entry names), removes it when the load returns or throws, and has the next process's first load
clear the entries a crashed load's package left under its writer's cache folder. That load walks outside any capture,
in the parent's own cache folder, which nothing compiles, so its GPU rung is skipped with `gpu: compiled entry
missing; not compiled at use` and it runs on the CPU every time.

**A replaced binary.** The mootai child is its own executable, launched from the path the product configures, with no
check that it is the running image. When an upgrade placed a new `mootai` and the daemon was not restarted, the new
child starts and refuses the old parent's protocol with a frame of its own version, and the request fails
`malformedResponse` (Failures, above) until the daemon is restarted. `mootx01 upgrade` restarts the daemon
on its default paths; `--no-restart` and a daemon bundle whose signature is not verified leave the old daemon running.

**The pipe.** The pipe the parent writes is marked `F_SETNOSIGPIPE`, so a frame written to a child that died or
closed its stdin fails with EPIPE (a typed error) rather than raising SIGPIPE in the parent. Every end of both pipes
is also marked close-on-exec, so a process another thread spawns at the same moment never holds them open (a held
read end would let a dead child's writes succeed, a held write end would keep its stdout from ending). A reload after
a death is a load, which ends on its answer or the child's exit, not at the request's deadline, so a request's own
deadline does not shorten it.

**Recall compression in its own child.** LLMLingua's token scoring is on the interactive recall path. It runs in its
own child, with its own slots and breaker, so deaths of the background finder, judge and lattice packages never open
its breaker, and a breaker it opens falls back to its deterministic path with the reason. Its requests still meet
theirs on the same chips. That wait has not been measured; to be measured on a daemon running both workloads before
the daemon release.

**The classifier worker loop.** The Swift `CoreAIClassifierWorkerLoop` is the child-side loop that `MootAIWire` serves
the classifier operations with; it is not a host, and no parent-side classifier worker type remains. It builds a
hosted backend from its descriptor and listed asset paths through the loader registered for that architecture. Its
`classifierLoad` checks identity first, then acknowledges a loaded package, then loads; a descriptor the identity
rule refuses answers `unsupportedPackage`.

## The mootai wire: worker protocol 6 (from FactExtractionKit, ADR 0002)

**Wire: worker protocol 6 (1.43.0).** A 4-byte big-endian length frames one JSON envelope, 16 MiB at most. The
retained Tiny and classifier worker loops and the product's `mootai` use the same envelope
(§ The model worker program). Version 4 added the classifier operations, version 5 `generate`,
version 6 `mootai`'s `encode`, `score` and `health` and its `slots` and `loadState` reports; every earlier operation
keeps its shape. A parent and a child of different versions refuse each other, so the product's mootai child and
parent move to 6 together, in one build. `requestId` stays the parent's u64 exchange counter, echoed by the child.
A request selects exactly one operation; each loop refuses operations it does not serve. The Tiny worker loop
refuses, in this order and these words in both ports: "unsupported NuExtract worker protocol N", "NuExtract worker
request must select exactly one operation", "the NuExtract worker serves no classifier operation", "the NuExtract
worker serves no encode, score or health operation", and a shaped prompt that is empty or
has a zero or negative bound, "empty shaped prompt or work bound" (code `invalidRequest`; Rust differs on a negative
bound, § Known gaps). The classifier worker refuses
"unsupported classifier worker protocol N", "classifier worker request must select exactly one operation", "the
classifier worker serves no encode, score or health operation", "the classifier worker serves no extraction or shaped
prompt". Tests in both ports assert the texts.

The payloads a kit owns (`extraction`, `shapedPrompt`, `result`) cross as opaque JSON (`MootAIPayload`). Rust keeps their bytes exactly; Swift keeps the same JSON value.

| Request field | Payload |
|---|---|
| `classifierLoad` | `descriptor` (the `ModelPackageDescriptor` JSON of both ports: `packageID`, `checkpointRevision`, `assets` [`name`, `path`, `sha256`, `bytes`], `tokenizerHash`, `architecture`, `precision`, `backendABI`, `adapterVersion`, `supportedTaskKinds`, `languages`, `inputLimit`, `outputLimit`, `installedBytes`, `estimatedPeakBytes`), `judgeTemplateSha256` (a judge's library digest, else absent) |
| `classify` | `packageId`, `text`, `labels` [`id`, `text`], `multiLabel`, `taskRecipe`, `limit`, `deadlineUnixMilliseconds` |
| `generate` | `packageId`, `renderedInput` (UTF-8 text), `maximumOutputTokens`, `deadlineUnixMilliseconds` |
| `classifierUnload` | `packageId` |
| `encode` (6, `mootai` only) | `model` (a span encoder's model id, e.g. `arctic-embed-s-w60`), `textKind` (`query`: the model's query prefix, `SpanEncoder.encodeQuery`; `span`: its document prefix, `encodeSpans`), `texts` |
| `score` (6, `mootai` only) | `model` (a pair scorer's model id, e.g. `ms-marco-minilm-l6-cross-v1`), `query`, `passages` |
| `health` (6, `mootai` only) | `{}`: no work; the answer carries `slots` and `loadState` only |

| Response field | Meaning |
|---|---|
| `acknowledgedPackageId` | the package a load or unload acted on; loading a loaded package or unloading one not loaded is acknowledged without work, except a load whose descriptor the identity rule refuses, which answers `unsupportedPackage` even when the package is loaded |
| `classification` | `scores` [`labelId`, `value`], `coveredLabels`, `truncated`: the backend's answer without its request id (the parent's runtime request id never crosses the wire) |
| `generation` | `text` (the backend's output bytes as UTF-8), `stopReason`, `inputTokens` and `outputTokens` (each absent when the backend reports none) |
| `runtimeFailure` | beside `error`, a backend's `RuntimeFailure` by name, one of the ten: `unsupportedPackage`, `assetMismatch`, `unavailableBackend`, `resourceDenied`, `cancelled`, `deadlineExceeded`, `inferenceFailed`, `requestLimitExceeded`, `malformedOutput`, `reservedMarker` (1.42.0 retires `engineRefused`); a name outside them is a malformed response |
| `encoding` (6) | `vectors`: one unit vector per text, in request order |
| `scoring` (6) | `scores`: one logit per passage, in request order |
| `slots` (6) | on every `mootai` answer: free slots per chip, `neuralEngine`, `gpu`, `cpu`, each 0, 1 or 2 (one running and one waiting per chip); the daemon sends exactly that many next requests. A request arriving for a chip with no free slot is answered at once with `errorCode` `noSlot`. the retained Tiny and classifier worker loops leave it absent |
| `loadState` (6) | on every `mootai` answer: one row per model it was asked to run, `model`, `state` (`running`, `runningLower`, `waiting`, `off`), `unit` (where it runs: `neural-engine`, `gpu`, `cpu`; absent while waiting or off), `reason` (why lower, waiting or off; absent when running) |
| `placements` (1.42.0) | on any response, both workers: the compute-ladder placements the child recorded since its previous response (this kit's placement record: `model`, `requestedUnit`, `unit`, `fallbackReason` absent on the preferred unit), oldest first; absent when there are none. The parent records each (§ The compute ladder) |

`generate` against the runtime's generation types (Swift `StructuredGenerationRequest` and `RuntimeGeneration`, Rust
the same names in `model_runtime_kit`):

| Runtime field | Wire | Note |
|---|---|---|
| `requestID` / `request_id` | none | stays in the parent, as for `classify`; the envelope's `requestId` is the exchange counter |
| `renderedInput` (`Data` / `Vec<u8>`) | `renderedInput`, text | a narrowing to UTF-8: every producer renders JSON; the parent refuses input that is not UTF-8 (`inferenceFailed`) before sending |
| `maximumOutputTokens` (`Int` / `usize`) | `maximumOutputTokens` | a negative bound does not decode in Rust, as for the shaped prompt's bounds |
| `deadline` (`Date` / `deadline_millis`) | `deadlineUnixMilliseconds` | as for `classify` |
| `bytes` (`Data` / `Vec<u8>`) | `text` | the same narrowing: the child refuses output that is not UTF-8 as `malformedOutput` |
| `stopReason` / `stop_reason` | `stopReason` | LLMLingua's scorer requires `token-scores` |
| `inputTokens`, `outputTokens` (optional) | optional | omitted when absent |

A classification or generation for a package not loaded is `unsupportedPackage`. The child answers a
`classifierLoad` in the host's one load order, in both ports: the protocol-version and operation-count gates
first, then the identity rule, then the package's state. A descriptor the identity rule refuses answers
`runtimeFailure` `unsupportedPackage` with the identity refusal's text and no `errorCode`, whatever the package's
state: no loader runs, no load in flight is joined, and a package that is loaded or loading is left as it is. That
refusal records the package off only when the package has no load state, no backend load in flight and no stored
backend. Off lasts for the child process's life, so a later valid load under that id answers `unavailableBackend`
with `modelOff`. A descriptor that passes the identity rule meets the package's state: a package already loaded is
acknowledged; a load of a package whose load is in flight joins it (ADR 0280); an unknown package, or one no loader
serves, answers `runtimeFailure` `unsupportedPackage` and is recorded off; a package waiting or off answers
`unavailableBackend` with its load-state code (ADR 0299, ADR 0303). Status: that order is built in
ModelRuntimeKit's refused-descriptor and identity-refusal fix-forwards, not yet on develop. A `classifierLoad` whose descriptor
the identity rule refuses (§ Package identity and loading: a non-ASCII task kind or language) is a refused package, not a protocol
fault: in both ports the child answers that load `runtimeFailure` `unsupportedPackage` with the identity refusal's text
and keeps serving its other packages (ADR 0270). The refused descriptor is answered this way only when the whole frame
decodes: a frame with any part that does not decode (a `classify` whose `limit` is `"x"`, say) is a protocol fault in
both ports, whatever its descriptors hold; the child does not answer it and ends, as Rust's `serve_classifier` does
on a frame fault (ADR 0294). The rule is the wire's alone: the public host loads (Swift `loadBackend`, Rust
`load_backend`) keep the shared registration identity refusal, and Rust's host gains a refused-load method, the twin
of Swift's `refusedBackendLoad`. Status: Rust's child answers the refused descriptor; Swift's refuses the frame at
decode, so `CoreAIClassifierWorkerLoop.serve` throws and the child ends, and Rust's host has no refused-load method
yet, until ModelRuntimeKit's fix-forward is on develop.
A request at another protocol version is refused the same way: the child answers it "unsupported classifier worker
protocol N" and keeps serving, whatever else the frame carries (a `classifierLoad` whose descriptor would also be
refused included). A bad request that decodes never ends the worker. A `classifierLoad` for a package whose load is already in
flight joins that load: it is answered with the first load's outcome, and a duplicate load never marks the package off
(ADR 0280). Status: both are Rust's child's behaviour; Swift's child matches them once ModelRuntimeKit's fix-forward
is on develop. The child checks its backend's answer as the
manager does in process (the request's identity, finite scores; otherwise `inferenceFailed`). An absent field is
omitted, never written as null, in both ports. The golden frames are shared by the two ports' tests
(`CoreAIClassifierWorkerTests`, `classifier_worker.rs`); the protocol-6 frames live in one file both ports read,
`Tests/Conformance/worker_protocol_v6.json`, and each port decodes every frame, encodes it again and compares the JSON
object key for key (`MootAIProtocolTests`, `protocol.rs`). The `slots`, `loadState` and `textKind` payloads are
ModelRuntimeKit's `ChipSlotCount`, `ModelLoadStatus` and `HostedTextKind` (1.44.0), and `mootai` answers through
`MootAIWire` / `mootai_wire` over ModelRuntimeKit's `ModelHost`. The Swift envelope is public, so the executable's pipe
loop reads and writes it.

## Receipts beside a model asset (from FactExtractionKit, ADR 0002)

The lattice classifier (LATTICELIB_SPEC § 11), LLMLingua-2 and the standalone Arctic selector are charged a measured
peak as well, by the same rules as the fact chain's packages (FACTEXTRACTIONKIT_SPEC § Measured-peak receipts of finder
members and judges). Their receipt sits beside the backend's model asset, named `<asset file name>.export-receipt.json`
by one rule in both ports (Swift `ModelReceiptFile.name(beside:)`, Rust `receipt_name_beside`), which every caller
that names or reads such a receipt uses: Swift `ModelPackageReceipt.url(beside:)`, Rust
`ModelPackageReceipt::path_beside` (nil / `None` when the asset path is not absolute by the platform's own test, has a
`.` or `..` component, or has no file name, so the receipt is read from exactly the directory the configuration
names). The receipt names no asset: it is bound to the asset by its location only, so replacing an
asset means re-measuring its receipt. A fixed `export-receipt.json` per directory cannot serve these backends: the classifier and
LLMLingua are configured by their files' own paths with no package folder, one LLMLingua directory holds several
precisions, and the selector package directory holds both ports' assets (Swift `selector.aimodel`, Rust
`model.onnx`), each with its own receipt.

| Backend | Swift receipt beside | Rust receipt beside |
|---|---|---|
| Lattice classifier | `fact_extraction.classifier_coreai_asset` | `fact_extraction.classifier_onnx_asset` |
| LLMLingua-2 | `recall_compression.coreai_asset` (each precision) | `recall_compression.onnx_model` |
| Standalone Arctic selector | `<selector_package>/selector.aimodel` | `<selector_package>/model.onnx` (FACTEXTRACTIONKIT_SPEC § Finder router package, **Rust ONNX standalone selector**) |

**Charge.** Swift `ProcessModelRuntime.classifierDescriptor`, `llmlinguaDescriptor` and `arcticSelectorDescriptor`
through `measuredCharge`; Rust AriaMcpKit `classifier_package::classifier_descriptor`,
`recall_compression_builder::configured` and `arctic_selector_runtime::selector_descriptor` through
`measured_charge`. The receipt is an asset named `export-receipt.json`, so its hash joins the package identity, and
`estimatedPeakBytes` is its `measured_peak_bytes`, never less than the installed bytes. A missing, unreadable or unparsable receipt loads, and so does one with no pin or no measured peak: the package
is charged the larger of the measured peak and its installed bytes, the installed bytes alone when nothing is
measured (no lab floor). A peak below the installed
bytes is charged the installed bytes, and the load logs one line naming the package and both figures. A symlinked
or oversized receipt, or any other non-regular file at the receipt path (a directory, a FIFO, a socket), is tampering and is refused,
`unsupportedPackage`; a peak past the process budget is `resourceDenied` (ADR 0164). After a refusal the classifier and
the selector stay off; LLMLingua stays registered as unavailable with the reason, so recall falls back to the
deterministic compressor. The estimates these replace (`installed * 3` plus 512 MiB, 256 MiB or 128 MiB; the
LLMLingua profile floors of 512 MiB and 1,536 MiB) are gone.

**Measurement.** The model lab's reference implementation in `shared/common/backend_receipts.py`, built on `extractor/measured_receipt.py`: the worst `phys_footprint_peak`
of three fresh-process runs of the backend's live test through this product's runtime, over the installed asset
(Swift `MeasuredBackendLiveTests` and `RecallCompressionBuilderTests` "Installed profile goes through the actual
product builder"; Rust ignored tests `lattice_classifier_live_tests::native_configured_classifier_scores_texts` (AriaMcpKit integration group;
`MOOT_CLASSIFIER_SETTINGS`, `ORT_DYLIB_PATH`), `arctic_selector_runtime::installed_selector_finds_templates` and
`recall_compression_builder::native_configured_profile_scores_source`; for the COL small fp16 packages, Swift `COLSmallCoreAILiveTests.colSmallFp16ScoresTheRecordTexts` (integration group; `MOOT_COL_SMALL_COREAI_ASSET`, `MOOT_COL_SMALL_TOKENIZER`, `MOOT_COL_SMALL_BUDGET`) and Rust ignored `col_small_live_tests::col_small_fp16_scores_the_record_texts` in the providers `integration` program (`rust/providers/tests/integration/col_small_live_tests.rs`, run with `--test integration`) (`MOOT_COL_SMALL_ONNX_ASSET`, `ORT_DYLIB_PATH`), each printing `COL_SMALL_LIVE` and holding for `MOOT_RECEIPT_HOLD_SECONDS`; for the COL large fp16 package, Swift `COLLargeCoreAILiveTests.colLargeFp16ScoresTheRecordTexts` (`MOOT_COL_LARGE_COREAI_ASSET`, `MOOT_COL_LARGE_TOKENIZER`, `MOOT_COL_LARGE_BUDGET`) and Rust ignored `col_large_live_tests::col_large_fp16_scores_the_record_texts` in the providers `integration` program (`rust/providers/tests/integration/col_large_live_tests.rs`, run with `--test integration`) (`MOOT_COL_LARGE_ONNX_ASSET`, `ORT_DYLIB_PATH`), each printing `COL_LARGE_LIVE` and holding for `MOOT_RECEIPT_HOLD_SECONDS`). The selector's live test loads the selector
alone, without the Tiny extractor, so its peak is the selector's. `measured_peak_bytes` is the larger of that
footprint peak and the bytes the descriptor counts as installed: Core AI maps a large asset's weights as clean
file-backed pages that `phys_footprint` does not count (LLMLingua mBERT fp16 on the engine measured a 173 MB footprint
with 451 MB resident against a 338 MB asset), so the footprint alone can fall below the installed bytes, which the
charge raises to the installed bytes (§ Receipts beside a model asset). The receipt also records `runs`, `compute_unit` (the unit the load path asks for),
`footprint_peak_bytes` and `installed_floor_bytes`; both readers ignore those keys.

**The hold (ADR 0208).** `MOOT_RECEIPT_HOLD_SECONDS` keeps a live test running after its checks, so the lab's RAM
sampler sees the loaded model. Every live test that measures a receipt reads the variable through ModelRuntimeKit's one
parse, Swift `ReceiptHold.duration(from: String?) -> Duration?` in the `ModelRuntimeKitTestSupport` library product and
Rust `model_runtime_kit::receipt_hold::duration(value: Option<&str>) -> Option<std::time::Duration>` behind the
`test-seams` feature. The parse is pure: it takes the variable's text and reads no environment. It accepts one or more
ASCII digits, optionally followed by `.` and one or more digits, and nothing else (no sign, exponent, whitespace,
`inf`, `nan` or hex), so both ports accept the same texts: `1.`, `.5` and digits outside ASCII are unparsable, and
leading zeros are accepted (`007` is 7 seconds). The cap is compared on the decimal text, never through a float, so
`600` and `600.000` are held and `600.0000000001` is not. The fraction is truncated to whole nanoseconds, the same in
both ports. A value above 0 and at most 600 is the hold in seconds; an unset, empty or unparsable value, zero (a text
that truncates to 0 ns included), or a value above 600 is no hold. Each test chooses what it runs during the
hold (re-scoring its reference windows, or a plain sleep); no test parses the variable itself.

## Resident base with LoRA adapters

The extractor is one base model held in memory, with small LoRA adapters swapped onto it (ADR 0313). This holds in
both ports: Swift on Core AI, Rust on ONNX Runtime. ModelRuntimeKit owns loading the base and swapping adapters.
FactExtractionKit chooses which adapter a request uses (FACTEXTRACTIONKIT_SPEC § Base and adapters), tokenizes, and
runs the generation loop. Status: the base load, the adapter cache, the steps, the step state layout and fresh states
(§ Step state) and the explicit adapter choice (§ The steps) are built in both ports; FactExtractionKit's generation through the resident base is not built. The current extractor deployment is unchanged until the default moves, which is a separate
decision.

**The export interface.** aimodel builds the packages to this interface:
- **Base.** One package per runtime, built from the E-v49 checkpoint
  (`4fe621fb7c3d45ab1b12c0b10d88d9a46a1f7b97f10fbbbbe03ca855e8b91eb0`), stored as fp16. It has no adapter baked in or
  merged.
- **Adapter inputs.** Every adapted projection takes its LoRA A and B tensors as named graph inputs. The base
  package's manifest lists the inputs in one fixed order: by layer, then by projection in the manifest's projection
  order, then A before B. It gives each input's name, shape and element type. All-zero tensors make the graph compute
  the plain base.
- **No adapter ID in the graph.** The graph takes no adapter ID, Int32 or otherwise. The ID exists only in moot, which
  maps it to tensors.
- **Core AI.** The adapter tensors are dynamic inputs. They are not model state, because state buffers came back
  read-only on E-v42.
- **ONNX.** Both sessions, prefill and decode, take the same adapter inputs in the same order, and both are fed the
  same tensors for one request.

**Package contract, version 1 (`runtime-lora-v1`).** This contract is the only form. There are no aliases and no
other versions. moot never reads the lab's own training files (such as `adapter.json`).
- **Adapter package.** Each adapter is a separate package. It holds `adapter-manifest.json` and `adapter.safetensors`,
  and both files are listed in the install record. `adapter-manifest.json` is one JSON object with these keys:
  - `form`: `"runtime-lora-v1"`.
  - `adapter_id`: the lab version, for example `"E-v59"`. FactExtractionKit's table and every refusal use this id.
    It is separate from the derived package id, which identifies the package bytes.
  - `base_checkpoint_sha256`: the base checkpoint's sha256, in lowercase hex.
  - `rank` and `alpha`: positive whole numbers written as JSON integers. A fractional form such as `8.0` is refused.
  - `projections`: the adapted projections, in order.
  - `tensors`: an array of `{name, shape, dtype}` objects in feed order.
  - `templates`: the full list of templates the adapter was trained for.
- **Base package.** The base holds `base-manifest.json` at its root. It has `checkpoint_sha256` and `adapter_inputs`,
  an array of `{name, layer, projection, role, shape, dtype}` objects whose order is the feed order. `role` is `"A"` or
  `"B"`.
- **Base package layout (ADR 0324).** These names are fixed, so no setting or manifest key names them:
  - At the package root, in both runtimes: `base-manifest.json`, `tokenizer.json` (the tokenizer the generation loop
    uses) and `export-receipt.json` (the base's measured peak, below).
  - **Core AI:** exactly one `.aimodel` directory at the root, any name, holding the functions `prefill_b`,
    `decode_b` and `extend_b`.
  - **ONNX:** `prefill_b.onnx` and `decode_b.onnx`, each with its `.data` file beside it (`prefill_b.onnx.data`,
    `decode_b.onnx.data`). An extend graph, when a base has one, is `extend_b.onnx` with `extend_b.onnx.data`. The
    current ONNX base has none.
  - **Token input:** `input_ids`, Int32, in every step graph of both runtimes.
- **One adapter for both runtimes.** The two runtimes' bases declare the same `checkpoint_sha256` and identical
  `adapter_inputs`: the same names, order, shapes, roles and dtypes. So one unchanged adapter package serves both
  runtimes. A models manifest lists it twice, as one `coreai` entry and one `onnx` entry. The two entries have
  different package ids, because ids are unique across the manifest, and may name the same tarball (`url`, `sha256`,
  `files` and `weights_id`).
- **Element type.** `dtype` is `"float16"` in both manifests. `F16` is the safetensors header's own spelling. The
  receipt's `precision` value `fp16` is a separate field.
- **Refusals.**
  - A manifest with a duplicate key, an unknown `form`, or a missing key is refused, in both ports.
  - A `tensors` entry that does not match the safetensors header in name, shape or dtype is refused.
  - A tensor whose byte length is not product(shape) × 2 is refused.

The scale alpha / rank is applied when the adapter is loaded, so the tensors fed to the graph are already scaled. Only
B is scaled: each element is widened to fp32, multiplied by alpha / rank computed in fp32, and rounded to fp16 once,
round-to-nearest-even, so both ports produce identical bytes. A is fed unchanged. An
adapter is refused at load, and never fed to the graph, when any of these fail to match the resident base: its base
sha256, its tensor names, its shapes, its element types, or its projection list. The refusal names the adapter and the
mismatch.

**Loading and swapping.** The base is loaded once and stays resident. An adapter is read from disk into memory on first
use and held until its package is removed. A request runs with exactly one adapter's tensors bound. A swap rebinds the
input tensors between requests: it never reloads or recompiles the base, and never changes a request already running.
Requests that use different adapters can share the resident base, each with its own tensors bound. A request that
asks for a named adapter and names none is a caller error, refused before the graph runs. Running the plain base is
its own explicit choice, never a fallback (§ The steps).

**Loading the base.** `ResidentBase` is the one interface to a loaded base, a Swift protocol and a Rust trait, with
one implementation per port (ADR 0314):
- **Swift, Core AI.** `CoreAIResidentBase.load(directory:asset:prefill:decode:extend:tokenInput:cache:preferring:)`
  loads one Core AI asset and its named step functions: prefill, decode, and extend when it is named. `tokenInput` is
  the name of the prefill function's token input. Its load walks this kit's ladder (§ The compute ladder) over the
  neural engine and the GPU only, from the preferred unit, and never tries the CPU rung. Core AI's CPU cannot run the
  fp16 stateful base: it crashes the process rather than failing the load, so no rung there can fail safely (ADR
  0321). A walk that lands on neither unit ends as every walk of the ladder does (§ The compute ladder). Outside a
  compile-ahead capture: if a rung it tried failed, the walk ends with that last failed rung's error, and if every
  rung was skipped or absent, it ends with the no-rung failure (`ModelComputeLadder.NoRung`), its reason naming each
  rung, such as `gpu: compiled entry missing; not compiled at use`. Inside a capture, a skipped unit is queued and the
  walk throws `ModelCompileAhead.Waiting` and waits for it, as every captured walk does. A walk left with no rung to
  try, because its preferred or start unit is the CPU (a child restarted with `--start-unit cpu`, say), ends with the
  no-rung failure inside a capture or outside one, since no compile ahead is coming. Its reason names the excluded
  unit: `cpu: not tried for a resident base`.
- **Rust, ONNX Runtime.** `OnnxResidentBase::load` takes the base directory, the prefill and decode graphs, the
  extend graph when there is one, and the token input name.
- **Checks at load.** Load reads `base-manifest.json` and the install record. It checks every loaded step graph's
  adapter inputs against the manifest's `adapter_inputs`. A missing input or a wrong shape or element type is refused,
  and the base is not loaded.
- **What the base exposes.** `baseManifest`, `chargeBytes`, `loadRecord` and `adapter(for:)` (Rust
  `base_manifest`, `charge_bytes`, `load_record`, `adapter`). The graph sessions themselves are not public: every run
  goes through the steps below.

**The steps.** `prefill`, `decode` and `extend` each take a `LoRAAdapterBoundRequest`, a `ResidentAdapterChoice`
(Rust `ResidentAdapterChoice`), the step's own inputs, and the step state. A step reads only two fields of the
request: `deadline` and, with the named choice, `adapterID`. The rendered input and the output limit belong to
FactExtractionKit, which tokenizes and runs the loop. The choice is one of two, and the caller always states it
(ADR 0316):
- **`named`** (Rust `Named`): the adapter `adapterID` names, resolved through the adapter cache.
- **`zero`** (Rust `Zero`): the base's all-zero adapter (`LoRAAdapter.zero(base:)` / `lora_zero_adapter`, adapter
  id `zero`), built from `base-manifest.json`. It never reads the adapter cache or `adapterID`, so it is never refused
  for an adapter that is not installed. A failed named resolve never falls back to it.

Each step does three things in order:
1. It refuses a request whose deadline has passed (`deadlineExceeded`).
2. It takes the adapter the choice names: the zero adapter, or the cache's adapter for `adapterID`.
3. It binds the adapter's tensors to the adapter inputs and runs the step function or graph.

A step input that names an adapter input is refused (`adapterInputInStep`), because only the resident base binds
adapter tensors. Concurrent runs of one step are serialized: in Rust, a lock per session; in Swift, one run of a Core
AI function at a time. The promise is exclusion only, the same in both ports: waiting runs start in no promised order.
Different steps may run at the same time: a prefill for one request can overlap a decode for
another, because each request carries its own step state and the base's weights are only read.

**Step state.** The resident base owns its step state.
- **ONNX step form.** The resident step form is the one aimodel exports. The KV cache goes in as `cache_k` and
  `cache_v` and comes out as `present_cache_k` and `present_cache_v`. A step's outputs are renamed to `cache_*`, so the
  returned states feed the next step unchanged. `past_key_values.*` is not the resident form.
- **Core AI.** Core AI updates `cache_k` and `cache_v` in place as function state, and has no `present_*` outputs.
- **The layout.** Load reads the layout from the caches of every loaded step graph: the state names, the shape
  `[layers, batch, kvHeads, kvMax, headDim]`, the element type float16, and the extend chunk length when extend is
  loaded. It is exposed as `ResidentStepLayout` through `stepLayout` / `step_layout()`. Its public constructor (Swift
  `init(names:shape:elementType:extendChunkLength:)`, Rust `ResidentStepLayout::new`) refuses with `assetMismatch` /
  `RuntimeFailure::AssetMismatch` a shape that is not five dimensions or has a zero dimension, an element type other
  than float16, and an extend chunk length of zero (`ResidentStepLayout.swift:11-14`,
  `lora/resident_step_layout.rs:15-27`).
- **Fresh states.** `freshStates()` / `fresh_states()` returns zeroed states, ready for prefill. FactExtractionKit
  never builds states from shapes itself.
- **The layout check.** The check uses only what `base-manifest.json` already pins, and the manifest has no layout
  fields. Cache dimension 0 must equal the number of distinct `adapter_inputs` layers, and every cache must be float16.
  The cache shapes must agree across prefill, decode and extend. In ONNX they must also agree with the `present_cache_*`
  outputs; Core AI is checked on its state shapes alone. Any disagreement is `assetMismatch`, in both ports.
- **Physical kvMax.** 8192 for Core AI and 2048 for ONNX, read from cache dimension 3.

**Adapter cache and memory.** `LoRAAdapterCache` (Rust `LoraAdapterCache`) holds loaded adapters, keyed by
`adapter_id`.
- **Getting an adapter.** `adapter(for:)` / `adapter_for` returns the held adapter, or loads it on first use. Two
  requests for the same adapter share one load, and a load of one adapter never blocks another.
- **Refusals at load.** An adapter package with no install record is refused `adapterNotInstalled`: it never skips the
  install record check (Swift `LoRAAdapter+Load.swift:10`, Rust `lora/load_lora_adapter.rs:13-14`). The base's
  development-path skip does not extend to adapters. The record comes from `mootx01 models install`, the one writer of install records, which takes `base` and `adapter`
  packages (§ Installed packages; ADR 0317). A loaded adapter whose `adapter_id` differs from the one asked for is refused `adapterNotInstalled`.
- **Releasing.** `release(adapterID:)` / `release_adapter` drops the adapter when its package is removed and releases
  its charge.
- **Adapter charge.** Each held adapter is charged to the memory ledger at its installed bytes: the install record's
  file sizes, or else the two package files. A charge that does not fit is refused `resourceDenied`. Nothing idle is
  evicted to make room.
- **Base charge.** `LoRABaseCharge.bytes` / `lora_base_charge` charges the larger of two figures: the measured peak,
  and the installed bytes. The measured peak is the `measured_peak_bytes` of the base package's one root
  `export-receipt.json` (ADR 0324). The lab measures one live load of the whole base, every step included, so a base
  has one receipt, and a per-asset sum would count that load more than once. The receipt is read by the rules every
  receipt family follows (§ Receipts beside a model asset):
  - A missing, unreadable or unparsable receipt, or one with no peak, leaves the installed bytes as the charge.
  - A symlinked, oversized or non-regular receipt is refused as tampering.

  Status: both ports still read a receipt beside each loaded asset (`<asset>.export-receipt.json`) and sum them. So
  today a base built to this layout is charged its installed bytes.

**Refusals.** `LoRARefusal` (Rust `LoraRefusal`) names the adapter or the request in every case, both ports, with the
same text:
- **Base manifest:** `malformedBaseManifest`.
- **Adapter package and manifest:** `missingAdapterID`, `malformedManifest`, `malformedTensorFile`.
- **Mismatch with the base:** `baseChecksumMismatch`, `projectionListMismatch`, `tensorNamesMismatch`,
  `shapeMismatch`, `unsupportedDType`, `rankMismatch`, `tensorSizeMismatch`.
- **Resolving and binding:** `adapterNotInstalled`, `noAdapter`, `resourceDenied`, `adapterInputInStep`.

Graph and asset failures stay `RuntimeFailure`: `assetMismatch`, `unavailableBackend` and `deadlineExceeded`.

**Load record and the live test.** Each load writes a `ResidentBaseLoadRecord`. It holds:
- the physical kvMax, the prefill input length (1024), and the advertised maximum input (2048, one constant per port);
- the bound adapter (the all-zero adapter at load) and its input count;
- each loaded asset's step, path, function and pinned files (below);
- a run id.

An asset's pinned files are every install-record entry whose path equals the asset's path or lies under it, each as
path and sha256, sorted by path, with paths as the record writes them. A single-file asset, such as an ONNX graph, has
a one-entry list; a directory asset, such as a Core AI `.aimodel`, lists every file the record pins inside it. No
digest is computed over the list: the record's own pins are the proof, and install's verify already refuses a file
the record does not list, so the load does not walk the directory again.

The advertised maximum is enforced by FactExtractionKit's loop, not here. It stays 2048 until the ONNX base reaches
8192. The live load test runs against the real installed base package in each port. It writes a
`resident-base-load-v3` receipt only after every check passes, and it proves the full adapter input set: 336 inputs
across 7 projections. Unit tests may use a smaller fixture, because the feed order and the check are the same code
for any count.

The receipt is aimodel's proof that one run loaded exactly these bytes. Besides the load record's fields it carries the
port, the declared precision `fp16`, the adapter input count, the base checkpoint sha256, the measured peak and how
it was measured, and each asset with its step, path, function and pinned files. The receipt builder refuses an asset
whose pinned-file list is empty, a base loaded from a directory with no install record included: a receipt without
the pins proves nothing (ADRs 0316, 0318). The v2 receipt, which carried one sha256 per asset, is retired: it could
not describe a directory asset.

## Known gaps

These are places where the code does not yet meet this specification, and labelled port differences. They come
here from FactExtractionKit with the mootai child (ADR 0002)
and stay listed until resolved. Where the contract had
to pick one port's behaviour, the row says which question is open.

| Gap | Rule | Where |
|---|---|---|
| A negative work bound on the Tiny worker wire is a frame that does not decode in Rust (bounds are `usize`), not the `invalidRequest` refusal. No client sends one. | § The mootai wire (Tiny worker refusals) | Rust `protocol.rs` |
| The hosted sets differ. Swift's mootai registers each kit's loader and has no catch-all; Rust's mootai also has AriaMcpKit's `product_backend` as its catch-all. Both admit both LLMLingua exports (ADR 0155): Swift through `LLMLinguaHostRegistration`, which matches the fp16 and the w8a16 Core AI export of either architecture, and Rust through this kit's `llmlingua_host_registration`, which AriaMcpKit's `backend_registrations` adds under `native-recall-compression` and which matches both LLMLingua ONNX exports. FactExtractionKit's models are admitted by its own hosted check. Status: Swift's registration matches the fp16 export only, so a w8a16 package loaded through the Swift mootai child is refused `unsupportedPackage`, and the product loads that export in its own process (§ The mootai child, No LLMLingua load in a product process). | § The mootai child (what it hosts) | Swift mootx01 `MootAICommand.swift` `MootAICommand.registerKitBackends`, `LLMLinguaHostRegistration.swift` `LLMLinguaHostRegistration.registration`, mootx01 `ProcessModelRuntime.swift` `ProductNativeFactory.load` and `llmlinguaBackend`; Rust mootx01 `bin/mootai/register_product_backends.rs` `register_product_backends`, AriaMcpKit `process_model_runtime/backend_registrations.rs` `backend_registrations` and `process_model_runtime/product_backend.rs` `product_backend`, `llmlingua_onnx/llmlingua_host_registration.rs` `llmlingua_host_registration`; FactExtractionKit's own hosted check: Swift `CoreAIHostedClassifier.swift` `CoreAIHostedClassifier.hosts`, Rust `tiny_extraction_client/hosts.rs` `hosts` and `HOSTED_ARCHITECTURES` |
| A judge loaded through the Rust mootai child is admitted from its own package directory, as Swift's mootai admits it: `backend_loader` passes the load's judge digest to `admit_judge`, which validates the listed files, reads the package from its `judge/` manifest's directory against that digest, and refuses a derived package id that differs from the descriptor's as `AssetMismatch`. No judge registry is consulted on that path. The process-level judge arm (`JUDGE_BACKENDS`, AriaMcpKit) builds the product's judges from validated packages; its Rust in-process load (`in_process_factory_load`) runs `validate_identity` before it loads, like every other load path, and a Swift judge is refused by the child's `validateIdentity`. Status: the Rust in-process identity check is in AriaMcpKit's change, not yet on develop. The code meets the contract for the mootai child at 2.0.0; the row is kept, rewritten as current state, pending a ruling on whether it leaves this section. | § The mootai child (what it hosts) | Rust `mootai_wire/backend_loader.rs` `backend_loader`, FactExtractionKit `fact_extraction_host_registration.rs` `fact_extraction_host_registration` and `fact_judge_admission.rs` `admit_judge`, AriaMcpKit `process_model_runtime/judge_backends.rs` `JUDGE_BACKENDS`; Swift FactExtractionKit `FactExtractionHostRegistration.swift` and `CoreAIHostedClassifier.swift` `CoreAIHostedClassifier.admitted` |
| A mootai refusal of this protocol answered under this protocol's own version ("unsupported mootai protocol 6") is a protocol fault in Rust; Swift takes that frame as an ordinary error answer (`inferenceFailed`, no code) and treats only a frame of another version as the fault. A mootai of another build answers under its own version, which both ports catch. | § The mootai child (protocol fault) | Rust `mootai_child.rs` `MootAIChild::received` (`VERSION_REFUSAL`), Swift `MootAIChild.swift` `MootAIChild.received` (the version check) and `MootAIChild.checked` (the error mapping) |
| Through `MootAIBackend` a failure of the mootai child itself reaches the runtime manager differently. Rust maps it to the nearest `RuntimeFailure` (`MootAIFailure::runtime_failure`: a watchdog `DeadlineExceeded`, a child that cannot start `UnavailableBackend`, a start refused by a child still unreaped past its reap deadline `UnavailableBackend`, a protocol fault `MalformedOutput`, a second death or a death on the last unit `InferenceFailed`). Swift's backend maps the refused start (`MootAIFailure`) to `RuntimeFailure.unavailableBackend` and otherwise rethrows the child's own failure; the manager reports any error that is not a `RuntimeFailure` as `inferenceFailed`. An extractor caller gets the refused start as `FactExtractionError.unavailable` with its text in both ports (FactExtractionKit's mapping). Open: which runtime failure each child failure is. | § The mootai child (failures) | Rust `MootAIFailure::runtime_failure` and `into_extraction_error` (`mootai_child.rs`), Swift `MootAIFailure` and `MootAIBackend.classify` / `generate` (`MootAIChild.swift`), Swift `CoreAINuExtractFactExtractor.send` (`CoreAINuExtractFactExtractor+Requests.swift`), ModelRuntimeKit `ModelRuntimeManager.swift` (the `cancel` doc comment, ~:480, states the mapping) |
| Rust: a persistent exit-poll error other than `ECHILD` leaves the exit unknown and the pid possibly reused. Nothing is signalled, the stop stays pending, polling continues, and starts are refused once the reap deadline passes. The current rule is the safe one: a SIGKILL on a possibly reused pid could kill an unrelated process. Stated gap, not a fix. Open: whether such an error ever ends the stop. | § The mootai child (lifecycle and limits) | Rust `mootai_child.rs`: `Polled::of`, `Polled::Failed`, `ReapPolicy::look`, `kill_and_reap`, `kill_now` |
| Swift, the bare-pid kill in `MootAIProcess.end`: the `process.isRunning` check (`MootAIProcess+Stop.swift:40`, and again at `:45` after the graceful wait) is followed by `Darwin.kill(process.processIdentifier, SIGKILL)` (`:45` or `:47`), with no lock or handle held between them. If the child exits and is reaped in that window, the kill can reach a reused pid. Stated gap, not a fix. | § The mootai child (lifecycle and limits) | Swift `MootAIProcess+Stop.swift` `MootAIProcess.end` (`:37-53`) |
| Rust, the poll-to-kill window in `ReapPolicy::look`: the `Child` mutex prevents a reap through that handle between `try_wait` reading the child running and `Child::kill`, but a `waitpid(-1)` elsewhere in the same parent process can reap the child in between and allow pid reuse, so the signal can reach an unrelated process. The window is normally microseconds, not a hard bound under preemption; std's `Child` has no pidfd path to bind this signal to the child's identity. Stated gap, not a fix. | § The mootai child (lifecycle and limits) | Rust `mootai_child.rs` `ReapPolicy::look` and `ReapPolicy::signal` |
| ECHILD clearing is Rust-only. A Rust poll that fails with `ECHILD` on the child this process spawned ends the stop as an exit: nothing is signalled, the count falls, and no further wait is made. Swift polls a Bool (`isRunning`, `reapObservation`) and exposes no errno, so it has no such clause and treats a poll that reports no exit as still running. Stated gap, not a fix. Open: whether Swift adopts the clause, which needs a poll that carries an errno. | § The mootai child (lifecycle and limits) | Rust `mootai_child.rs` `is_no_such_child`, `Polled::of`; Swift `MootAIProcess.end`, `MootAIProcess.awaitExit` |
| Rust: a stop handed over on unwind (`StopEnded`) or from a failed launch may have no idle watcher to advance it, so it advances only on lifecycle calls (`lock`, `ready_child`, and the idle watcher where one runs). A panic inside `FallbackStop::poll` under the state lock would lose the retained stop with the count still raised. No production panic source is known. Stated gap, not a fix. Open: whether a retained stop needs a watcher or a guard of its own. | § The mootai child (lifecycle and limits) | Rust `mootai_child.rs` `StopEnded` (`Drop`), `begin_stop` (launch failure), `FallbackStop::poll`, `poll_fallback_stop`, `watch_idle` |
| Rust: `kill_and_reap`, which `run_stop` calls, polls `ReapPolicy::look` every 10 ms until the child's exit is confirmed (a read exit status or `ECHILD`), and it does not stop when the last clone of the child drops. Its `Weak<Shared>` is used only to record the overdue stop (`record_overdue`), which finds nothing to upgrade once `Shared` is gone, so a child that never exits keeps that stop thread polling for as long as it stays unreaped. Stated gap, not a fix: the production behaviour is kept. Open: whether a dropped child's reap moves to a bounded detached reaper, as the teardown's `reap_in_background` already does. | § The mootai child (lifecycle and limits) | Rust `mootai_child.rs` `kill_and_reap`, `run_stop`, `record_overdue`, `ReapPolicy::look`, `Shared` (`Drop`) |
