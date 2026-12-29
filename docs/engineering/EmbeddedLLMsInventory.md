---
title: Embedded Models and Core Function Inventory
version: 2.0.3
status: active
date: 2026-12-10
description: Function-level inventory of deterministic techniques and embedded model providers, covering semantic encoding, fact qualification, fact extraction, recall compression, derived-signal computation, and provider coordination.
relates_to:
  - docs/decisions/ADR-032-derived-signals-at-the-unit-that-owns-them.md
  - docs/engineering/NativeLLMLingua.md
---

# Embedded Models and Core Function Inventory

This inventory covers implemented and proposed functions that use
deterministic techniques or embedded model inference. It records each
function's design, model identity, runtime characteristics, and
qualification status separately. A working implementation is not proof
of retrieval or extraction quality; a cost ladder entry is not an
implemented user preset.

Arctic and the MiniLM cross-encoder are accepted, small-footprint
allocations. Their selection is settled. The active model families
under qualification are GLiClass, NuExtract, and LLMLingua-2; no
larger or higher-precision tier within any of those families is
automatically a quality upgrade.

**Where each model runs on Apple devices.** Encoders run on the Neural
Engine and decoders on the GPU, leaving the GPU free for a local
language model beside MOOT. Arctic ships an fp16 Core AI package built
for the Neural Engine (fixed input shapes, 16-bit inputs, a finite
attention mask); a model that falls back to the GPU because the engine
is busy reports it. Neural Engine packages for the MiniLM cross-encoder
and LLMLingua-2 are being made and are not in the release yet.
NuExtract, where it is installed, runs on the GPU with 4-bit
weights and fp16 arithmetic at one fixed prefill shape. It is not in
the release.
The full table for every model and platform, with the status of each
cell, is [MODEL_ENGINE_TARGETS.md](MODEL_ENGINE_TARGETS.md).

ADR-035, a maintainer decision record, captures the agreed model/provider/device policy and proposes
transferring ADR-032 item 4 (learned lattice refinement) into it. Its shared GLiClass host for filing and fact
qualification is superseded (ADR 0002, the FDC classifier leaves FactExtractionKit): the lattice classifier is
LatticeLib's own model and shares no runtime, type or file with fact qualification.
ADR-032's other items remain its scoped-calculation plan.

## Reading the cost ladders

**Stored** means the computation leaves durable derived data.
**Retrieval** means work on a query or returned evidence. **Both**
means background-built data is used with additional query-time
computation. Background inference is runtime work, but is not
retrieval-time work.

RAM means peak working memory, including model state, activations,
batches, and working data. Model download size and estate index size
are separate costs. Relative cost descriptions are engineering
expectations, not device measurements. More RAM, parameters,
precision, or compute does not establish better accuracy; each preset
must earn that claim on the same evaluation.

## Core retrieval, facts and compression

