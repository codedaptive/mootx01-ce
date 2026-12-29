---
version: 0.2.6
status: decided
date: 2026-11-13
description: One compute-unit preference per encoder lane, an operator opt-out from the Neural Engine, so bulk encoding can leave the engine to interactive work
---

# Encoder compute unit per lane

## Ruling

Option A was ruled on 2026-10-03: the compute unit of each encoder lane is an operator opt-out. Both lanes default to the Neural Engine, so the Neural Engine edict holds for every estate whose operator sets nothing; an operator who wants the engine free during bulk work moves the bulk lane to the GPU or the CPU through the estate's settings. Option A is built in both ports.

## Problem

The Swift product loads both Core AI models, the span encoder (`CoreAISpanInference`) and the pair scorer (`CoreAIPairInference`), with `SpecializationOptions(preferredComputeUnitKind: .neuralEngine)` and holds them for the life of the resident. A bulk lane (import, span backfill, the span and fact-vector drains, whole-pool cross scoring) then occupies the Neural Engine for hours. Core AI does not time-share the engine across processes, so other Apple Intelligence clients on the machine fail to load (observed 2026-09-30: dictation dies with `com.apple.appleneuralengine Code=54 Program load failed — no ANE resources` while a benchmark import runs).

Interactive recall is a few encoder calls per search and belongs on the Neural Engine. Bulk work does not have to be.

## Settings

Two keys in the `encoder` section of the estate settings `config.json`:

```json
"encoder": { "compute_unit": "neural-engine", "bulk_compute_unit": "gpu" }
```

| key | values | default | governs |
|---|---|---|---|
| `compute_unit` | `neural-engine`, `gpu`, `cpu` | `neural-engine` | the recall lane: query encoding in every recall, the applied rerank's pair scoring, inline fact vectors at filing |
| `bulk_compute_unit` | `neural-engine`, `gpu`, `cpu` | `neural-engine` | the bulk lanes: the span-encode duty (span and fact vectors), the fact-vector pass (`encodeOwedFactVectors` / `encode_owed_fact_vector_page`), the `upgrade --backfill-only` span encoder, whole-pool cross scoring under the developer signal log |

The spelling is the wire's: `neural-engine`, as `ComputePlacement.Unit` (Swift) and `PlacementUnit::as_str` (Rust) print it. A missing file, section or key is the default.

The keys live in `config.json`, not on `EstatePreferenceKey`. `EstatePreferenceKey` values are an on/off (or engine-name) enum that cannot hold a unit, and its manifest read has no well-formed check. The `encoder` section is read through the same check as the fact-extraction settings: the file must be well formed (`FactJSONKeys.wellFormed` / `json_is_well_formed`), parse, repeat no key (`FactJSONKeys.hasDuplicate` / `json_has_duplicate_keys`) and be an object; `encoder` must be an object; each key is a string naming a unit.

Readers: GeniusLocusKit `EncoderComputeUnits.read(settingsDirectory:)` / `parse(configData:)` (Swift, `EncoderComputeUnits.swift`) and `EncoderComputeUnits::read(settings_dir)` / `parse(bytes)` (Rust, `encoder_compute_units.rs`, with `EncoderComputeUnits::DEFAULT` and `EncoderLane`). The refusal texts are identical in both ports:

- `encoder configuration is unreadable`
- `encoder configuration must be an object`
- `encoder configuration repeats a key`
- `encoder.<key> must be neural-engine, gpu or cpu`

A refused setting keeps both lanes on the engine and prints `mootx01 encoder: <reason>; both lanes stay on neural-engine` on stderr.

The settings directory is the estate's own directory for a transient estate and the product configuration directory for a registered one. `serve --in-memory` reads the active record's settings directory in both ports. Every opening constructor that serves an estate installs the admission ledger before the open in both ports, and the factories charge a program before it loads, so the bulk lanes' own program is charged like the first. The apps install the units on the kit before the estate opens: Swift `EncoderSettings.install(on:settingsDirectory:)` (`apps/mootx01/Sources/MootFactExtractorActivation/EncoderSettings.swift`) in `serve`, `drain`, `dream` and the community daemon; Rust `runtime::encoder_compute_units_for(record)`, carried by `EstateOpening::for_record` in its `encoder_compute_units` field. The `upgrade --backfill-only` span encoder (Swift `SpanEncodeBackfill.run`, Rust `span_encode_backfill::run`) loads on `bulk_compute_unit`; a refused setting there keeps it on the engine and prints the same both-lanes line in both ports (Swift `EncoderSettings.bulkUnit(settingsDirectory:)`, Rust `encoder_compute_units_for(record).bulk`).

