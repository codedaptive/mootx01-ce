---
status: proposed
question: Where does the artifact build's wall clock go inside span encoding, and which changes recover it without changing a single vector?
authors: MOOTx01 maintainers
date: 2026-10-13
relates_to:
  - docs/reference/CORPUSKIT_SPEC.md
  - docs/reference/CORPUSKIT_INTERFACE.md
  - docs/reference/GENIUSLOCUSKIT_SPEC.md
  - docs/reference/GENIUSLOCUSKIT_INTERFACE.md
supersedes: none
context:
  - Measured 2026-09-17/18 on the 1.1 benchmark artifact builds: the 80-unit LongMemEval set took 3 h 20 min for both ports at once, and the encode pass was almost all of it.
  - Read on 2026-09-18: the span duty encodes one drawer's spans per call, 64 drawers in a row; the Swift CoreML seam runs one prediction per text with a batch dimension of 1 and assembles inputs one scalar at a time; the Rust candle seam batches but runs on the CPU behind a mutex.
  - Ruled out (Bob, 2026-09-18): Rust on Metal. The Rust port ships to Linux; a Metal build is a configuration no user runs and its vectors would not match the CPU path's, so the benchmark's Rust column would measure neither the product nor the Swift port.
---

# ADR-028: Span encode throughput: feed the model in batches, change no vector

## Summary

The encoder is not the bottleneck; the way it is fed is. Six changes, in
landing order, each gated on the same proof: a unit estate encoded before and
after carries byte-identical span and corpus vectors. Nothing here changes
what a vector is, only how many the model sees per call and how the inputs
reach it.

## What this decides

### E1. Batch spans across drawers (both ports)

The span duty gathers every span of its drawer batch into one list, encodes
it through the encoder in `encoder_batch` chunks (64 spans on macOS, 16 on
iOS), and deals the vectors back to their drawers in order. Today's shape,
one call per drawer of three to five spans, becomes a few full calls per
batch. A drawer whose spans fail still fails alone: the duty keeps the
drawer boundary in the deal so a per-drawer error stamps that drawer and no
other.

### E2. Swift input assembly

The three `MLMultiArray` inputs are filled through their data pointers in
one pass, not one `NSNumber` per element. Same values, same shapes.

### E3. Swift padding to the chunk

Where the asset's sequence length is flexible, a chunk is padded to its
longest span, not the model maximum. The seam reads the constraint; a
fixed-length asset keeps the fixed pad. The pooled vector is unchanged
because the attention mask masks the pad either way. The CoreML asset is
fixed-length; E3 lands with the Core AI asset of E4.

Amended 2026-09-26. Padding to the chunk's own longest span made nearly
every batch a distinct `[64, L]` shape, and Core AI specialises a program
per shape and keeps every one. On the Neural Engine each shape is a
compile and the program pool is finite: on an M5 Max the 86th shape failed
program creation (appleneuralengine code 54), every batch after ran on one
CPU thread, and the retained programs took the Swift drain to 44 GB. Both
Core AI seams now pad onto a fixed ladder, `InferenceShape`: length to the
rung at or above the longest text (32, 64, 128, 256, 512), rows to the rung
at or above the count (1, 16, 64), the padded rows all pad and all mask 0
and dropped from the output. Fifteen shapes at most, fifteen compiles, then
none. The export's all-pad-row check is the guarantee that a padded row
leaves the real rows finite.

### E4. Swift batched prediction

One prediction with a real batch dimension. The asset is a Core AI
`.aimodel` exported from the same pinned Arctic snapshot through
`tools/encoder-models/export-coreai.py` (coreai-torch, float32): Int32
`input_ids` and `attention_mask` of shape `[B, L]` with B in 1...64 and L in
1...512, one output `pooled` of shape `[B, 384]`, the CLS token state of each
row. Pooling is baked into the export so a batch returns 384 floats per text,
not 512 x 384, and so the seam cannot pool a padded row wrongly.

The seam is a second inference class behind the same `SpanEncoder` protocol,
on the Core AI framework, macOS 27 and iOS 27 only. The CoreML asset and
`CoreMLSpanInference` stay as the floor for macOS 15 and iOS 18 and are
unchanged; the provider picks the Core AI asset when the manifest carries one
and the framework is present, else the CoreML asset. Two assets ship for the
one model id.

Two facts from the CoreML asset's qualification (Codex, relayed by Bob
2026-09-18) bind the export: the CoreML asset returns `[1, 512, 384]` token
states and the adapter applies CLS pooling, so the batched asset either
returns `[B, L, 384]` with per-item pooling in the seam or is exported
already pooled as `[B, 384]` (the export does the latter); and the baseline
stays float32, because an earlier FP16 conversion produced NaNs through
attention-mask overflow. That NaN case is a check inside the export: an
all-pad row in a batch must leave every real row finite.