| Function | Technique / model | Stored result or retrieval-time work | Status | Cost ladder | RAM | Speed | Accuracy / quality tradeoff |
|---|---|---|---|---|---|---|---|
| Lexical candidate retrieval | BM25 and deterministic indexing | **Both:** stored lexical index; query-time candidate scoring | Active | **Work budget:** narrower to broader candidate sets where supported; no model-weight ladder | Index/cache and candidate buffers; no LLM weights | Broader work can cost more query time | More candidates may improve coverage; does not ensure better ordering |
| Semantic span encoding and reranking | `Snowflake/snowflake-arctic-embed-s`; current selected encoder | **Both:** stored span vectors; query embedding and vector comparison at retrieval | Active; accepted allocation | **Settled:** retain Arctic. Batch size remains a throughput control, not a quality tier | Weights, activations and batch buffers; vector-index storage is separate | Background work is amortized across recalls; query encoding still costs inference | Measures semantic retrieval quality. Changing encoder identity requires compatible query vectors and rebuilding affected stored vectors |
| Cross-encoder candidate reranking | `cross-encoder/ms-marco-MiniLM-L-6-v2` | **Retrieval:** joint query/passage scoring; no durable content/index generated | Active; conversation routing defaults on when not disabled; requires installed assets | **Work budget:** bypass or score a bounded head; smaller to larger head/span counts within the current profile's limits. Other models are future candidates | Model plus pair-batch activations; fewer pairs need not reduce the resident weights | Adds latency; more scored pairs generally add work | May improve ordering or regress a domain. No Apple-FM substitute is wired into this stage |
| Fact qualification and template routing | GLiClass Instruct Edge v1.0 through FactExtractionKit's own runtime | **Stored/background:** qualifier dispositions and coverage route extraction templates; filtered-negative remains distinct from extractor-completed-empty | Implemented; qualification in progress | **Alternative pipelines:** extract every source, or qualify then selectively extract. Threshold/audit choices trade work for missed-fact risk; they are not certified user presets | Its own model and runtime; the lattice classifier is a separate model (ADR 0002) | Adds a pass; saves total time only if enough extraction is safely avoided | False negatives lose extraction opportunities. Current greeting false positives prevent claiming a useful filter |
| Grounded KGFact extraction | Non-Apple baseline: stock `numind/NuExtract-1.5-tiny` (revision `63e2e80c`, not fine-tuned), Swift CoreAI Q8 / Rust Candle-GGUF. Existing Apple alternative: `SystemLanguageModel.default` | **Stored:** accepted facts, exact evidence and source provenance; processing dispositions/checkpoints | Implemented; not released: the release archives and the required-model list carry no extractor | **Candidate model ladder:** none yet; no lab-trained extractor has been picked, so the stock baseline is the only rung. Quantization/precision is a separate axis. GLiClass is an optional preceding stage | Model, generation state and source/output bounds dominate; larger packages usually need more memory | Generation and grounding contribute to import debt; more capacity does not imply higher throughput | Measure grounded yield, correct empty results, rejections, truncation, negation and downstream question accuracy. Larger models are unproven upgrades |
| Grounded fact judging | Cross-encoder judges: J-v23 fp16 and J-v30 fp16 (provisional until it passes the non-English test) on Core AI; the Rust target is ONNX Runtime, and no Candle judge package ships; chunk-and-max rendering, one P(true) per claim | **Stored/background:** accept or refuse each extracted claim before it is written | Implemented in Swift; the Rust Candle code is implemented but has no package, so the Rust judge lane is off and reported until the lab's release candidate brings the ONNX forms. Off until the estate turns the judge stage on; the packages need their export receipt before they install | **Package ladder:** Low is J-v23 int8 (target; the J-v23 fp16 package stands in, provisionally), Medium J-v23 fp16, High J-v30 fp16. Rust has no judge package until the ONNX forms arrive | Model plus chunk-pair activations | One judge call per claim, more for a span longer than one chunk | Each package is to be checked against the lab's own reference, every case's P(true) within 0.01, by an integration test still to be written. A stand-in or provisional package carries that status |
| Fact lookup and enumeration | Structured KGFact search, filtering and source-state projection | **Retrieval over stored facts:** returns facts with currently visible provenance/status | APIs implemented; model yield not yet qualified | **Result/work budget**, not a model ladder; complete enumeration needs paging rather than a quality label on a truncated list | Query/index working set; no additional inference weights | Usually database work; larger result sets cost more | Completeness depends on extraction coverage, canonical predicates, query scope and access. The client interprets conflicting/history claims |
| Recall distillation / context compression | Current deterministic `intent-span-v23.2-attributed-prose`; optional LLMLingua-2-small (`microsoft/llmlingua-2-bert-base-multilingual-cased-meetingbank`) | **Retrieval:** transforms returned evidence; does not rewrite stored memories or create KGFacts | Both-port learned recall integrated; quality not yet qualified | **Technique choice:** deterministic baseline or optional trained token selector. Compression target and model precision are additional candidate controls | Baseline has no model weights; LLMLingua adds weights and inference buffers | Model adds local latency; fewer returned tokens may reduce downstream reader cost. Measure the net result | Compare answer accuracy at equal output-token budgets; preserve attribution, dates, negation, citations and history. Stronger compression is not higher quality |

## Derived signals (ADR-032)

The rows below are the ADR-032 derived signals. Their readers are off
or weight zero by default. Most rows add data structures and
calculations, not downloadable foundation-model weights.

