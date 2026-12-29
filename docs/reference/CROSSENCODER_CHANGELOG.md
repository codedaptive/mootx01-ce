# CROSSENCODER changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries, moved from CROSSENCODER_INTERFACE.md on 2026-12-09

### 1.9.0 -- 2026-10-14

Checked against the code of both ports. § 1: the layout names the files that carry the surface today (`CrossEncoderActivation.swift` and `CrossEncoderLifecycle.swift` beside `RecallDirector/`, `CoreAIEntrypointModel.swift`, `InferenceShape.swift`, `onnx_pair_inference.rs`, `onnx_tokenizer.rs`, `shape_ladder.rs`, `candle_placement.rs`, `cross_encoder_lifecycle.rs`, `encoder_runtime.rs`) and the shared fixtures (`cross_encoder_tokenizer_parity.json`, `cross_encoder_reference_logits.json`, `cross_encoder_lifecycle.json`, `cross_encoder_pool_pick_fixture.json`). § 2: `CrossEncoderEffort` and `minilmL6Revision` / `MINILM_L6_REVISION`; Rust `compute_placement()` on `PairScorer` / `PairInference`; `RerankDirective.requirement` with `strictTranscript()` / `strict_transcript` and `is_strict_transcript`; `CrossEncoderLimits.poolCeiling` / `POOL_CEILING`; the strict transcript evidence types; Rust `stage_millis` is `u64`. § 3: reason `temporarilyUnavailable` / `TEMPORARILY_UNAVAILABLE` and the Rust strict reasons; `replacing` carries `withheldBySensitivity:` and `route:`; Swift `pairScorer(profile:for:now:holding:lane:)`, public `crossEncoderLaneLine(for:)`, `endCrossEncoderUse(for:)`, `setTestPairScorerMaker(_:)`, Rust `set_test_pair_scorer_maker`; `CoreAIPairInference.fixedLength` is the asset's longest shape, not nil; `OnnxPairInference` `shapes` and `encode_pair`. § 5: the fusion entry (retired in 1.2.0) gives way to the pool-pick, ONNX Runtime reference and lifecycle entries. § 6: the example line reads `backend=coreai` and the default `pick=score`.

### 1.8.2 -- 2026-10-13

Changelog wording: process references removed. No contract change.

### 1.8.1 -- 2026-10-12

Combines the entries of two development lines (one to 1.8.0, the other to 1.6.0). The two lines numbered some versions independently, so a version can appear once per line below; both entries are kept, newest date first. Reconciled: pair_scorer_for takes the second line's now_millis lifecycle and the first line's lane; provisioned_cross_encoder_limits keeps the effort parameter.

### 1.6.0 -- 2026-10-12

Both ports: the lane lifecycle surface (`activate_cross_encoder`, `release_idle_cross_encoders`, `cross_encoder_lane_state`, `set_cross_encoder_timings`, the three timing constants); Rust `pair_scorer_for` takes `now_millis` and drops the profile argument. `coldLoad` is true when that rerank loaded the model (first rerank, and the first after an idle release). Supersedes 1.4.0.

### 1.8.0 -- 2026-10-04

`CrossEncoderLimits(effort:)` / `from_effort`; `CrossEncoderReport.effort` and `candidatePick` / `candidate_pick` (Swift init parameters defaulted to nil, `with_setting` in Rust); `CrossEncoderStage.PoolRow` and `poolOrder(_:pick:)` / `PoolRow` and `pool_order`; `provisionedCrossEncoderLimits` / `provisioned_cross_encoder_limits` take the recall effort level. The recall settings themselves: GENIUSLOCUSKIT_INTERFACE § Recall settings.

### 1.7.0 -- 2026-10-03

Compute-unit preferences, both ports. Swift
`PairScorerFactory.make` takes `runtimeAccounting:` and
`computeUnit: ComputePlacement.Unit = .neuralEngine`; the DEBUG seam takes
`computeUnit:` and hands it to `makeInference`; `CoreAIPairInference.init`
takes `computeUnit:` with no default; its placement is the requested unit or
a reported fallback on the next unit of neural-engine, gpu, cpu.
`pairScorer(profile:for:lane:)` / `pair_scorer_for(handle, profile, lane)`
serve the recall and bulk lanes. Rust `PairScorerFactory` batch and
accounting variants take `unit: PlacementUnit`; `OnnxPairInference::load`
takes the unit; a candle scorer reports its CPU fallback.

### 1.6.0 -- 2026-10-02

