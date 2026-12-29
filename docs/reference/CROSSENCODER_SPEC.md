---
title: CrossEncoder Specification
version: 1.9.5
status: accepted-1.1-target
date: 2026-12-14
description: "The retrieval-time cross-encoder: the packaged pair classifier, the pair-scoring contract in CorpusKit, the span selection, pool order and cross column of the GeniusLocusKit stage, its lifecycle, gates, failure behaviour, diagnostics and manifest limits."
spec_type: encoder
authors: MOOTx01 maintainers
relates_to:
  - docs/reference/CROSSENCODER_INTERFACE.md
  - docs/reference/CORPUSKIT_SPEC.md
  - docs/reference/GENIUSLOCUSKIT_SPEC.md
---

# CrossEncoder Specification

## § 1: What this package is

The cross encoder is a retrieval-time reranker. Inside the unionBest lane,
after every recall lane has filled the candidate buffer and before
normalisation, the formula, the Ranker and the §11.18 admission gate, it takes
a pool of frame-admissible candidates, scores (query, span) pairs for the
first `head` of them with a BERT pair classifier, and writes each scored
candidate's best logit into the atomic `cross` column. It blends nothing: under
an `apply` directive the Ranker's `crossRerank` formula ranks scored rows by
logit above every unscored row (§ 5.6, § 5.7). It runs when a recall request
carries an `apply` directive, under the developer signal log, or when the
selected formula reads the column; an absent directive is bypass.

This is not a package of its own. It is a contract that spans two kits
along the same layering as the span encoder: the pair-scoring contract and
the packaged profile live in CorpusKit (`Encoder/`), the native runtimes in
the provider targets (Core AI on Apple; ONNX Runtime in Rust, whose pair
factory refuses `MOOTX01_ENCODER_RUNTIME=candle`), the
stage, its lifecycle and the manifest limits in GeniusLocusKit, and the
model packaging in `tools/encoder-models`. No new table, no new process, no
runtime download.

## § 2: Scope

This specification defines:

- the one packaged profile and its identity (§ 4, § 5.1)
- the pair-scoring contract every scorer satisfies (§ 5.2)
- the pair tokenization rule (§ 5.3)
- how the stage selects spans, scores pairs and carries the logit as a recall
  column (§ 5.4 to § 5.6)
- where the stage sits in recall and what it may change (§ 5.7)
- the request directive, the report and the degradation vocabulary (§ 5.8, § 6)
- the per-estate lifecycle and the manifest limits (§ 5.9)
- the compile gates (§ 5.10)
- packaging and the model directory (§ 5.11)

This specification does NOT define:

- API signatures: those live in `CROSSENCODER_INTERFACE.md`
- when a caller SHOULD ask for the stage (a recall strategy decision that
  belongs to a later library; the stage only consumes the decision)
- the ARIA verb surface that will carry the directive (deferred with the
  Distiller, orderRanked and Skim surface work)
- quality claims or tuning of the reranker (a separate follow-up effort)

## § 3: Position in the kit family

```
CorpusKit (contract)          CorpusKitProviders / corpus-kit-providers (runtimes)
  CrossEncoderProfile           CoreAIPairInference  (Apple, two fp16 .aimodel assets)
  CrossEncoderEffort            OnnxPairInference    (Rust, feature onnx)
  PairScorer, PairInference     PairScorerFactory
  ProviderPairScorer            ModelDirectoryResolver (known hash + files)
  RerankDirective
        │
        ▼
GeniusLocusKit (composition)
  CrossEncoderStage (selectSpans, poolOrder)        CrossEncoderReport
  RecallDirector.recall / recall_scored            manifest limits
  pairScorers[handle] (both ports: checked at estate open, loaded at first rerank, released when idle; close drops)
```

**Depends on:** CorpusKit `Spanner` (word split and windows), the span
rerank seams when registered (`SpanRerankEncoding`, `SpanVectorReading`),
`ModelDirectoryResolving`.