| Function | Technique / model | Stored result or retrieval-time work | Status | Cost ladder | RAM | Speed | Accuracy / quality tradeoff |
|---|---|---|---|---|---|---|---|
| Wing-local semantic basis | LSA using the existing Jacobi SVD kernel; one basis per wing | **Both:** store wing basis and drawer vectors; project queries into each searched wing's basis | Built; off by default | **Scope/work scheduling**, not an established model tier: rebuild affected wings; optionally route before projection | Rebuild working set follows wing size; concurrent rebuilds consume more RAM | Avoids retraining the entire estate for local drift; no query-time training | More appropriate local vocabulary is a hypothesis to measure; scoped search must retain cross-wing coverage |
| Related-term query expansion | PPMI wing lexicon; stored top-32 neighbors per term | **Both:** update counts and rebuild stored lexicon; expand queries with top-k neighbors | Built; off by default | **Explicit reader budget:** off to a small k to a larger k within stored neighbors | Co-occurrence counts, cached lexicon and expanded-query working set | Background rebuilding plus extra query terms; more expansion can add work | Can recover vocabulary mismatches; excessive expansion can reduce precision |
| Topic-based routing and container labels | NMF model per room; 32-dimensional chest/room topic vectors | **Both:** background room model and container vectors; sparse query projection for routing | Built as data; routing presets not built | **Enablement/work scheduling:** reader off/on and room-by-room rebuilding. Topic-count/model tiers are not established | Room factorization working set; small container vectors; no downloaded LLM weights | Iterative background training; cheap relative query projection | Can improve topical routing; overly narrow routing may miss evidence |
| Lattice classification | Deterministic FDC plus optional GLiClass Edge scoring | **Stored:** FDC code at capture; background scorer stores code/confidence/alternates. Explicit reclassification applies a suggested code | Built; activated per estate | **Technique choice:** FDC baseline to learned scoring; larger checkpoint or deeper label sets are future qualification choices | Its own model and code in LatticeLib (`LatticeLibProviders`), run in the mootai child; shares no runtime with fact qualification (ADR 0002); admissions obey the common budget | FDC stays at capture; scoring is background debt, not an extra pass on every recall | Measure classification agreement/corrections. Model confidence is not established calibration; scorer does not automatically replace FDC |
| Container routing | Running vector sums and centroids for chests, rooms and wings, in each lane's own space | **Both:** store centroids/checkpoints; select containers before retrieval | Built as data; routing presets not built | **Search breadth:** routing off, or search fewer to more selected containers; not a larger-model ladder | Aggregate rows and routing buffers; narrowing can reduce subsequent working set | Incremental background maintenance may reduce query work | Fewer containers are faster but risk excluding relevant evidence; broader routing costs more |
| Compact random-indexing vectors | Existing RI; optional lower-precision float-lane profiles | **Both:** stored per-drawer vectors; dequantize/compare at retrieval | Built as optional profiles; not yet measured | **Representation candidates, low to high cost:** 512D int8 (512 B), 2048D int8 (2 KB), 2048D FP32 (8 KB), plus existing row metadata/scales. RI binary is a separate representation | Smaller stored vectors reduce index/cache footprint; these byte counts are not total process RAM | May reduce memory bandwidth; dequantization adds work. Measure net speed | Compare hit@10/MRR on fixed recall shapes. Higher dimension/precision is not automatically a better end-to-end score |

## Execution and reuse controls

| Function | Technique | Stored or retrieval-time work | Status and cost control |
|---|---|---|---|
| Reuse installed model sessions | ModelRuntimeKit package validation, lazy admission and reservations | Local runtime; not synced weights | Each model is admitted and reused on its own; fact qualification and filing are separate models (ADR 0002). Model admission and foreground priority controls are implemented. |
| Reuse another device's result | Declared derivation manifests and local acceptance | Sync accepted facts/classification artifacts and coordination records; receiving device needs no producer weights | Transport, visibility, deletion, and acceptance are implemented. Live CloudKit end-to-end verification remains open. Aggregate room/wing factors remain local. |
| Prefer a qualified worker | Registered profiles, stable ownership, auto/local/defer, bounded wait/takeover | Stored coordination and per-device decisions before expensive work | Registration and invocation controls are implemented. A larger model receives no better rank without qualification. |
| Respect local device resources | Runtime budget plus live Apple thermal/power/lifecycle input; matching Rust injected policy | Local admission at each provider invocation | Mobile batches require foreground/external power; explicit foreground single-source work is bounded. iOS hardware qualification and GUI presets remain open. |

## Other existing model uses

These remain visible so the inventory does not confuse the portable
core with the Apple application's additional capabilities. New core
work establishes the non-Apple function first; Apple-FM equivalence is
a later qualification pass.