Combines the entries of two development lines (one to 1.3.0, the other to 1.5.0). The two lines numbered some versions independently, so a version can appear once per line below; both entries are kept, the first-named line's first.

### 1.3.0 -- 2026-10-01

Combines the entries of two development lines (one to 1.1.1, the other to 1.2.0). The two lines numbered some versions independently, so a version can appear once per line below; both entries are kept, the first-named line's first.

### 1.1.1 -- 2026-09-30

- §3 Rust `pair_tokenizer`: loads `tokenizer.json` with `encode_special_tokens` on, so literal special-token text in the query or the span is ordinary text, as Swift `WordPieceTokenizer.tokenizePair` reads it (CORPUSKIT_SPEC § 12.4). No signature change.


### 1.5.0 -- 2026-10-02

Rust `backend()` reports `onnx` for the default runtime; `candle` stays the
explicit setting's name. `compute_placement()` on `PairScorer` /
`PairInference` (CORPUSKIT INTERFACE 2.31.0).

### 1.4.0 -- 2026-10-02

`coldLoad` is false on a served Swift estate's first apply: the scorer is
loaded when the estate's substores are wired (GENIUSLOCUSKIT INTERFACE
4.40.0). It stays true for the first apply on an estate opened without
wiring, and in Rust. No signature changes.

### 1.3.0 -- 2026-10-01

Swift only (SPEC 1.3.0): `computePlacement()` and `reattemptEngine()` on
`PairScorer` and `PairInference` (defaults `nil` and a no-op);
`CoreAIPairInference` takes Int16 / Float16 inputs on its static
entrypoints and implements both.

### 1.2.0 -- 2026-09-29

`CrossEncoderStage.fuse` / `fuse` and `CrossEncoderStage.reorder` / `reorder` removed (SPEC 1.2.0: the logit is an atomic column); `Reason.laneUnsupported` / `LANE_UNSUPPORTED` added; the shared fusion fixture retired. The column scorer is GeniusLocusKit's internal `scoreCrossColumn` / `score_cross_column` (GENIUSLOCUSKIT_INTERFACE 4.25.0).

### 1.1.0 -- 2026-09-18

ADR-029: `CoreMLPairInference` removed, `CoreAIPairInference` added;
`PairScorerFactory.make` (both overloads) is `async` because the Core AI load
is. `GeniusLocusKit.CrossEncoderActivation` awaits it. Rust unchanged.

### 1.0.3 -- 2026-09-08

- `PairScorerFactory.make(makeInference:)`: gated behind `#if DEBUG` (test seam,
  not product API). The Rust factory carries no unconditional public seam; Swift
  now matches. The production overload `make(profile:modelDirectory:batchSize:)`
  is unchanged.
- `PairScorerFactory` (Swift): injected-constructor branch now runs before the
  directory and vocabulary guards. An injected inference brings its own tokenizer;
  the guards apply only to the CoreML production path. Fixes the clamp-branch
  test which was failing with `modelUnavailable` because `temporaryDirectory`
  lacks `vocab.txt`.
- `CrossEncoderActivation.setTestPairScorerMaker` (GeniusLocusKit): doc comment
  now states the seam takes precedence over the resolver.

### 1.0.2 -- 2026-09-08

- `PairInference` protocol: added `fixedLength: Int? { get }` requirement.
  `CoreMLPairInference` satisfies it via the CoreML `input_ids` shape constraint
  (was documented only under `CoreMLPairInference` in 1.0.1; it is now a
  protocol requirement because the clamp-branch test injects a fake via the
  `makeInference` seam and reads `fixedLength` through the protocol).
- `PairScorerFactory.make`: added `makeInference` parameter (default nil).
  Injectable inference constructor for testing; bypasses CoreML loading.

### 1.0.1 -- 2026-09-08

- §3 `CoreMLPairInference`: added `fixedLength: Int?` (reads CoreML `input_ids` shape
  constraint) and `rebuilding(tokenizer:)` (shares the model binary).
- §5: corrected Rust pair-id test name to `pair_tokens_match_the_shared_fixture`.
- W9-2: `ModelDirectoryResolver.swift` path corrected to `CorpusKitProviders/ModelDirectoryResolver.swift` (not in the `Encoder/` subdirectory).
- I9-1: `ProviderPairScorer` block now lists `profile`, `inference`, `batchSize` stored properties and computed `backend`.
- I9-2: `CrossEncoderReport` memberwise init added.
- I9-5: `minilmL6.tokenizerHash` value pinned (`07eced375…`) in the `CrossEncoderProfile` block.
- I9-6: `GLKRecallResult.degradedStages`/`degraded_stages` row added to §3 request/result fields; Swift and Rust both documented.
- I9-8: Rust providers block reordered: `pair_scorer_factory.rs` (non-gated) before `candle_pair_scorer.rs` (feature `candle`).

