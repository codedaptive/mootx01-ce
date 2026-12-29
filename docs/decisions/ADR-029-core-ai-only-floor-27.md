---
status: proposed
question: With the daemon and the app already at macOS 27 and iOS 27, what does the Apple inference stack look like when there is one runtime, one asset per model and no floor below 27?
authors: MOOTx01 maintainers
date: 2026-10-25
version: 0.2.3
relates_to:
  - docs/decisions/ADR-028-span-encode-throughput.md
  - docs/reference/CORPUSKIT_SPEC.md
  - docs/reference/CORPUSKIT_INTERFACE.md
  - docs/reference/CROSSENCODER_SPEC.md
  - docs/reference/CROSSENCODER_INTERFACE.md
  - docs/engineering/ENCODER_MODEL_PACKAGING.md
supersedes: none
---

# ADR-029: Core AI only: the cross encoder joins Arctic, CoreML retires, every package declares the 27 floor

## Context

- The daemon (`apps/mootx01`) declares macOS 27.0 and iOS 27.0 in its package;
  the app (`apps/Mootx01-App`) declares the same, by ruling of 2026-07-07. The
  daemon's default fact extractor, NuExtract, runs on Core AI and is macOS 27
  only. Below 27 the daemon ingests but never mines a fact; that is not the
  product. The floor is 27 in fact.
- Every kit, lib, tool and the benchmark harness still declares macOS 26 and
  iOS 26 and guards its 27 features with availability checks.
- ADR-028 E4 put Arctic on Core AI beside a CoreML seam kept as a floor for
  macOS 15 and iOS 18, systems the product does not ship to. Measured the same
  day: the two seams agree to float32 noise (cosine 1.0 to thirteen digits,
  max abs difference about 1e-7) and the Core AI seam encodes a 64-span chunk
  in 59 ms against 805 ms. Codex and Bob read that as the same encoder
  configuration, not an A/B arm.
- The cross encoder (`ms-marco-minilm-l6-cross-v1`) is CoreML only:
  `MsMarcoMinilmL6CrossV1.mlmodelc`, one prediction per pair through
  `CoreMLPairInference`. It scores up to `head` candidates times `spans`
  spans per query at recall time, the same one-at-a-time shape Arctic had.
- Bob, 2026-09-18: "move to 27 and retire the CoreML converter and the
  .mlmodelc assets to keep things simpler."

## Decision

**D1. The 27 floor, declared.** Every Swift package in the tree declares
`.macOS("27.0")` and `.iOS("27.0")`, the form the app and the daemon already
use. Availability guards for macOS 27 and iOS 27 that the floor now covers
are removed; the remaining `#if os(macOS)` splits (NuExtract is a macOS
worker) stay, because they are platform splits, not version guards. Rust is
untouched.

**D2. The cross encoder on Core AI.** `export-coreai.py` gains
`--kind cross-encoder`: the pair classifier exported from the pinned snapshot
with Int32 `input_ids`, `attention_mask` and `token_type_ids` of shape
`[B, L]`, B in 1...64 and L in 1...512, float32, one output `logits` of shape
`[B]`. A new `CoreAIPairInference` (CorpusKitProviders) tokenises the query
against each span of a chunk, pads the chunk to its longest pair and runs one
inference per chunk; `PairScorerFactory` builds it. `fixedLength` reports
`nil`: the asset is dynamic, the profile's `maxSequence` is the clamp.

**D3. CoreML retired.** `CoreMLSpanInference`, `CoreMLPairInference`,
`convert-coreml.py`, the `mlmodelc_dir` manifest type and the `.mlmodelc`
assets go. An apple manifest covers exactly `vocab.txt` and one
`aimodel_dir`. `SpanEncoderFactory` and `PairScorerFactory` build the Core AI
seam unconditionally. `build-all.sh` exports the Core AI asset for every
Apple profile and needs the Core AI Python environment (`COREAI_PYTHON`) to
build one. `install.sh` requires `<artifact>.aimodel` and `vocab.txt` on
macOS. The seam-comparison test that produced ADR-028's number is deleted
with the floor it compared against; the number stays in ADR-028.