| Function | Technique / model | Stored result or retrieval-time work | Status | Cost ladder | RAM | Speed | Accuracy / quality tradeoff |
|---|---|---|---|---|---|---|---|
| Memory subject generation | Deterministic seed/consolidation subjects; Apple-FM `MiniLLMSubjectProducer` | **Stored:** generated subject and pipeline provenance | Apple host enables the rider when available unless disabled; no equivalent non-Apple model established | **Technique choice:** deterministic baseline or model generation; portable model ladder unresolved | Apple-managed inference cost; no app-shipped weights | Background generation adds work | Short subjects must preserve the claim; existing filing-AI subjects are not overwritten |
| In-app assistant and assistance tools | Apple FM `SystemLanguageModel.default`; assistant plus summarize, proposed fact extraction, room/tag suggestions, morning brief, compare and handoff workers | **On demand:** generated replies/suggestions. Worker suggestions are not persisted automatically; assistant capture is a separate authorized action | Wired in Apple app; not proof that a separate benchmark reader met its accuracy bar | **Provider/quality ladder not yet qualified**; future portable alternative must meet each function's contract | Runtime model/session cost; zero added app model-weight download | Foreground response generation | Evaluate grounding and completeness per task. UI fact suggestions are distinct from persistent KGFact extraction |
| Word-class tagging and entity enrichment | Deterministic tables/HMM; Apple NaturalLanguage tagging where selected/available | **Capture/background derivation** used by classification/enrichment; separate from generative KGFact extraction | Active | **No new LLM ladder**; engine choices have their own portability contract | Tables/tagger working set; separate from the large model-payload budget | Bounded linguistic processing | Measure tagging/entity quality; Apple NaturalLanguage is not Apple Foundation Models |

## Model size tiers

The following describes planned tiers for qualification, not
implemented user presets. Core AI is the intended Apple runtime; a
new model architecture can require a new export and adapter without
requiring a different runtime framework. Small/Medium/Large are Moot
feature tiers, not publisher model names. Small may qualify only in
English; Medium and Large must qualify on a declared multilingual
language set. Large adds model capacity, not an automatic accuracy
guarantee. These constraints apply to the three ladders; they do not
reopen Arctic/MiniLM.

| Function | Stored result or retrieval-time work | Small: compact, English permitted | Medium: multilingual | Large: multilingual, greater capacity |
|---|---|---|---|---|
| Semantic encoding | Stored span vectors plus query-time embedding | Arctic embed-s, fixed allocation | Same Arctic allocation | Same Arctic allocation |
| Cross-encoder reranking | Retrieval-time candidate scoring | MiniLM-L6, fixed allocation | Same MiniLM allocation | Same MiniLM allocation |
| Classification: KGFact qualification, and separately FDC refinement (ADR 0002) | Background qualification/routing; stored lattice scores | GLiClass Instruct Edge v1, 32.7M; native package about 136 MB | GLiClass Multilang Edge, 143M, target INT8; about 143 MB raw weight arithmetic | GLiClass Multilang Mini, 284M, target INT8; about 284 MB raw weight arithmetic |
| Grounded fact extraction | Stored KGFacts with exact evidence and provenance | NuExtract 1.5 Tiny, 0.5B, 4-bit-aware native package about 474 MB (Q8 683 MB superseded) | — | — |
| Fact judging | Stored accept or refuse per extracted claim | J-v23 int8 (judge ladder Low; target; J-v23 fp16 stands in, provisionally) | J-v23 fp16 (judge ladder Medium), Core AI; Rust ONNX Runtime target | J-v30 fp16 (judge ladder High), Core AI, provisional; Rust ONNX Runtime target |
| Recall distillation / shared text compression | Retrieval-time evidence transformation; pre-encoding reuse remains a separate proposal | Existing deterministic distiller; no added model weights | LLMLingua-2-small, multilingual BERT, 177M; fp16 Neural Engine package 338 MB | LLMLingua-2-large, XLM-RoBERTa, 559M; fp16 Neural Engine package 1.1 GB |

The size entries identify their evidence type: native package,
published GGUF file, or raw INT8 arithmetic. They are not directly
comparable installed-package totals or RAM measurements.

For compression, Small is the useful deterministic implementation; no additional neural checkpoint is needed at that tier. Features may mix tiers, such as Medium classification with Small extraction, within the global allowance.

NuMind's NuTopic/NuTopic-multilingual are parked pending evaluation.
Their published interface supplies embeddings; meeting the shared
classification contract requires an evaluated scoring layer or trained
head and proof on both FDC and fact qualification.
NuSentiment/NuToxicity are separate specialized weight sets, not
additional capabilities automatically obtained with NuTopic.

### Common feature contracts across sizes

These are planned logical contracts, not new API declarations or
claims that every provider already conforms. Each function keeps its
own contract across sizes; classification, extraction, and compression
do not share one schema.

