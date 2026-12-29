---
title: Model Engine Targets
version: 0.8.1
status: active
date: 2026-12-14
description: Which runtime, chip and number format every embedded model uses on each platform, with the status of each cell (shipped, measured, target).
relates_to:
  - docs/engineering/EmbeddedLLMsInventory.md
  - docs/engineering/NativeLLMLingua.md
  - docs/engineering/ENCODER_MODEL_PACKAGING.md
---

# Model Engine Targets

One table answers where each embedded model runs. Rows are models, columns are
platforms; each cell names the runtime, the chip, the weight and arithmetic
format, and its status.

## The pattern

- **Encoders on the low-power accelerator, decoders on the GPU.** On Apple
  devices the encoders run on the Neural Engine so the GPU stays free for a
  local language model beside MOOT; on PCs the encoders target the NPU.
- **fp16 arithmetic everywhere**, with float32 kept only where a value can
  overflow fp16 (normalization, the residual sum, attention scores and softmax
  where a model needs it). Weights are stored at the lowest width the model
  stays exact or measured-accurate at (2-bit ternary, 4-bit-aware, fp16).
- **One runtime per platform:** Core AI on Apple devices, ONNX Runtime on
  Windows and Linux. Moot has no candle (ADR 0030). A Rust model whose ONNX
  path is not yet proven still runs on candle and is marked **Leaving** in the
  table; it leaves in the change that proves its ONNX twin against the source
  model's lab reference. No setting chooses candle, and a missing runtime
  turns that model's lane off and reports it.
- **The Rust build benchmarks on the Mac with the PC files.** ONNX Runtime's
  Core ML provider runs the fixed-shape fp16 encoders and finders on the Mac's
  Neural Engine (measured: the Arctic span encoder fully on the engine, 94 ms
  per 64 x 128 batch against Core AI's 82 ms, cosine at least 0.99994 against
  float32). So the Rust build is measured on Mac hardware through the same ONNX
  files the PCs ship. The ONNX form is one
  fixed-shape graph per padded size, all sharing one external weights file (a
  single flexible-shape graph splits into 27 Core ML partitions and runs mostly
  on the CPU). The Core ML provider options are `ModelFormat=MLProgram`,
  `MLComputeUnits=CPUAndNeuralEngine`, `RequireStaticInputShapes=1` and a
  `ModelCacheDirectory`; with all compute units allowed, Core ML places the
  graphs on the GPU instead (measured: 16 x 128 Arctic batch, 49 ms on the
  engine, 56 ms on the GPU).
- **Fixed input shapes.** Every engine program runs at fixed shapes, so the
  runtime never compiles a new program per input length.
- **Fallback is reported, never silent.** A model that lands on another chip
  because its target is busy says so in its load line and status; a missing
  runtime is reported as the lane being off, not replaced by another runtime.

## The table

Status: **implemented** (in the product code of that port), **measured** (built
and checked on hardware, not yet in the product code), **target** (decided, not
yet built or not yet proven on that hardware).