### 1.0.0 -- 2026-09-08

Initial surface, both ports.

*End of CrossEncoderInterface*

## Earlier entries, moved from CROSSENCODER_SPEC.md on 2026-12-09

### 1.9.0 -- 2026-10-14

The SPEC and the INTERFACE now carry one version, and this document moves to the INTERFACE's 1.9.0. No content changed.

### 1.8.0 -- 2026-10-14

Checked against the code of both ports. § 1 and § 3: the Rust runtime is ONNX Runtime by default (`OnnxPairInference`, feature `onnx`) and candle by explicit setting; `CrossEncoderEffort` sits with the contract; the stage's pure functions are `selectSpans` and `poolOrder` (`fuse` and `reorder` left in 1.2.0). § 5.1: `modelVersion` is the full HF revision, also the constant `minilmL6Revision` / `MINILM_L6_REVISION`. § 5.2: backends are `coreai`, `onnx` and `candle`. § 5.3: Rust's two runtimes tokenize differently (vocabulary-built tokenizer without padding for ONNX Runtime, `tokenizer.json` with pad-to-longest for candle); `CoreAIPairInference.fixedLength` is the asset's longest shape, not nil; only candle clamps to `max_position_embeddings`. § 5.8: the directive's `requirement` (`best_effort` | `strict_transcript`) and the strict transcript evidence types. § 5.9: a build without the gate records no lane state and degrades with `capability_off` (not `off`); lane and load-failure lines are logged (Rust stderr, Swift OSLog); the lane accessors are `pairScorer(profile:for:now:holding:lane:)` / `pair_scorer_for(handle, now_millis, lane)`; strict transcript ignores the manifest keys too. § 5.10: Rust feature `cross-encoder` enables `onnx` and `candle`. § 5.11: the six-shape ladder, the ONNX export and the `-onnx.json` manifest. § 6: `temporarily_unavailable` and `lane_unsupported` rows. § 5.9 `off` row: the clause "or the build has no runtime" stays the specified behaviour; the code's `capability_off` with no lane state is recorded as a defect against it, not as the contract. § 2 and § 5.10 no longer name fusion (retired in 1.2.0): the stage selects spans, scores pairs and carries the logit as a recall column, and what compiles without the gate is the request field, the report and the stage (span selection, `poolOrder` / `pool_order`, the column).

### 1.7.2 -- 2026-10-13

Changelog wording: process references removed. No contract change.

### 1.7.1 -- 2026-10-12

Combines the entries of two development lines (one to 1.7.0, the other to 1.7.0). The two lines numbered some versions independently, so a version can appear once per line below; both entries are kept, newest date first.

### 1.7.0 -- 2026-10-12

§ 5.9 rewritten (owner ruling 2026-10-12), both ports alike: the model is CHECKED at open and the lane state reported then (`on` / `off`), LOADED at the first rerank, released after 15 idle minutes and loaded again by the next rerank; a present model whose load fails is `temporarily-unavailable` (reranking skipped, retried after 30 s doubling to a 30 minute cap), not `off`. The three timing values are named constants in the lifecycle file of each port, pinned by `cross_encoder_lifecycle.json`. `cold_load` is true when that rerank loaded the model. Supersedes 1.4.0's Swift-only activation load.

### 1.6.0 -- 2026-10-11

§ 7: the shared reference vector (`cross_encoder_reference_logits.json`, tolerance 0.05) is asserted by the Core AI and the ONNX Runtime seams; the Core AI bound reads 0.1 as the test asserts. § 9: the open question on span selection, where the ports' cross columns diverge although their pair logits agree.

### 1.7.0 -- 2026-10-04

§ 1 and § 5.7 describe the column design the code has (the pool taken from the candidate buffer at step 5.95, no reciprocal-rank fusion), not the earlier head-of-final-list fusion. § 5.7: the pool order is the server's candidate pick (`score` by default, `legacy` the best-lane-rank round robin), `poolOrder` / `pool_order` in both ports. § 5.8: the report gains `effort` and `candidatePick`; the summary line prints them away from low and legacy. § 5.9: the limits come from the recall effort level, each replaced by its manifest key.

### 1.6.0 -- 2026-10-03