| Function | Common input | Common output and invariant |
|---|---|---|
| Classification | Source text/reference, canonical label IDs/descriptions, task recipe and selection mode | Label IDs, model scores, selected/abstained decisions and processed coverage. Thresholds are versioned per provider/task/language; raw scores are not assumed comparable across models |
| Fact extraction | Source text/reference plus canonical requested fact shapes | Normalized facts with the same predicate IDs, exact source evidence and provenance. Valid empty, rejected, partial, unsupported and failed processing remain distinguishable |
| Compression | Attributed source blocks, output-token budget and protected evidence/metadata | Source-linked retained text and an explicit compression/coverage outcome. Required content is preserved or the provider reports fallback/over-budget status; it does not rewrite the stored source |

Adapters own tokenization, model-specific prompts/templates, output
parsing and validation, chunking, and engine state. A size change must
not make clients learn model-family-specific template dialects. All
tiers support the declared common fact/label set; extra model
capabilities require explicit capability negotiation. Unsupported
languages, limits, and incomplete processing cannot masquerade as
successful "nothing found." Record model/recipe versions; preserve
source-state projection and grounding behavior across tiers.

Precision is an additional axis for every learned tier: qualify
reference numerics, then lower-precision assets on the actual backend.
A GGUF Q4, MLX four-bit package, and Core AI compressed export do not
imply identical file size, execution memory, or accuracy. The selected
package must carry its tokenizer, input renderer, output normalization,
shape limits, and host requirements.

Prefer multilingual capability at suitable quality and resource cost.
LLMLingua-2
uses multilingual encoders, with published Chinese generalization
evidence, but compression quality still needs language-specific checks.
Keep canonical fact/category IDs stable and retain evidence in its
original language. Track classification, extraction, compression, and
cross-language retrieval separately; a multilingual model does not
establish end-to-end Moot support. Arctic/MiniLM remain settled.

## Possible additional uses

These are research candidates; they are not part of the current
implementation scope.

| Function | Technique / model | Stored result or retrieval-time work | Status | Cost ladder | RAM | Speed | Accuracy / quality tradeoff |
|---|---|---|---|---|---|---|---|
| Text selection before vectorization | Reuse the selected LLMLingua-2 compressor before Arctic encoding | **Stored derivation:** alternative vectors from compressed source text; preserve original source. Centroids then aggregate member vectors | Research proposal | Same compression weights; separate input recipe and derivation version. No additional model package if shared | Additional inference buffers and scheduling; changed vectors add index storage if retained alongside baseline | Adds compression work; shorter encoder input may offset some cost. Measure both stages | Could improve focus or lose rare entities, dates and negation. Requires retrieval/routing comparison and rebuilding affected aggregates on adoption |
| Future text security screening | GLiClass safety recipe as a reuse candidate; SecurityLingua intent compressor plus downstream decision stage as a separate comparison | **Capture/import candidate:** possible screening annotation or routing decision; storage policy unresolved | Future separate feature; no integration or qualification | GLiClass may reuse existing weights. Published SecurityLingua is a separate 559M checkpoint, about 2.235 GB FP32; INT8 size/quality unqualified | Separate SecurityLingua weights and downstream decision resources if selected | Additional pass and target-LLM processing for the reference SecurityLingua pipeline | SecurityLingua compresses toward intent, not general recall evidence. Test stored prompt injection and benign quotations; do not assume a standalone storage gate or general distiller |

## Proposed weight budgets by role

These are engineering budget proposals for the selected families, not
measured RAM limits or claims that a preset is ready to ship. Count
the **installed model package**: weights, required tokenizer/processor
data, and exported graph assets. Use decimal MB/GB. Record compressed
download bytes and runtime/compiler cache storage separately; neither
can substitute for the installed-package count. Arctic and MiniLM
retain their accepted allocations, outside this new budget.

| Role | Small package ceiling | Medium package ceiling | Large package ceiling | What justifies the allocation |
|---|---|---:|---:|---|
| Classification: fact qualification/template routing and, as its own model, FDC refinement (ADR 0002) | **150 MB** | **250 MB total** | **500 MB total** | Choose by quality and execution cost per role and language. Fact qualification must preserve coverage and save extraction work; FDC refinement must improve category suggestions. Each role/language needs quality evidence |
| Grounded KGFact extraction | **700 MB**; current Tiny package is about 683 MB | **1.25 GB** | **3.25 GB** | Persisted facts serve repeated lookup, enumeration and downstream questions. Added capacity must improve grounded yield or question quality enough to justify import time and memory |
| Shared text compression, initially recall distillation | **0 MB** for the deterministic baseline | **250 MB** | **650 MB** | Recall has a deterministic baseline: compare evidence retention and total latency/cost at equal output budgets. Pre-vectorization reuse could share the weights but must separately improve retrieval or routing enough to justify its additional inference |