## Load policy (CorpusKit)

`SpanEncoderFactory.make(spec:modelDirectory:batchSize:runtimeAccounting:computeUnit:)` and `PairScorerFactory.make(profile:modelDirectory:batchSize:runtimeAccounting:computeUnit:)` take the unit, defaulting to `.neuralEngine`, and hand it to the seam constructors `CoreAISpanInference.init(modelDirectory:spec:tokenizer:computeUnit:)` and `CoreAIPairInference.init(modelDirectory:modelID:tokenizer:computeUnit:)`, which take it with no default. `ComputePlacement.Unit` carries `neuralEngine`, `gpu` and `cpu`, and `fallbackOrder` (the requested unit, then every later unit of neural-engine, gpu, cpu); `ComputePlacement.on(_:)` and `.fallback(_:reason:)` build a placement on any unit; `ComputePlacement.neuralEngine` is `.on(.neuralEngine)`, and the GPU-only `gpuFallback(reason:)` is gone.

The Swift seams (`CoreAIEntrypointModel`, `EngineLoadPolicy`):

1. Load on the requested unit: `SpecializationOptions(preferredComputeUnitKind:)` for the engine or the GPU, `.cpuOnly` for the CPU. An engine attempt retries a refusal Core AI marks transient, three tries over about two seconds.
2. When the requested unit refuses, load on the next unit of its `fallbackOrder`. A placement on another unit than the requested one is a reported fallback carrying the requested unit's refusal. A request never tries an earlier unit: a GPU request makes no engine attempt.
3. `reattemptEngine()` re-attempts the engine only for a model that requested the engine and is off it, at most once a minute (`EngineLoadPolicy.reattemptDue`). A model an operator put on the GPU or the CPU is never pulled back to the engine.

## Rust port

The Rust build's default encoder runtime is ONNX Runtime. `OnnxGraphSet::open(directory, artifact, cache_dir, unit)` registers the platform's execution-provider lists from the requested unit on (`providers_for(unit)` drops every list for an earlier unit). On macOS the lists are Core ML with `CPUAndNeuralEngine`, then Core ML with `CPUAndGPU`, then the CPU provider, so an engine request is honoured on the Neural Engine, a GPU request never registers the engine, and a CPU request registers only the CPU provider. A session accepted on a list off the requested unit reports a fallback with the first refusal, or, when none refused, `<provider> is this platform's first provider for a <unit> request`; a session that lands on the CPU provider with no refusal and no CPU request reports `no <unit> provider in this build`.

Seams and factories: `OnnxSpanInference::load(spec, dir, unit)`, `OnnxPairInference::load(profile, dir, unit)`; `SpanEncoderFactory` and `PairScorerFactory` `make` and `make_with_runtime` load on the engine, and `make_with_batch`, `make_with_runtime_accounting` and `make_with_batch_and_runtime_accounting` take `unit: PlacementUnit`.

The candle runtime (`MOOTX01_ENCODER_RUNTIME=candle`) runs on the CPU. A candle seam asked for the engine or the GPU reports `cpu (fallback: candle runs on the CPU; <unit> requested)` (`candle_placement.rs`); a CPU request reports no placement, printed `cpu`. The Rust port has no Metal path.

## Lanes (GeniusLocusKit)

`setEncoderComputeUnits(_:)` / `set_encoder_compute_units` installs the units. The recall encoder is built on `compute_unit`. `spanEncoder(for:lane:)` / `span_encoder_for_lane` returns the recall encoder to the bulk lanes while the two units match, so one program serves both. When they differ, the bulk lanes get their own encoder of the same model on `bulk_compute_unit`, built on the first bulk request and released by `releaseBulkSpanEncoder(for:)` / `release_bulk_span_encoder` when its lane is idle: the span-encode duty leaves its queue empty (`drainDuty` / `drain_duty`), or the fact-vector pass ends (`encodeOwedFactVectors`; Rust `run_fact_vector_pass` and the `fact_vectors.rs` pass). Close drops it too. A failed bulk load is logged and not cached, so the next cycle tries again.

The cross encoder follows the same rule through `pairScorer(profile:for:lane:)` / `pair_scorer_for(handle, profile, lane)`; the bulk scorer is held until close, because its lane (whole-pool scoring under the developer signal log, `scoreCrossColumn(..., lane:)` / `score_cross_column(..., lane)`) is a run of many recalls with no queue to release at.

Query encoding, the applied rerank and inline fact vectors at filing stay on the recall lane.

## Reporting