**Consumed by:** any caller that builds a `GLKRecallRequest`. Today no ARIA
tool sets the directive; internal callers pass none.

## § 4: Invariants

- **I-1 One profile.** The packaged profile is
  `cross-encoder/ms-marco-MiniLM-L-6-v2` at HF revision
  `233902d25c440f23af6f7d6e94d2946bac0bee0a`, identity
  `ms-marco-minilm-l6-cross-v1`, FP32, pair limit 512 tokens, pool 50, head
  30, spans 3, RRF k 60. `CrossEncoderProfile.minilmL6` / `minilm_l6()` is
  byte-identical across ports.
- **I-2 Off unless asked.** A request without a directive, or with
  `bypass`, produces hits byte-identical to a request built without the
  field. Only `apply` runs the stage.
- **I-3 Membership is preserved for distinct ids.** The stage reorders within
  the pool it was handed and never adds or re-hydrates a hit. Duplicate ids
  within the pool are dropped, so the output can be shorter than the pool;
  membership is preserved only for distinct ids. The tail beyond the pool
  keeps its order.
- **I-4 Every failure degrades.** No path of the stage throws to the caller.
  An `apply` that cannot run returns the incoming order, a report with a
  reason, and `recall.cross_encoder_degraded` on `degradedStages`.
- **I-5 Bounded maxima.** The profile's pool and head are the defaults; the
  estate manifest may raise them up to the ceiling (512, the widest unionBest
  buffer) so an estate scores its whole candidate pool, or lower them. Spans
  per candidate never rise above the profile; a stored value above a bound is
  clamped on read.
- **I-6 Same pairs, both ports.** The pair tokenization (`[CLS] q [SEP] s
  [SEP]`, segment ids 0 / 1, longest-first truncation, ties trim the query)
  yields identical ids in both ports for identical text; the fixture pins
  them.
- **I-7 An atomic column, both ports.** The classifier's best logit per
  candidate is a column of the recall rows and is fused into no other lane
  (GENIUSLOCUSKIT_SPEC 4.28.0); the Ranker's `crossRerank` formula ranks by
  it when the directive applies, and both ports produce the same column for
  the same pool.
- **I-8 Reserved name.** `RecallShape.presetNames` does not include
  `cross_encoder`; the name stays reserved for the surface work.

## § 5: Behavioral contracts

### 5.1 Profile

`CrossEncoderProfile` carries `modelID`, `modelVersion` (the full 40-hex HF
revision in both ports; the same value is the constant
`CrossEncoderProfile.minilmL6Revision` / `MINILM_L6_REVISION`),
`tokenizerHash` (SHA-256 of `vocab.txt`, the same uncased BERT vocabulary
the floor sentence encoder ships), `maxSequence`, `pool`, `head`, `spans`
and `rrfK`. `artifactName` is the Pascal-cased model id
(`MsMarcoMinilmL6CrossV1`), the base name of the two Apple assets (`-embed`, `-encode`). Serialised
field names are column-style (`model_id`, `rrf_k`, …). The profile is not
persisted per estate.

### 5.2 Pair scoring