The all-Small proposed ceiling is **850 MB of new model packages**:
150 MB classifier + 700 MB extractor + zero learned-compressor weights.
The **all-Medium combined ceiling is 1.75 GB of new model packages**:
250 MB classifier + 1.25 GB extractor + 250 MB optional compressor.
With the deterministic compressor it is 1.50 GB. An Edge preset capped
at 150 MB instead would make those figures 1.65 GB and 1.40 GB
respectively. Add the already accepted Arctic/MiniLM allocations
separately; these sums do not reopen their sizing.

The all-Large ceilings sum to **4.40 GB of new model packages** if all
three upgrades are chosen. That is an optional installed-package
envelope, not a recommendation to download every tier or keep every
model resident. Prefer one selected asset per family; keep a separate
smaller asset only if a measured foreground/background use case
justifies both, and count both against the total. Fact qualification
and FDC refinement are separate models (ADR 0002), each counted on its
own.

Specific model budget placements:

- **GLiClass:** current Edge fits the compact target. Base at eight-bit
  has roughly 187 MB of raw weights and could fit the 250 MB
  shared-role ceiling; Large at roughly 439 MB could fit the 500 MB
  opt-in ceiling. Export overhead, tokenizer size, and quality remain
  unmeasured. The published FP32 Base/Large files exceed these ceilings
  and serve as reference assets, not shipping tiers. Multilang Edge is
  a different 143M model, about 286 MB in published BF16 weights; raw
  INT8 could fit 250 MB after conversion. Multilang Mini is 284M, about
  568 MB BF16; raw INT8 exceeds 250 MB, so it belongs under the 500 MB
  opt-in ceiling. These are candidates, not completed Core AI
  conversions or platform qualifications.
- **NuExtract:** Tiny fits within the compact ceiling.
- **LLMLingua:** Small's roughly 177 MB raw eight-bit estimate leaves
  room under 250 MB; Large's roughly 559 MB estimate could fit 650 MB.
  Both need native conversion and quality tests. Their published FP32
  files are reference assets, not packages within these proposed
  shipping budgets.

These placements use the measured/published figures and pinned sources.
A model that misses its package budget is not made eligible by calling
it a newer version. Above-ceiling experiments can inform a later budget
revision; they are not automatically exposed as user presets. Larger
tier names indicate permitted resource use until accuracy improvements
are measured.

The extraction budget covers text-memory extraction. Do not silently
add vision projectors or OCR models; any required vision assets count
inside the package, and an optional document-image capability needs
its own explicit allocation. Compare **NuExtract alone** with
**GLiClass plus NuExtract**: if qualification adds no net benefit, omit
that extra pass from extraction. The FDC refinement model is a separate
model (ADR 0002), so it never pays for fact filtering.

Platform and execution eligibility are separate. Start iOS
qualification with the preferred compact assets; a larger-machine
ceiling is not iOS permission. Even the standard weight budget is not
an iOS memory guarantee. Each preset must pass peak-memory,
sustained-throughput, and quality checks under the global Moot RAM
allowance, including competition with foreground recall and other local
AI.

## Payload accounting

These are disk/download figures, not peak RAM. Do not count GLiClass
twice if one qualified asset serves both classification jobs; two
separate hosts still may load separate copies into memory.

| Asset | Payload evidence | Meaning |
|---|---|---|
| Current GLiClass Edge v1 Float32 asset + tokenizer | **136,095,413 B (136 MB)** | Measured native asset; ADR's proposed Edge v3 is not this measured checkpoint |
| Current NuExtract 1.5 Tiny Q8 asset + tokenizer | **683,129,526 B (683 MB)** | Measured native extractor asset; superseded by the 4-bit-aware package (about 474 MB), which carries an export receipt with its fixed prefill shape and measured peak memory (Core AI about 1.9 GB, Candle about 3.7 GB on the first 4-bit-aware export) |
| Current native fact-filter pair | **819,224,939 B (819 MB / 781.3 MiB)** | Sum of the preceding two rows; excludes caches and export/source assets |
| Arctic / MiniLM cross-encoder | **About 65 MB / 46 MB**, respectively | fp16 Core AI Neural Engine assets (fifteen fixed shapes each); the earlier float32 assets were about 134 MB / 91 MB |
| LLMLingua-2 small / large | **338 MB / 1.1 GB** fp16 Core AI packages, plus tokenizer files | Neural Engine packages: the token-id lookup and the encoder both run on it, the ids split on the host into Float16 digits; keep decisions agree with the float32 model on 99.95% / 99.90% of tokens. The published Microsoft FP32 files are about 709 MB for small |
| Apple FM | **No model weights added to the app download** | OS-managed model; memory and inference costs still apply |
| LSA / PPMI / NMF / centroids / RI | **No new pretrained LLM package** | Estate-dependent index, basis, count and checkpoint storage; rebuilding consumes working memory |