The existing placement report carries the lanes. `EncoderPlacementReport` gains `lane` (`recall` | `bulk`) and `requestedUnit` / `requested_unit`; `encoderPlacements(for:)` / `encoder_placements` returns one report per encoder kind and lane. Rust builds them with `EncoderPlacementReport::from_placement(kind, lane, model_id, requested_unit, placement)` and `not_loaded(kind, lane, model_id, requested_unit, reason)`. A bulk lane that shares the recall encoder reports the recall encoder's placement; a bulk lane with its own encoder reports that encoder, or `not-loaded` while none is held.

The serve prints one stderr line per report:

```
mootx01 encoder: estate <uuid> <model-id> <kind> <lane> on <unit>[ (requested <unit>)][ (fallback: <reason>)]
```

` (requested <unit>)` appears when the unit differs from the requested one, ` (fallback: <reason>)` when a reason is recorded.

`moot_estate_status` `encoders` entries are `{kind, lane, model_id, requested_unit, unit, fallback_reason?}`, required `["kind","lane","model_id","requested_unit","unit"]`, `requested_unit` one of `neural-engine`, `gpu`, `cpu`, and `unit` one of those or `not-loaded`. The selected catalog digest is `379a84befa84f1aafdc681f2520a7dc4f2b2f79962a368b1e44cd66ed33f9635` in both ports.

The drain status detail of `span_encode` and `facts.vectors` names the bulk lane's unit in both ports (`model: <id> on <placement>`), or ` on <bulk unit> (bulk lane, not loaded)` while the bulk lane's own encoder is not held.

## Documents

CORPUSKIT SPEC + INTERFACE (factory parameter, seam option, load order, Rust providers, candle placement), GENIUSLOCUSKIT SPEC + INTERFACE (the two settings, the bulk lane lifecycle, the placement report), ARIA_MCP INTERFACE (status fields, catalog digest), CROSSENCODER SPEC + INTERFACE (the scorer's unit and lane), each bumped per VERSIONING.md.

## Tests

- Settings parse: absent file, section or key is `neural-engine` for both lanes; each unit reads; a bad value is refused with the key named. Swift `EncoderComputeUnitsTests.parseTheSettings` (GeniusLocusKit `EncoderActivationTests.swift`); Rust `encoder_compute_units::tests::the_settings_parse_with_defaults_and_named_refusals`.
- The factory passes the unit to the seam: Swift `PairScorerFactoryFakeClampTests.factoryPassesTheUnitToTheSeam` (the DEBUG seam records the unit, the engine by default, on every build).
- The load order: Swift `EngineLoadPolicyTests` `gpuRequestSkipsTheEngine`, `gpuRequestFallsBackToCPU`, `cpuRequestIsTheLastUnit`, `engineThenGPURefusedFallsBackToCPU`, `reattemptOnlyWhenTheEngineWasRequested` (CorpusKit `CoreAISpanInferenceTests.swift`).
- Activation returns one encoder for both lanes while the units match and a distinct bulk encoder, built once, released after the span-encode queue drains or the fact-vector pass ends, when they differ: Swift `matchingUnitsShareOneEncoder`, `aDifferentBulkUnitGetsItsOwnEncoder`, `concurrentBulkRequestsShareOneLoad`; Rust `matching_units_share_one_encoder`, `a_different_bulk_unit_gets_its_own_encoder_released_when_the_queue_drains`, `the_fact_vector_pass_releases_the_bulk_encoder_when_it_ends` (`encoder_placement_tests.rs`); the cross encoder's bulk scorer: Swift `CrossEncoderStageDirectorTests.bulkLaneScorer`, Rust `the_bulk_lane_shares_the_recall_scorer_while_the_units_match`.
- Status carries each lane's requested unit and effective unit after a forced fallback: Swift `statusCarriesTheEffectiveUnitAfterAFallback`; Rust `the_status_carries_the_effective_unit_after_a_forced_fallback` and `encoder_placements_report_each_seam_and_lane_and_the_serve_line_prints_them`.
- Rust, restated to the ONNX default: on macOS an engine request is honoured, a GPU request registers Core ML with the GPU and never the engine, and a CPU request registers the CPU provider alone, each reported as requested (`onnx_encoder_tests.rs` `the_minilm_graphs_rank_the_fixture_pairs_and_report_the_engine`, run when `MOOT_ONNX_ENCODER_ASSETS` and `ORT_DYLIB_PATH` are set); a candle seam asked for the engine or the GPU reports its CPU fallback (`candle_placement::tests::a_candle_seam_reports_its_cpu_fallback`).

## Out of scope

No change to which lane encodes what, to batch sizes, or to the models. The benchmark harness keeps the product defaults; a benchmark that wants the Neural Engine free sets `bulk_compute_unit` in the estate settings.