| Model | Mac and iPhone (Swift) | Windows (Rust) | Linux (Rust) |
|---|---|---|---|
| Arctic span encoder | Core AI, Neural Engine, fp16, Int16 ids, 6 fixed shapes; reported GPU fallback. **Measured** | ONNX Runtime, NPU (QNN on Snapdragon, OpenVINO on Intel, DirectML otherwise), fp16 fixed shapes; CPU fallback. **Target** (Neural Engine through ONNX Runtime's Core ML provider measured on Mac) | ONNX Runtime, GPU where present (CUDA, OpenVINO, MIGraphX), else CPU. **Target** |
| MiniLM cross-encoder | Core AI, Neural Engine, fp16, 6 fixed shapes. **Measured** | ONNX Runtime, NPU; CPU fallback. **Target** | ONNX Runtime, GPU or CPU. **Target** |
| Arctic finders (fact, factoid) | Core AI, Neural Engine, fp16, Int16 ids, one output padded to 32 columns. **Measured** | ONNX Runtime, CPU, fp16, base-64 digit ids, one length (512). **Implemented** (ADR 0036): FAS-v4, FAL-v8 and FAW-v3 match their packages' references within 0.01 live on the CPU, measured on the Mac with the PC files. NPU **target** | ONNX Runtime, CPU. **Implemented** (ADR 0036), as Windows; GPU **target** |
| GLiClass finder | Core AI, Neural Engine, fp16; the id and segment lookup in its own entry point off the engine (vocabulary above 32,767). **Measured** | ONNX Runtime, CPU, fp16, base-64 digit ids, one length. **Implemented** (ADR 0036): FGE-v1 and FGB-v5 match their packages' references within 0.01 live on the CPU, measured on the Mac with the PC files; FGW-v1 loads with its receipt's gap reported (ADR 0037). NPU **target** | ONNX Runtime, CPU. **Implemented** (ADR 0036), as Windows; GPU **target** |
| FDC lattice classifier (LatticeLib) | Core AI, Neural Engine preferred, GLiClass Instruct Edge v1 (FGZ), fp16, Float16 hi/lo ids, 14 labels, 1,024 tokens (LATTICELIB_SPEC § 11). **Implemented** (ADR 0033): the product builds this form, and it matches the lab's reference live on the Neural Engine and the GPU | ONNX Runtime, FGZ, fp16 base-64 digit ids, CPU. **Implemented** (ADR 0033): the product builds this form, and it matches the lab's reference live on the CPU, measured on the Mac with the PC file | ONNX Runtime, FGZ, CPU. **Implemented** (ADR 0033), as Windows |
| LLMLingua-2 | Core AI, Neural Engine, fp16; the id lookup off the engine; keep-logit output. **Measured** (W8/A16 GPU package **implemented**) | ONNX Runtime, dynamic INT8. **Implemented**; NPU **target** | ONNX Runtime, dynamic INT8. **Implemented** |
| NuExtract-tiny extractor | Core AI, GPU, 4-bit-aware weights, fp16 arithmetic, one fixed prefill shape, export receipt with measured peak. **Measured** | Candle (GGUF), CPU. **Leaving** (ADR 0030). ONNX Runtime, GPU (DirectML); CPU fallback. fp16 graph **measured** correct; 4-bit form **target** | Candle (GGUF), CPU. **Leaving** (ADR 0030). ONNX Runtime, GPU (CUDA etc.) or CPU; same as Windows |
| Bonsai judge and oracle | **Retired** (ADR 0033): no Core AI Bonsai path ships, and its code is removed; the Swift port's judges are the cross-encoder judges | **Retired** (ADR 0033): the candle path is removed with no ONNX port; the Rust port's judges are J-v23 and J-v24 on ONNX Runtime | **Retired** (ADR 0033), as Windows |
| Cross-encoder judge, Low (J-v23 int8) | Core AI, Neural Engine, int8. **Target**: the package is not published (a sporadic parity fault). The J-v23 fp16 package stands in, provisionally | ONNX Runtime, NPU, int8; CPU fallback. **Target**: not built; no Candle package ships, so until the lab's release candidate brings the ONNX form the Rust judge lane is off and reported | ONNX Runtime, GPU or CPU, int8. **Target**: as Windows |
| Cross-encoder judge, Medium (J-v23 fp16) | Core AI, Neural Engine, fp16; chunk-and-max rendering (`cross-encoder-nli-chunkmax-v1`). **Implemented**; real-package parity not yet run | ONNX Runtime, NPU, fp16; CPU fallback. **Target**: the lab's release candidate brings the fp16 ONNX form. The Rust judge has no Candle path and refuses a Candle package | ONNX Runtime, GPU or CPU, fp16. **Target**: as Windows |
| Cross-encoder judge, High (J-v30 fp16; provisional until it passes the non-English test) | Core AI, Neural Engine, fp16, the same rendering. **Implemented**; real-package parity not yet run | ONNX Runtime, NPU, fp16; CPU fallback. **Target**: none is built until J-v30 passes the non-English test | ONNX Runtime, GPU or CPU, fp16. **Target**: as Windows |

## What each cell rests on

- **Encoders and finders (Mac).** fp16 with 16-bit or split inputs and a finite
  attention mask (-1e4; fp16 tops out at 65,504, and an infinite mask turns a
  padded row into NaN). Decisions match the float32 models at the chosen
  thresholds; the Arctic span encoder's search results were checked against
  stored float32 vectors on 100 LongMemEval questions: recall@10 identical,
  98.6% of top-10 lists identical. Placement proven by stack samples.
- **LLMLingua-2 (Mac).** See [NativeLLMLingua.md](NativeLLMLingua.md): keep
  decisions agree with float32 on 99.95% (BERT) and 99.90% (XLM-R) of tokens.
- **NuExtract-tiny (PC).** The fp16 ONNX graph matches PyTorch on every provider
  tested (CPU 20/20; Core ML GPU 20/20). The 4-bit form must be written from the
  4-bit-aware weights directly: ONNX Runtime's own 4-bit quantizer re-rounds
  them (outputs differ on 19 of 20 prompts), and its 4-bit matrix operator has
  no Core ML kernel, so Mac testing of that form runs on the CPU.
- **Encoders on the Mac through ONNX Runtime (the Rust build).** Every encoder
  graph ran on the Neural Engine through the Core ML provider: Arctic 1 x 32
  1.65 ms, 64 x 128 227 ms; MiniLM 16 x 128 25 ms; LLMLingua-2 BERT 46 ms and
  XLM-R 132 ms per 512-token window (Core AI: 36 and 75 ms). Agreement with
  float32 on every shape: Arctic cosine 0.999999, MiniLM same order, LLMLingua
  keep decisions 100%.
- **Bonsai (Mac).** Retired (ADR 0033): no Core AI Bonsai path ships, and its
  code is removed.
- **Bonsai (PC).** Retired (ADR 0033): no ONNX form is built, and the candle
  path is removed.
- **Cross-encoder judges.** FactExtractionKit's `cross-encoder-judge-v1` runs
  J-v23 fp16 and J-v30 fp16 on Core AI in the Swift port, where J-v23 fp16
  also stands in for the Low package. The Rust port runs it on ONNX Runtime
  only, as for every Rust model: it has no Candle judge code and refuses a
  package for the `candle` runtime by name. The ONNX packages that ship are
  listed in FACTEXTRACTIONKIT_SPEC § Measured-peak receipts beside a model
  asset; a form not yet handed waits for the lab's release candidate.
  Each package is to be checked against the lab's own reference, every
  case's P(true) within 0.01, by an opt-in integration test that is still to
  be written, so **Implemented** here means compiled and unit-tested, not yet
  run on a real package. The packages need
  their export receipt before the product installs them. A Low int8 package
  replaces the fp16 stand-in once one passes parity; a Rust High package, on
  ONNX Runtime, comes only after J-v30 passes its non-English test.

## Open

- **First-load compile.** Core AI compiles every fixed-shape program the first
  time a model loads. Measured in a product serve (2026-10-02): the Neural
  Engine compiler took about 25 minutes to load the encoders as fifteen-shape
  assets, the compiled programs are cached, and a later serve of the same
  binary loads warm in about a minute. The cache does not carry over to a new product build,
  so every build pays the compile once: the default cache is keyed to the
  binary and the asset's content. A shared app-group cache removes that: with
  the binary signed for the app group `G94X5T5GK7.com.codedaptive.mootx01`, a
  model specialized into `AIModelCache(appGroup:)` with the `.persistent`
  policy by one binary loads and runs in under a second in another binary
  built later (measured: 0.76 s against a 29.5 s recompile). Install and upgrade
  prepare each model with `AIModel.specialize(... cache:cachePolicy:)`; the
  serve loads from that cache and specializes in the background on a miss.
  Every fixed-shape encoder asset (Core AI and ONNX) carries six shapes,
  1 x 32, 1 x 64, 1 x 512, 16 x 128, 16 x 256 and 64 x 128: Arctic compiles cold
  in 79 s against 538 s for fifteen shapes (301 s of that for 64 x 512), and the
  process heap is about 70 MB against 153 MB. Inputs above 256 tokens run one at
  a time through 1 x 512.
- **PC hardware.** NPU and GPU placement on Windows and Linux needs PC
  hardware; the Mac proves correctness through ONNX Runtime, not PC speed or
  placement.
- **iPhone.** All figures are from Macs. iPhone memory, speed and heat need
  on-device runs; the GPU is unavailable to apps in the background, and models
  load once per process.