The roughly **1.04 GB** full-stack planning allowance covers the fact
pair plus both retrieval models, not a measured iOS app package. Adding
LLMLingua's published FP32 package would bring that allowance to
roughly **1.75 GB**, before application code, estate data, and runtime
caches. A native quantized compressor must be measured before replacing
that allowance.

## Preset and lifecycle policy

The user chooses a feature and a few measured resource/quality
presets. Model identities and quantization belong in advanced details.
A global Moot memory allowance limits the combined workload; per-feature
settings must not each assume they own all available RAM. Foreground
recall takes priority over background duties. Installed availability
does not require permanent residency.

Expose only presets qualified for the device/platform. The current
native GLiClass/Tiny implementation is macOS-only; its payload size is
not iOS execution proof. Unsupported mobile choices should be omitted.

Compatible weights can be replaced behind a stable provider contract.
A new architecture can require a new adapter/conversion. Version
weights, tokenizer, labels, templates, and recipe independently enough
to explain the stored output. An encoder change requires rebuilding
affected vectors; an extraction or classification change may reopen
separately reported background debt. Do not silently turn a model
upgrade into an unlimited import/reprocessing job.

For each proposed preset, record peak RAM, cold/warm latency,
throughput/import completion time, payload bytes, index bytes, and
task quality. Use LME-s, LoCoMo, ConvoMem, MemBench, and LongMemEval
as appropriate, including enumeration, negation, attribution, temporal
changes and superseded-source evidence. Preserve the published baseline
and compare each new reader as its own arm.

ADR-032's implementation order remains RI precision measurement; wing
LSA with centroids; PPMI with room NMF; lattice scoring. Its
no-schema-change, no-derived-row-sync, sensitivity-cohort, and
deletion rules govern its signals. The recommended ADR-035
split would move item 4 and define specific portable-result exceptions
while retaining local recomputation of ADR-032's aggregate artifacts.

## Coordinating providers across synced devices

The intended policy is database-wide coordination of background
providers. Partner devices work on their synced copies of the same
estate. A phone sees which providers are registered on its partners,
defers its own equivalent duty to the preferred worker, and receives
the results through iCloud. It need not invoke the partner through a
live inference request. Suppressing local work while awaiting that
producer is a scheduling decision, separate from declaring the source
fully processed.

Higher quality tiers are assumed to have earned their ordering through
the feature's evaluation. The scheduler uses that qualified order and
the user's preferences. More parameters alone do not establish the
order.

| Providers registered for the same estate and function | Default coordination | User control |
|---|---|---|
| Phone has the better qualified provider | Prefer the phone for that quality level if its resource policy permits; a weaker desktop provider is not a quality substitute | Choose a cheaper tier or defer until an eligible worker is available |
| Only an iPhone or iPad has an eligible provider | Run locally within the device's normal background/resource policy | Local timing and resource preferences |
| Preferred partner is temporarily inactive | Leave work deferred for the configured wait period; keep outstanding work visible | Wait for that partner or allow local takeover; do not force a model download |

**Auto** should prefer the best eligible provider, then use resource
suitability to choose among equivalent providers: desktop/server before
mobile for heavy background work. **Do the work here** and **defer to
another device** are explicit overrides. A registration must advertise
function, qualified tier, recipe, covered scope, and recent
availability, so the phone knows what duty to suppress. Provider
identity, selected producer, and completion state must be visible
through the shared coordination data; local observations alone cannot
coordinate partners. Once compatible work is complete, another device
does not repeat it merely because it has its own model. This is a
proposed policy, not implemented behavior. Local model/RAM limits do
not cap received quality: a Small-only phone may defer to a qualified
Large partner without installing a Large provider itself.

### Which results support shared background work

A device can read accepted facts, labels, and text without installing
the model that produced them. Separate the feature's execution
preference from its result reader. A phone may consume a Large
extractor's output while having no local extractor.