§ 5.9: the scorer loads on its lane's compute unit,
both ports: the recall lane on `encoder.compute_unit`, the bulk lane
(whole-pool scoring under the developer signal log) sharing it while
`encoder.bulk_compute_unit` matches and otherwise holding its own scorer
until close; fallback neural-engine, gpu, cpu with a report.


### 1.5.0 -- 2026-10-02

Rust: the pair scorer's default runtime is ONNX Runtime (`OnnxPairInference`,
backend `onnx`, the fixed-shape fp16 export with the classifier inside the
graph, Core ML on the Neural Engine on Apple hardware); candle by the
explicit `MOOTX01_ENCODER_RUNTIME=candle`. CORPUSKIT SPEC 2.33.0 § 12.5a.

### 1.4.0 -- 2026-10-02

§ 5.9: in Swift the scorer loads at estate activation (substore wiring),
not at the first apply; Rust unchanged. Reflects GENIUSLOCUSKIT SPEC 4.43.0.

### 1.3.0 -- 2026-10-01

§ 3, § 5.3, § 5.11: the Apple asset is the fp16 Neural Engine export (Int16
ids and segments, a Float16 mask, a finite pad mask, fifteen static
entrypoints, fp16 logits); `CoreAIPairInference` sorts its pairs by length
before chunking, loads with the engine preferred and reports its
`ComputePlacement` (CORPUSKIT_SPEC 2.28.0 § 12.2). Rust unchanged.

### 1.2.0 -- 2026-09-29

The classifier's logit is an atomic column of the recall rows (ruling 2026-09-29; GENIUSLOCUSKIT_SPEC 4.28.0): `fuse` and `reorder` are gone, the column is scored inside the unionBest lane over the union of the lanes' winners, the Ranker's `crossRerank` formula ranks by it when the directive applies, and every logit is logged. I-5 (the manifest may raise pool and head to the ceiling 512), I-7, § 5.6, § 5.7, § 5.9 and § 7 rewritten; the fixture `cross_encoder_parity.json` retired. New degrade reason `lane_unsupported`.

### 1.1.0 -- 2026-09-18

ADR-029: the Apple runtime is Core AI. `CoreAIPairInference` scores a chunk
of pairs in one `[B, L]` inference over the float32 `.aimodel`
(`export-coreai.py --kind cross-encoder`); `CoreMLPairInference` and the
`.mlmodelc` are gone. `fixedLength` is `nil` on Apple (dynamic asset), so the
profile alone clamps there. § 1, § 3, § 5.3, § 5.11 and the verification
list updated. Rust unchanged.

### 1.0.4 -- 2026-09-14

§8: the router's Route 1 transform is the degradable `apply` directive
(reason `route:cross_encoder_routing`); `.strictTranscript()` is the transcript
operation's own. No stage contract change.

### 1.0.3 -- 2026-09-14

§8: production activation stated as recall router route 1 behind the
`cross_encoder_routing` estate preference, with the route's predicate (a
conversation question) and its transform (`.strictTranscript()`). No
contract change.

### 1.0.2 -- 2026-09-14

§8: noted that the production activation path for dialogue queries is the recall router; cross-reference to `GENIUSLOCUSKIT_SPEC.md § RECALL_ROUTER`. No contract change.

### 1.0.1 -- 2026-09-08

- §5.3: added position-limit clamp rule, effective `maxTokens` is
  `min(profile.maxSequence, model.fixedLength)`; Swift reads from the Core AI seam (nil for the dynamic asset)
  `input_ids` shape constraint, Rust from `max_position_embeddings` in
  `config.json`.
- I9-4: Removed mid-sentence bold from "contract that spans two kits" in § 1; prose only, no contract change.

### 1.0.0 -- 2026-09-08