A `PairScorer` returns one finite logit per span, in span order
(`count == spans.count`); an empty span list returns empty without touching
the model. Higher is more relevant; the scale is the model's own and is only
compared within one call. `ProviderPairScorer` drives a `PairInference` seam
(text pairs in, raw logits out) in `batchSize` chunks (default 8) and raises
`EncoderError.inferenceFailed` when a batch returns the wrong count or a
non-finite value. Every scorer names its `backend` (`coreai` for the Swift
Core AI seam, `onnx` for the Rust runtime, or a test double's own name).

### 5.3 Pair tokenization

`[CLS] query-pieces [SEP] span-pieces [SEP]`, segment ids `0` through the
first `[SEP]` and `1` after. While the two piece lists together exceed
`maxSequence - 3`, the last piece of the LONGER list is dropped; on a tie the
query's. This is the reference `truncation="longest_first"`. Swift performs
it in `WordPieceTokenizer.tokenizePair`. Rust uses the `tokenizers` crate
pair encode with `TruncationStrategy::LongestFirst`: the ONNX Runtime seam
builds its BERT WordPiece tokenizer from `vocab.txt` (`OnnxTokenizer`, no
padding; the seam pads each chunk onto its planned shape).

The effective `maxTokens` for the tokenizer is clamped to `min(profile.maxSequence,
model.fixedLength)` when the compiled model carries a positional ceiling tighter
than the profile's nominal limit. `CoreAIPairInference.fixedLength` is the
asset's longest entrypoint length (`ShapeLadder.maxLength`, 512 for the
packaged export, equal to the profile's), so on Apple the clamp fires only
for an asset exported shorter. When the clamped value is smaller than
`profile.maxSequence`, the Swift factory rebuilds the tokenizer with the
tighter budget before constructing the scorer. In Rust the ONNX Runtime
seam truncates at `profile.max_sequence`.

### 5.4 Span selection

For each scored candidate the stage builds up to `spans` texts:

1. When the estate has a registered span rerank source and the query
   encodes, the candidate's stored int8 span rows under the registered
   encoder's model id are ranked by their cosine against the query
   (`SpanRerankStage.dotQuery`, ties by span index) and the best `spans`
   are rebuilt from the hydrated content's word list (`Spanner.words`) by
   `[startWord, endWord)`.
2. Otherwise, or when no usable row exists, the content is windowed with the
   Spanner (`windowWords` and `overlapDivisor` of the registered encoder's
   spec, the floor spec's when none; at most `spans` spans) so a record
   whose span rows have not drained is still scored.

Empty spans are dropped. A candidate with no hydrated content, or no
non-empty span, is unscored and keeps its incoming rank.

### 5.5 Scoring

The head is the first `head` candidates of the pool. Each head candidate
with spans is scored in one `PairScorer.score(query, spans)` call; its
logit is the maximum over its spans. A scorer failure on any candidate
degrades the whole apply (`scorer_failed`).

### 5.6 The column

Each scored candidate's logit is the maximum over its spans and becomes the
candidate's `cross` column on the recall rows (`RecallScoreVector.cross` on
the returned hit; NaN where the candidate was not scored). Nothing here
reorders or fuses: the Ranker's `crossRerank` formula (GENIUSLOCUSKIT_SPEC
4.28.0) ranks scored rows by logit above every unscored row when the
directive applies, and every logit is written to the recall signal log.

### 5.7 Position in recall and the widened cut

The column is scored inside the unionBest lane (step 5.95), after the
candidate rows are merged and back-filled and before the Ranker, over the
pool the director proposes: the frame-admissible rows in the server's
candidate pick order, cut at `pool`; the first `head` of them are scored. The
pick (GENIUSLOCUSKIT_SPEC § Recall settings, `recall.candidate_pick`) is
`score` by default (the raw score before normalisation, higher first, ties by
id) or `legacy` (the best rank in any lane, span included and `bm25` the
depth-1000 lexical rank, round robin over the lanes, ties by id); the order is
`CrossEncoderStage.poolOrder` / `cross_encoder_stage::pool_order` in both
ports. The strict transcript recipe admits
only eligible transcript rows to the pool and the returned page carries no
other row.

An apply with a packaged profile widens the lanes' presentation cut to the
pool before the lanes run: the director raises the lane request's `limit` to
`pool` when the caller's limit is smaller; `frontierK` is computed from the
caller's limit and is unchanged. After the lane the hits are re-cut to the
caller's limit. A bypass, an absent directive or an unknown profile never
widens and returns the lanes' own cut untouched. A degraded apply leaves the
column unscored and the resolved formula ranks, so the incoming order stands.
A directive on a lane other than unionBest reports `lane_unsupported`.
`result.request` is always the caller's request.