**D4. Release assets.** The Arctic Apple release (`models-arctic-embed-s-w60`)
is republished with the `.aimodel` in place of the `.mlmodelc`; the manifest
already carries the new digest. Publishing is a push and waits on the hold;
until then a fresh `fetch-release.sh apple` fails verification and the
machine caches, which hold the export, carry the builds. The cross encoder
has no release asset yet (it resolves from a `build-all` output root); its
manifest carries the new digest for when one is cut. NuExtract's release
already ships an `.aimodel` and is unchanged.

## Gate

- The exported cross-encoder program's logits equal the HF classifier's on
  the export fixture (the same in-script check Arctic's export runs), and an
  all-pad row leaves every real row finite.
- The Core AI pair seam reproduces the lab's PyTorch FP32 reference logits
  on the packaged asset within 1e-3 (`PackagedCrossEncoderTests`), the same
  gate the CoreML seam passed; no CoreML cross-encoder asset exists on this
  machine to compare against, and the PyTorch reference is the stronger
  gate.
- Full suites green on both ports; the Rust port compiles without a change.

## Placement

| Symbol or file | Swift | Change |
|---|---|---|
| every `Package.swift` under `packages/`, `apps/`, `tools/`, `examples/` and the benchmark harness | | D1: `.macOS("27.0")`, `.iOS("27.0")` |
| `@available(macOS 27…)` / `#available(macOS 27…)` in MootIntentKit, MootFoundationModelsKit, FactExtractionKitProviders, MootCoreAIWorker, CorpusKitProviders | | D1: removed where the floor covers them |
| `tools/encoder-models/export-coreai.py` | | D2: `--kind cross-encoder`, `PairLogit` wrapper, three inputs, `logits` output |
| `CoreAIPairInference` (new) | `Encoder/CoreAIPairInference.swift` | D2 |
| `PairScorerFactory` | `Encoder/PairScorerFactory.swift` | D2, D3: builds the Core AI seam only |
| `GeniusLocusKit.pairScorer(profile:for:)` | `CrossEncoderActivation.swift` | D2: `async`; a `.loading` slot holds the in-flight task so one cold load per estate survives the suspension |
| `SpanEncoderFactory` | `Encoder/SpanEncoderFactory.swift` | D3: Core AI only, no selector |
| `CoreMLSpanInference`, `CoreMLPairInference`, their tests, `CoreAISeamComparisonTests` | | D3: deleted |
| `tools/encoder-models/convert-coreml.py`, `build-all.sh`, `manifest_tools.py`, `test_manifest_tools.py`, the three apple manifests, `README.md` | | D3: converter deleted, Core AI export mandatory for Apple, `aimodel_dir` the only Apple artifact type |
| the root `install.sh` | | D3: required entries `<artifact>.aimodel vocab.txt` |
| the benchmark harness Makefile stage targets | | unchanged paths; the cache directory now holds `.aimodel` |
| `apps/Mootx01-App/project.yml` resources | | unchanged path; the resource directory now holds `.aimodel` |
| specs: CORPUSKIT, CROSSENCODER, ENCODER_MODEL_PACKAGING, ENCODER_RERANK_CONTRACT, ADR-028 floor wording | | D3 |

## Consequences

- One runtime, one asset and one seam per model on Apple. The iOS bundle
  loses the 134 MB CoreML Arctic asset.
- The cross encoder's recall-time stage gets Arctic's batch shape; the clock
  is recorded here when measured.
- Anyone on macOS 26 or below cannot run the daemon; they could not mine
  facts on it before this record either.
- Cross-port conformance is untouched: the Rust port's candle path and its
  vectors do not change.

## Changelog

- 2026-09-18 v0.1: proposed (Bob: move to 27, retire the CoreML converter and the .mlmodelc assets).
- 2026-09-18 v0.2: landed on the tree; the cross-encoder export matches the HF classifier exactly and the Core AI pair seam meets the 1e-3 reference-logit gate; 41 packages declare 27; the CoreML seams, converter, manifest type and test fixtures are gone.
- 2026-10-13 v0.2.1: Changelog wording: process references removed. No contract change.
- 2026-10-19 v0.2.2: The installer row names the root `install.sh`, the one
  Community Edition ships (R-137, ruling ee-path-citations). No contract change.
- 2026-10-25 v0.2.3: Wording: team agent names removed (machinery, R-137). No contract change.