Initial contract: the packaged ms-marco-MiniLM-L-6-v2 profile, the pair
scoring contract and pair tokenization in CorpusKit, the CoreML and candle
runtimes behind `PairScorerFactory`, the GeniusLocusKit stage (span
selection, the lab's fusion rule, the widened cut), the request directive
and the report, the per-estate lifecycle, the manifest limits, the
compile gates and the packaging profile. Both ports.

*End of CrossEncoderSpec*

## 1.10.0 -- 2026-12-09

- skspkoqonmpxnoypsszquxstntolxxql: land skspkoqonmpxnoypsszquxstntolxxql (zone/orc)
- tllmtlqospxsrmwwkpluqqwruoptvuuk: land tllmtlqospxsrmwwkpluqqwruoptvuuk (zone/orc)
- zosslmlysptqtzmzkosllvypmoqwqqxv: land zosslmlysptqtzmzkosllvypmoqwqqxv (zone/orc)
- 2026-12-09 — vvuzmoyxzxvzqyxuwymmqszwwkpupkxq (orc, docs and check config, patch): install.sh checks the command-line binaries with Gatekeeper as spctl --type open --context context:primary-signature, which SECURITY.md states; the old --type execute form rejected every bare binary, so install failed on every Mac. CROSSENCODER_INTERFACE cites the GeniusLocusKit coordinator and recall files that hold the cross-encoder limits, registry, insertion and fields after the split. MPI_SLOW_24 states the batch build range as 0 to 215 s. jin.toml checks build GeniusLocusKit's Rust cross-encoder and harness-keyfile features.

## 1.9.2 -- 2026-12-10

- tnkwsxtvtovkqulntknmnzotutzlpmvq: docs: CORPUSKIT_SPEC and CROSSENCODER_SPEC describe the cross encoder's two-asset fp16 Core AI form (ADR 0026) apart from the one-asset span encoder, and what a directory missing one asset does; LOCUSKIT_INTERFACE labels insertRecallTraces(_:now:) as on DrawerStore and Estate. Doc-Level: major

## 1.9.3 -- 2026-12-11

- swoxtmtvmlnyoqrvmmvpvlxolmpsypus: docs: FactExtractionKit Arctic members read Int16 input_ids or Float16 input_hi/input_lo per length; a wrong-form finder member graph fails the load as assetMismatch (SPEC :1246 closes qrsvvtmm#1); Rust refuses a Core AI Arctic member folder as unsupportedPackage; the fp16 live check reports the load path. LocusKit INTERFACE: Swift verbs and store writes take a required now; Rust _at forms and the staged clockless list as the code has them; SPEC I-6 states the DrawerStore trait defaults return DatabaseUnavailable (zxxtvvrr#1 SPEC half). CROSSENCODER_SPEC names the two-asset packer.

## 1.9.4 -- 2026-12-11

- torpooqztznuwlroosvskyyxruwmpqms: land torpooqztznuwlroosvskyyxruwmpqms (orc)

## 1.10.1 -- 2026-12-14

- klkwlvsqxnqurxzxpomltxkzqkyupqvo: land klkwlvsqxnqurxzxpomltxkzqkyupqvo (orc)
- omytmqttukwotsopksrtsrvomvommpmm: orc: designer specs, jin.toml and SDK.MD for M4, M5, M8 and the db.key race, on develop 8a2f8fdc60. jin.toml: fact-extraction-kit-providers-integration stops passing MOOT_GLICLASS_CANDLE_MEMBER and passes MOOT_ARCTIC_ONNX_SELECTOR and MOOT_CROSS_ENCODER_JUDGE_V24_ONNX; the four ServingLib checks also cover SubstrateKernel, IntellectusLib and SubstrateTypes (fixes Nagatha spkuxrstowuwpzqkxuwqwwysktqnlqto#1); EstateEncryption's harness lane gets three checks, swift-EstateEncryption-harness-unit and -harness-zone (--traits HarnessKeyfile) and estate-encryption-harness-unit (--features harness-keyfile), since make test-one never reaches the Swift or Rust runner on a Jin team (EstateEncryption #69361). Designer specs: FACTEXTRACTIONKIT_SPEC Rust GLiClass members on ONNX only, standalone selector head order from the manifest (ADR 0045), v2 judge token-id refusal; SERVINGLIB_SPEC 3, 4, 11; ADR 0046 and PERSISTENCEKIT_SPEC ensure_install_key through EstateEncryption custody; ESTATEENCRYPTION_SPEC 8.6 step 4 and 8.5 load adopt a backup folder a racing first starter made after one more check, 8.3 and 8.7 in line (ADR 0047), SPEC 10 and INTERFACE test commands as jin.toml runs them; CROSSENCODER SPEC and INTERFACE without the candle pair scorer, manifests apple and onnx only; ENCODER_MODEL_PACKAGING Rust packages are the ONNX exports; LOOPBACKHTTP_SPEC 8 socket code Unix only. SDK.MD lists ServingLib under moot-system. Doc-Level: major

## 1.10.2 -- 2026-12-21

- olvuxsmltpkrxmyrxmwxnmvynykttkvt: land olvuxsmltpkrxmyrxmwxnmvynykttkvt (orc)

## 1.10.3 -- 2026-12-23

- qqryvuskrlvxwxwmvyvpupkzsrvmwtmt: land qqryvuskrlvxwxwmvyvpupkzsrvmwtmt (orc)