### 5.8 Directive and report

`RerankDirective { action: bypass | apply, profileID, reason?, requirement }`
travels on `GLKRecallRequest.rerankDirective` / `rerank_directive` (default
none). `requirement` is `best_effort` (the default, omitted from the
serialised form; Swift case `generic`, Rust `BestEffort`) or
`strict_transcript` (`RerankDirective.strictTranscript()` /
`strict_transcript(reason)`), the fail-closed transcript recipe (§ 8). It
carries no benchmark type, gold answer, expected identifier or difficulty
guess.

`GLKRecallResult.crossEncoder` / `cross_encoder` is nil when the request
carried no directive and otherwise a `CrossEncoderReport`: `status`
(`applied` | `bypassed` | `degraded`), `requested`, `reason` (a degrade
reason, or the directive's own code echoed), `profileID`, `modelVersion`,
`backend`, `pool`, `head`, `spans`, `scored`, `coldLoad`, `stageMillis`,
`strictTranscript` (the strict transcript evidence, present only for a
`strict_transcript` directive: Swift `StrictTranscriptRerankOutcome`, Rust
`StrictTranscriptEvidence`), and `effort` / `candidatePick` (`candidate_pick`): the
recall effort level and the candidate pick, set when the director resolved
the limits from the server setting, nil for bypass and strict transcript.
`summaryLine` renders the one line a composer prints:
`cross_encoder: <status> profile=<id> [reason=…] [backend=…] [effort=…]
[pick=…] [pool=… head=… scored=… [cold_load] [ms=…]]`, with `effort=` only
away from low and `pick=` only away from legacy.

### 5.9 Lifecycle and manifest limits

The lane's state per estate lives in `pairScorers[handle]` /
`pair_scorers`; the scorer is built with `PairScorerFactory` under the actor
(Swift) or under one `RefCell` borrow (Rust). `close` drops the slot. A host
or test may register a scorer directly (`registerPairScorer` /
`register_pair_scorer`); it is resident and never released.

The cross encoder has one lifecycle in both ports (owner ruling
2026-10-12; Swift `CrossEncoderLifecycle.swift`, Rust
`cross_encoder_lifecycle.rs`).

**Lane states.** The lane is `on`, `off` or `temporarily-unavailable`.

| State | Meaning | Placement read (`encoderPlacements` / `encoder_placements`) |
|---|---|---|
| `on`, resident | the scorer is loaded | the real unit (`neural-engine`, `gpu`, `cpu`) |
| `on`, idle | the model's files were checked and the scorer is not loaded; the next rerank loads it | `not-loaded`, no reason |
| `off` | the model is missing or does not match its pinned hash, or the build has no runtime; stays off until the next open finds the model installed | `not-loaded` with reason `model_unavailable` |
| `temporarily-unavailable` | the files are present but the load failed (out of memory, busy); reranking is skipped, the load is retried later | `not-loaded` with reason `temporarily_unavailable` |

**Check at open, load on first use.** Opening an estate whose provider is
the encoder CHECKS the model and loads nothing: the same
`ModelDirectoryResolving` the span encoder uses must return the directory,
which is the existing integrity check (every required file present, and the
`vocab.txt` sha256 equal to the profile's `tokenizer_hash`). The `off` row
above is the specified state for a build with no runtime. The code of both
ports differs and the difference is an open defect, not a contract change: a
build without the compile gate (§ 5.10) checks nothing and records no lane
state, so no cross placement row is reported and an apply degrades with
`capability_off` rather than reporting the lane `off`. The
serve logs the lane state at once (Rust on stderr, Swift through OSLog;
Swift also returns the text from `crossEncoderLaneLine(for:)`):
`mootx01 cross encoder: estate <uuid> lane on
(<model-id> checked, loads on first rerank)` or `lane off (<model-id>
<reason>; off until the model is installed)`. The first rerank loads the
scorer (`cold_load` true on that report) and prints the usual placement
line with the unit. An estate that was never opened through the encoder
provider runs the same check at its first rerank.

**Idle unload.** After the idle time with no rerank the scorer is released
and the lane returns to `on`, idle; the next rerank loads it again
(`cold_load` true again). `releaseIdleCrossEncoders` / `release_idle_cross_encoders`
runs at the start of every recall and may be called by a host tick. A rerank
in progress holds the scorer (Swift counts the uses under the actor; Rust is
single-threaded under the coordinator, so a release never overlaps one). A
scorer registered by a host or test is never released.

**Load failure.** A failed load of a present model skips reranking for that
query (the incoming order stands, the report is `degraded` with reason
`temporarily_unavailable`), logs one line (Rust stderr, Swift OSLog) and records a retry
time. The next rerank before that time is skipped without a load attempt;
the first rerank after it tries again. The wait doubles with each
consecutive failure and is capped; a success clears it.

**The three timing values** are named constants at the head of the lifecycle
file in each port, never literals elsewhere: idle unload 15 minutes (a
benchmark or a session pauses longer than a coffee break rarely and the
model is hundreds of MB), retry wait start 30 seconds (long enough that a
busy machine is not hammered, short enough that a transient refusal clears
within a minute), retry wait cap 30 minutes (the longest a lane stays dark
before it is tried again). Rust: `CROSS_ENCODER_IDLE_UNLOAD_MILLIS`,
`CROSS_ENCODER_RETRY_START_MILLIS`, `CROSS_ENCODER_RETRY_CAP_MILLIS`
(milliseconds); Swift: `CrossEncoderLifecycle.idleUnloadSeconds`,
`retryStartSeconds`, `retryCapSeconds` (seconds). The shared vector
`SynapseKit/Tests/Fixtures/encoder/cross_encoder_lifecycle.json` pins the
values and the retry schedule (30 s, 60 s, 120 s, ... capped at 1800 s);
both ports' tests read it. Time is the verb's `now` (Swift the call's
`Date`, Rust `now_millis`); the engine reads no clock of its own, and tests
pass shorter values through `setCrossEncoderTimings` /
`set_cross_encoder_timings`.

`CrossEncoderReport.coldLoad` / `cold_load` is true when THAT rerank loaded
the model, which is the first rerank of an estate and the first after an
idle release; it is false when the scorer was already resident.

The scorer loads on the compute unit of its lane (GeniusLocusKit
`EncoderComputeUnits`, the estate's `config.json` `encoder` settings, both
`neural-engine` by default): the recall lane, the applied rerank, on
`encoder.compute_unit`; the bulk lane, whole-pool scoring under the
developer signal log, on `encoder.bulk_compute_unit`
(`pairScorer(profile:for:now:holding:lane:)` / `pair_scorer_for(handle,
now_millis, lane)`). While the two units match the bulk lane uses the recall lane's
scorer. When they differ the bulk lane builds its own scorer on its unit at
its first request and holds it until `close` (the lane is a run of many
recalls with no queue to release at); a failed bulk load degrades that
recall and is not cached. A load that cannot run on its unit falls back in
the order neural-engine, gpu, cpu and reports it (CORPUSKIT_SPEC § 12.2,
§ 12.5a).

Limits, read per apply: the server's recall effort level
(`recall.effort`; CorpusKit `CrossEncoderEffort`: low 50 / 30 / 3, the
profile's own, medium 100 / 60 / 3, high 150 / 100 / 3, ultra 512 / 300 / 3;
unset is low) gives the defaults, and each manifest key, a positive integer as
text, replaces its level value when present: `cross_encoder_pool` (candidates
pooled) and `cross_encoder_head` (candidates scored), clamped to the ceiling
512 (`CrossEncoderLimits.poolCeiling` / `POOL_CEILING`); `cross_encoder_spans`
(spans per candidate), clamped to the profile. Strict transcript keeps the
profile's 50 / 30 / 3 whatever the level and whatever the manifest keys. `cross_encoder_profile` names the packaged profile a future
surface default should mean; the stage does not read it today.

### 5.10 Compile gates

Swift trait `CrossEncoder` on GeniusLocusKit defines `MOOTX01_CROSS_ENCODER`
and compiles the scorer load; the request field, the report and the stage
itself (span selection, the pool order `poolOrder` / `pool_order`, and the
logit column) compile regardless. Rust feature `cross-encoder` (`corpus-kit-providers/onnx`)
does the same. With the gate off an `apply` degrades with `capability_off`.
The product targets (`apps/mootx01`, both ports) enable the gate; the kit
default is off.

### 5.11 Packaging and the model directory

The Apple model directory holds `vocab.txt` and the two assets of aimodel's
two-asset fp16 Core AI form (aimodel ADR 0011; ADR 0026),
`<artifactName>-embed.aimodel` and `<artifactName>-encode.aimodel`.
`embed_r<B>_l<L>` takes Float16 `input_hi`, `input_lo` (id = hi × 256 + lo,
ModelRuntimeKit `TokenIDSplit.hiLo`) and Float16 `token_type_ids` `[B, L]`
and returns Float16 `embeddings` `[B, 384, 1, L]`. `encode_r<B>_l<L>` takes
`embeddings` and a Float16 `attention_mask` `[B, L]` (pad masked with a
finite `-1e4`) and returns one fp16 `logits` output `[B]`. Each entrypoint
has exactly these inputs and outputs; `tools/encoder-models` refuses any
other at pack time, and the seam checks that each named input and output is
present when it opens an asset. Each asset carries
one static entrypoint per shape of the shared six-shape ladder (`r1_l32`,
`r1_l64`, `r1_l512`, `r16_l128`, `r16_l256`, `r64_l128`) behind its prefix;
the seam reads each ladder from its asset and refuses two that differ. A
slot passes only with both assets and the `vocab.txt` hash; there is no
single-asset form. `tools/encoder-models/build-all.sh --profile minilm-cross
--two-asset-export PREFIX --two-asset-record FILE` packs the pair through `manifest_tools.py pack-two-asset`. CORPUSKIT_SPEC § 12.2 has
the seam's length sort and its Neural Engine load policy. The Rust runtime reads the fp16 ONNX
export of `export-onnx.py --kind cross-encoder` (the same six shapes, one
graph per shape under `<model directory>/<artifact>/`, int32 `input_ids` and
`token_type_ids`, a float16 `attention_mask`, `logits` `[rows]` fp16;
CORPUSKIT_SPEC § 12.5a). It also reads the fp16 three-plane form that aimodel
hands, CEM-ms-marco-minilm-l6-onnx-fp16-hilo-even: one shape, `r1_l512`, with
`logits` `[1, 2]` whose column 0 is the classifier (CORPUSKIT_SPEC § 12.5a). The manifests `cross-encoder-models-apple.json`
and `-onnx.json` carry `kind: cross_encoder` and the profile fields; there is
no Linux manifest (ADR 0030). Artifacts
stay outside git and resolve through the model directory resolver's three
slots under `<configuration>/models/ms-marco-minilm-l6-cross-v1/`, with
`vocab.txt` hashed as the integrity sentinel.

## § 6: Error model (conceptual)

Degrade reasons (`CrossEncoderReport.reason` on `degraded`):

| Reason | Meaning |
|---|---|
| `capability_off` | the build carries no cross-encoder runtime |
| `profile_unknown` | the directive names a profile this build does not package |
| `model_unavailable` | no model directory, or the factory refused it (one log line names the detail); the lane is off |
| `temporarily_unavailable` | the model's files are present but its load failed, or a failed load's retry wait is running (§ 5.9); the lane is not off |
| `no_query_text` | the request carries no query text to pair spans with |
| `scorer_failed` | the scorer failed while scoring; the incoming order stands |
| `lane_unsupported` | the directive rides a lane other than unionBest (§ 5.7) |

Every degrade also appends `recall.cross_encoder_degraded` to
`degradedStages`. Factory failures use `EncoderError` (`modelUnavailable`,
`tokenizerMismatch`, `loadFailed`, `inferenceFailed`) in the same order as
the span encoder factory.

## § 7: Conformance requirements

- Both ports score the same `cross` column for the same pool and the
  `crossRerank` formula leads with the scored rows (I-7;
  `CrossEncoderStageDirectorTests.swift`, `cross_encoder_stage_tests.rs`).
- Both ports pin the reference pair ids for the lab fixture texts
  (`PairTokenizerTests.swift`, `onnx_encoder_tests/tokenizer.rs` `reference_pairs`) (I-6).
- With the packaged assets present, both native scorers reproduce the lab's
  reference logits (the fp16 Core AI asset within 0.1, ONNX Runtime within the
  shared vector's tolerance below) and
  an apply through the director reports `applied` with `coldLoad` on the first
  call only (`CrossEncoderStageDirectorTests+ScorerLifecycle.swift`, `cross_encoder_stage_tests.rs`).
- The shared reference vector
  (`SynapseKit/Tests/Fixtures/encoder/cross_encoder_reference_logits.json`):
  conversational pairs and one that truncates at 512 tokens, with their float32
  PyTorch logits. The fp16 Core AI seam (`PairScorerFactoryTests.swift`) and the
  fp16 ONNX Runtime seam (`onnx_encoder_tests.rs`) each reproduce every logit
  within the fixture's tolerance (0.05; measured 2026-10-11: 0.005 Core AI on
  the GPU, 0.022 Core AI on the Neural Engine, 0.022 ONNX Runtime through the
  Core ML provider) and rank each query's pairs as float32 does. On identical
  pairs the two ports' logits agree within that bound.
- Absent directive and bypass are byte-identical to no field; every degrade
  reason is reachable and carries the incoming order; `close` drops the slot.

## § 8: Out of scope

- Any activation policy: the stage consumes a directive, it never decides. Production activation is route 1 of the recall router (`GENIUSLOCUSKIT_SPEC.md § RECALL_ROUTER`): behind the `cross_encoder_routing` estate preference (absent = on), a question that reads as a conversation question (a quoted phrase, a speaker cue or a conversation reference) is given the degradable `.apply(reason: "route:cross_encoder_routing")` directive (the stage reranks when it can run and otherwise degrades with a reason, leaving the lane order standing). The fail-closed `.strictTranscript()` directive is set only by the `moot_memory_recall_transcript` operation; the router never applies it.
- The ARIA verb surface: no tool argument carries the directive yet, and the
  composer prints no line until one does.
- Distribution of the model asset (release asset, installers, app bundle):
  the packaging pipeline produces the artifacts; wiring them into the four
  distribution paths follows the Arctic precedent as its own item.
- Quality or tuning of the reranker.

## § 9: Open questions

- **The column depends on span selection, and span selection depends on the
  span encoder's floats.** § 5.4 ranks a candidate's stored span rows by their
  cosine against the query's span-encoder vector and scores the best `spans`.
  The two ports' span encoders run fp16 on different runtimes (Core AI; ONNX
  Runtime through Core ML), so the query vector differs in the last bits and
  near-tied spans can rank differently: the ports then score different spans
  and the max logit differs although each pair's logit agrees (measured
  2026-10-11 on locomo-f2 N=50: 912 scored candidates, 14 differing by more
  than 0.1 and at most 1.72, every one traced to a different selected span).
  I-7 holds for identical selections only. A ruling chooses between scoring
  every span of a head candidate, a selection that tolerates near-ties, or
  accepting the divergence.