| Function / output | Usable without the producing model? | Work remaining on the receiving device |
|---|---|---|
| NuExtract / Apple-FM accepted KGFacts | **Yes:** canonical facts and grounded evidence are data, independent of extractor weights | Apply source visibility, revision, deletion and supersession rules; query/filter/enumerate facts. Natural-language question interpretation is a separate capability |
| GLiClass qualification, template selection and FDC suggestions | **Yes, if persisted under a versioned result contract:** labels and decisions need no classifier to read | Match source revision, label catalog, recipe and coverage. Suggestions remain suggestions; accepted FDC changes follow their own authority. Current qualifier diagnostics are not yet this durable contract |
| Extraction completion / valid empty receipts | **Yes, if replicated explicitly:** a matching completed receipt can suppress duplicate processing | Distinguish complete-empty from filtered-negative, rejected, partial, failed and pending. New source or recipe versions can create new debt; an empty fact list alone proves nothing |
| Arctic span vectors | **Partly:** saved vectors can be indexed and compared without re-encoding the source | A new text question still needs a compatible query encoder, locally or remotely. Same dimension is insufficient; encoder/preparation identity must match. Retaining small Arctic locally supports offline semantic queries |
| MiniLM cross-encoder scores / ordering | **For the particular question and candidate set only** | New queries or candidates require inference again, a remote reranking response, or an allowed local fallback. No universal saved ordering substitutes for reranking |
| LLMLingua recall output | **For the supplied evidence, budget and recipe:** returned text needs no compressor to consume | New recall packets need compression again or deterministic fallback. LLMLingua-2 is question-agnostic; reusable per-source compression is possible, but is a separate caching/preprocessing design, not proof one packet fits every future query |
| Saved subjects, summaries or normalized document text | **Yes, when materialized and authorized:** text needs no generating model | Retain source links and versioning; stale or lossy summaries cannot replace the source for every task. Ad hoc assistant responses are not automatically persisted |
| ADR-032 bases, lexicons, topic models, centroids and scorer rows | **Technically conditional; currently excluded from sync by the ADR** | Readers need the appropriate compact basis/lexicon/projection state and compatible vector space. Aggregate membership and sensitivity cohort must match the receiving scope; query-time projection/scoring remains |

The estate manifest declares `kg_facts` with append-only conflict
policy, and the iOS embedded sync path uses that manifest. This is
static wiring, not an end-to-end validation of remote extraction,
receipts, stale-result handling, or deletion propagation. The default
manifest does not declare vectors or classifier receipts. ADR-032's new
derived signals explicitly remain local; supporting selected remote
artifacts requires a separate sync-contract decision, including cohort
rules.

This deferral policy primarily covers shared background work:
extraction, qualification, classification, and saved encoding. MiniLM
reranking and recall compression are performed for a current request,
so a partner's registration does not by itself remove that local
query-time need. Existing results remain usable while background
production is deferred. Shared artifacts consume storage and query RAM,
even without weights.

## Evidence and boundaries

- [Current recall distiller](../../packages/kits/AriaMcpKit/Sources/AriaMCP/RecallDistillation.swift) and [converter identities](../../packages/libs/ContextDistillLib/Sources/ContextDistillLib/ContextDistillConverter.swift).
- [Arctic seed](../../packages/kits/CorpusKit/Sources/CorpusKitProviders/EncoderModelSeed.swift), [cross-encoder profile](../../packages/kits/CorpusKit/Sources/CorpusKit/Encoder/CrossEncoderProfile.swift), and [conversation routing](../../packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/RecallDirector/).
- [Fact-provider selection](../../apps/mootx01/Sources/MootFactExtractorActivation/FactExtractorBuilder.swift), Apple assistant and workers (Mootx01 app), and [subject rider switch](../../packages/kits/AriaMcpKit/Sources/AriaMCP/ToolProjection.swift).
- [Microsoft LLMLingua documentation](https://github.com/microsoft/LLMLingua/blob/main/DOCUMENT.md), [LLMLingua-2 paper](https://arxiv.org/abs/2403.12968), and [small-model published files](https://huggingface.co/microsoft/llmlingua-2-bert-base-multilingual-cased-meetingbank/tree/main).
- [Apple Foundation Models and app-size behavior](https://developer.apple.com/videos/play/wwdc2025/286/).

Arctic is the selected learned semantic span/query encoder, not Moot's
only vector-producing technique. Apple NaturalLanguage embedding
providers remain behind a default-off build trait and are distinct from
Apple FM. The GoldMiner/adornment models are retired and excluded from
the active allocation.