Gate: the Core AI asset's vectors for the fixture sentences are compared to
the CoreML asset's. Bit identity across two runtimes is not expected; the
record carries the measured difference. Measured 2026-09-18 on the export
of that day (`CoreAISeamComparisonTests`, real assets, the same `vocab.txt`
and pinned snapshot): five texts from one token to 512, cosine 1.0 to
thirteen digits, max abs difference 7e-8 to 1.5e-7 on unit vectors; the
query prefix path the same. Encoding one 64-span chunk of 60-word spans,
median of three: CoreML floor 805 ms, Core AI seam 59 ms, 13.7x. The int8
span rows quantize from these vectors; a 1e-7 difference can move a value
across a rounding boundary in rare elements, so artifacts built through the
two seams are not byte-identical in principle. Whether that counts for the
benchmark is the ruling this number is taken to.

### E5. Rust CPU threads

The candle forward in the product binary runs on every core the host offers.
If the tensor backend is single-threaded in the build, the thread count is
set from the host at provider construction. No vector changes: the reduction
order inside a forward is fixed by the kernel, not by the thread count.

### E6. Pipelining (Swift)

Tokenising the next chunk while the current one predicts. Last, and only if
E1 and E4 leave the model measurably waiting on the CPU.

### Not decided here

The mutex around the Rust provider is held across a forward. Nothing embeds
concurrently inside the drain, so it costs nothing today; noted, not
changed.

## Affected code

| symbol | Swift | Rust | change |
|---|---|---|---|
| `SpanEncodeDuty.encodeBatch` / `encode_batch_with` | `Brain/SpanEncodeDuty.swift` | `brain/span_encode_duty.rs` | E1: gather spans across the pending drawers, encode once per chunk, deal back per drawer |
| `buildSpanInputs` / the per-drawer span builder | `Brain/SpanEncodeDuty.swift` | `brain/span_encode_duty.rs` | split into "span texts for a drawer" and "inputs from vectors" so the encode call sits between them |
| `ProviderSpanEncoder.encodeSpans` | `Encoder/SpanEncoder.swift` | `encoder/span_encoder.rs` | unchanged contract; it already chunks |
| `CoreMLSpanInference.pooledBatch` and its input builder | `Encoder/CoreMLSpanInference.swift` | | E2, E3, E4 |
| `CandleNLProvider` construction | | `rust-providers/src/candle_provider.rs` | E5 |
| `tools/encoder-models/export-coreai.py` (new) | | | E4: the Core AI export of `ArcticEmbedS`, dynamic batch and sequence, CLS pooled, float32, kept beside the CoreML asset |
| `CoreAISpanInference` (new) | `Encoder/CoreAISpanInference.swift` | | E3, E4: the batched seam on the Core AI framework, macOS 27 and iOS 27 |
| conformance fixture | `CorpusKitTests` | `rust-providers` tests | the before/after vector identity gate, both ports |

## Consequences

- Vectors are unchanged, so artifacts built before and after are the same
  artifacts; the benchmark needs no A/B for this record.
- The build's clock drops by whatever fraction the model spent idle between
  single-text calls. That fraction is measured on a unit estate before and
  after E1 and recorded in this record's changelog.

## Changelog

- 2026-09-18 v0.1: proposed, from the encode read of 2026-09-18.
- 2026-09-18 v0.2: E4 records the asset's output shape and pooling and the FP32 baseline with the FP16 NaN regression (Codex qualification data, via Bob).
- 2026-09-26 v0.6: E3 amended: the Core AI seams pad onto the `InferenceShape` ladder, not the chunk's longest span; the per-shape Neural Engine program pool ran out at the 86th shape on the MemBench build.
- 2026-09-18 v0.5: ADR-029 retires the CoreML seam and asset; E4's Core AI seam is the one Apple path, the measured agreement and clock above stand as the record of the retired floor.
- 2026-09-18 v0.4: E4 measured: the export lands, seams agree to float32 noise, 13.7x on a 64-span chunk; see E4's gate paragraph.
- 2026-09-18 v0.3: E4's asset is a Core AI export (dynamic batch and sequence, CLS pooled, float32) behind a second seam on macOS 27 and iOS 27; the CoreML asset stays the floor; E3 rides on it; the gate is a measured difference, not bit identity (Bob, pointing at the Core AI toolchains).
- 2026-10-13 v0.6.1: Changelog wording: process references removed. No contract change.
