---
title: Native LLMLingua Recall Compression
version: 1.1.3
status: active
date: 2026-12-10
description: Platform deployment, configuration, runtime pipeline, and memory characteristics of the native LLMLingua-2 learned recall compression provider.
relates_to:
  - docs/engineering/EmbeddedLLMsInventory.md
  - docs/engineering/RecallDistillerStructuralGate.md
  - docs/engineering/LLMLinguaCompressionEvaluation.md
---

# Native LLMLingua Recall Compression

The learned recall compression provider uses LLMLingua-2 multilingual
BERT and XLM-R-large as its models. Automatic model selection depends
on platform and physical RAM. The MootDD deterministic distiller is
the failure fallback for either learned model.

| Platform | Model setting | Runtime and format | Lifecycle |
| --- | --- | --- | --- |
| macOS | `auto` selects by desktop RAM | Core AI, external `.aimodel`: fp16 (encoder on the Neural Engine) or W8/A16 (GPU) | In-process; lazy load; release after 60 seconds without a lease |
| iOS | BERT default in provider policy | Same Core AI provider; no child process | Embedded host must supply manager and assets; daemon activation is macOS-only |
| Windows / Linux | `auto` selects by desktop RAM | ONNX Runtime, external INT8 `.onnx` | In-process; lazy load; same manager idle policy |

ONNX dynamic INT8 is not Apple W8/A16. Its supported matrix operations
quantize activations at inference time. The resulting self-contained
ONNX files are **178,393,542 bytes** for BERT and **561,587,743 bytes**
for XLM-R. Matrix weights use INT8, embeddings use UINT8, and
normalization/bias/scale tensors remain floating point. These sizes
exclude the tokenizer assets and platform ONNX Runtime library.

## Configuration and invocation

Add `recall_compression` to the estate's existing settings
`config.json`. Paths are absolute installed assets, not files compiled
into the executable. Use `model: "auto"` (or omit it) for the
platform/RAM defaults. An explicit `mbert`, `xlmr`, or `mootdd`
overrides the default. Automatic model selection reads its own entry
under `profiles`; it never relabels a top-level BERT asset as XLM-R
when configuration moves to a larger machine. Missing selected assets
fall back to MootDD. The master `enabled: false` switch always selects
MootDD.

No model is downloaded automatically. Restart the serving process
after changing the configuration. `enabled: false` keeps deterministic
recall.

Apple `precision` selects the package form. `"fp16"` is the Neural
Engine package: one asset with two fixed 512-token entry points,
`embed_l512` (the token-id lookup: it takes each id as two Float16
digits, `input_hi` and `input_lo`, split on the host by ModelRuntimeKit's
token-id split, so that it can be placed on the engine; the placement
table below was measured on the earlier Int32 id form, where the lookup
ran on the GPU) and `encode_l512` (the encoder
layers, on the engine, returning the keep logit minus the drop logit in
fp16). `"w8a16"` is the single-graph package, which runs on the GPU.
An absent `precision` means `"w8a16"`, so settings written for an
installed W8/A16 package keep working. Any other value selects MootDD
with the reason in the receipt. Build the fp16 assets with
`tools/encoder-models/export-llmlingua-coreai.py`; the script refuses
an export whose keep decisions agree with the float32 model on fewer
than 99.5% of tokens.

Apple example:

```json
{
  "recall_compression": {
    "enabled": true,
    "model": "auto",
    "precision": "fp16",
    "budget_tokenizer": "/installed/models/cl100k_base.tiktoken",
    "profiles": {
      "mbert": {
        "coreai_asset": "/installed/models/mbert-ne-fp16.aimodel",
        "tokenizer_json": "/installed/models/mbert/tokenizer.json",
        "version": "installed-mbert-revision"
      },
      "xlmr": {
        "coreai_asset": "/installed/models/xlmr-ne-fp16.aimodel",
        "tokenizer_json": "/installed/models/xlmr/tokenizer.json",
        "version": "installed-xlmr-revision"
      }
    }
  }
}
```

Rust example (binary built with `native-recall-compression`):

```json
{
  "recall_compression": {
    "enabled": true,
    "model": "auto",
    "precision": "dynamic-int8-w8a8",
    "budget_tokenizer": "/installed/models/cl100k_base.tiktoken",
    "ort_library": "/installed/runtime/libonnxruntime.so",
    "profiles": {
      "mbert": {
        "onnx_model": "/installed/models/mbert/model.onnx",
        "tokenizer_json": "/installed/models/mbert/tokenizer.json",
        "version": "installed-mbert-revision"
      },
      "xlmr": {
        "onnx_model": "/installed/models/xlmr/model.onnx",
        "tokenizer_json": "/installed/models/xlmr/tokenizer.json",
        "version": "installed-xlmr-revision"
      }
    }
  }
}
```

Windows uses absolute Windows paths and the installed ONNX Runtime
DLL. The runtime library is explicit (`ort_library`, or
`ORT_DYLIB_PATH`); there is no silent dependency download or Candle
substitute. `ort_library` names the process's one ONNX Runtime, not a
library for LLMLingua alone: the host configures it from settings
before the first model build, whether or not recall compression is
enabled, and the CorpusKit encoders load the same runtime (R-140
G-1 (a)). With no `ort_library`, `ORT_DYLIB_PATH` is the only source.
A process loads one runtime; a later request for a different library
is refused (ONNXRUNTIMELIB_SPEC § 2, `AlreadyLoadedFrom`). `xlmr`
requires its matching model and tokenizer, not a
rename of the BERT package. The ONNX graph carries
`moot.precision=dynamic-int8-w8a8` export metadata.

For typed v2 `recallDistilled`, omitted `compression` follows the
configured provider. Explicit `compression: "deterministic"` avoids
model use; `"learned_preferred"` allows fallback; `"learned_required"`
reports failure if the model cannot run. Normal learned recall falls
back to MootDD. Explicit `preservation: "complete_source_on_failure"`
instead returns the complete source. Receipts identify the actual
route and failure reason. Legacy full/skim/get representations retain
their existing contracts.

## Native text pipeline

The model classifies tokens; it does not generate a summary. Swift and
Rust own the complete runtime pipeline without Python: source
tokenization, protected aliases, fixed 512-token inference windows,
mean subword-to-word scores, cl100k-weighted percentile selection, and
tokenizer-specific rendering. Negation/qualification surface forms,
mathematical operators, newlines, questions, and digits use the
protected recipe. The alias vocabulary has 100 slots; exhaustion falls
back instead of silently dropping protection. Exact cl100k ranks are a
separate small runtime asset. The force-word vocabulary is currently
English; multilingual model capability does not imply equivalent
explicit negation protection in every language.

The deployed dataset adapter is versioned as `token-scores-v2`. It
reproduces the evaluated upstream dataset's right padding, including
its XLM-R boundary and padding IDs. The adapter also preserves the
upstream inclusive chunk boundary and WordPiece decoder cleanup. These
details affect scores and are part of the recipe, not interchangeable
formatting preferences. If decoding and retokenizing a chunk changes
its content-token alignment, the native adapter returns fallback for
the complete source. It does not silently discard the unmatched tail
or attach incorrect source coordinates.

MootDD fallback processes the original whole document with the
restored v23 recipe. Its structural gate admits up to 1,500 atoms and
returns the exact source above that limit. There is no byte-length
gate, recursive chunking, or altered retention budget. See
[RecallDistillerStructuralGate.md](RecallDistillerStructuralGate.md).
The default learned-compression work allowance is 16,384 input words;
callers may explicitly request less. Exceeding it returns fallback
rather than silently truncating a long document.

## Memory and scheduling

The shared ModelRuntimeKit manager admits model reservations alongside
other model roles and serializes a model's calls. Apple profiles
reserve at least 512 MiB for BERT and 1,536 MiB for XLM-R, including
headroom over measured desktop worker peaks; asset size supplies an
additional floor. These are admission estimates, not measured iPhone
peaks. No second model is automatically tried after failure.

Observed desktop footprints for a short compression call with
`MallocLargeCache=0` at process startup and two seconds after idle
unload:

| Profile | Before builder footprint | Active footprint | After idle footprint |
| --- | ---: | ---: | ---: |
| BERT W8/A16 | 5.3 MB | 271.8 MB | 35.8 MB |
| XLM-R W8/A16 | 4.8 MB | 492.4 MB | 76.5 MB |

These are physical footprints for a short call, not worst-case RAM or
RSS. After-idle RSS remained about 451 MB / 1,326 MB respectively,
including reusable or mapped pages. Tokenizer tables remain with the
registered scorer after model weights unload; model release does not
mean the feature retains zero memory.

Dropping the Core AI model/function references releases the active
model after the idle lease expires. On macOS, avoiding a large
allocator cache requires `MallocLargeCache=0` **at process startup**.
That environment setting affects the entire MOOT process. It is not
equivalent to deleting Core AI's disk specialization cache and cannot
be applied reliably by setting an environment variable after launch.
An embedding host must arrange its own startup policy; iOS release
behavior still needs device measurement.

Placement. W8/A16 packages load with the GPU preference. fp16 packages
load with the Neural Engine preference and retry a refused load three
times over about 1.5 seconds, because Core AI refuses a load while the
engine is busy. The SDK has no engine-only option and no query of where
a graph landed, so placement is proven by a stack sample of a running
process (`ANERegionCallOpHandler` frames), not by the preference.
Measured 2026-10-02 on macOS 27.2 beta 2 through the product backend,
with other GPU work running beside it:

| Package | Placement (stack sample) | Milliseconds per 512-token window | Keep decisions vs float32 |
| --- | --- | ---: | ---: |
| BERT fp16 | Encoder on the engine; id lookup on the GPU | 35.9 | 99.95% |
| BERT W8/A16 | GPU | 38.2 | — |
| XLM-R fp16 | Encoder on the engine; id lookup on the GPU | 75.2 | 99.90% |
| XLM-R W8/A16 | GPU | 109.5 | — |

The footprint table above is for the W8/A16 packages. For the fp16
packages, measured the same day through the product backend (process
physical footprint, 50 full windows):

| Package | Before load | After load | Active |
| --- | ---: | ---: | ---: |
| BERT fp16 | 10 MB | 18 MB | 139 MB |
| XLM-R fp16 | 11 MB | 22 MB | 144 MB |

The fp16 weights (338 MB BERT, 1.1 GB XLM-R) are not charged to the
MOOT process, and the Neural Engine service (`aned`) stayed at 6.4 to
6.6 MB through both loads. The system-wide cost of the engine-resident
program was not separable from other GPU work on the test machine
(wired memory moved by about 20 GB on its own); measure it on a quiet
machine before quoting a total. The first load of a new export
compiles the engine program; in that run the footprint after load was
367 MB higher than in later runs, which load the cached compile.

For a direct macOS daemon launch, supply the setting before executing
the binary: `env MallocLargeCache=0 /path/to/mootx01 serve ...`. For
a managed launch, put it in that launcher's environment.

## Automatic preference policy

| Platform / physical RAM | Automatic preference | Failure route |
| --- | --- | --- |
| iOS (desktop RAM bands do not apply) | BERT | MootDD |
| Desktop, at most 16 GiB or RAM unknown | MootDD | Complete source if structural gate refuses |
| Desktop, above 16 through 24 GiB | BERT | MootDD |
| Desktop, above 24 GiB | XLM-R | MootDD |

The policy is independent of model availability and runtime admission:
selecting a preference does not force an unavailable or over-budget
model to run. Windows and Linux execution and optimized cold-start
timing are platform validation work still in progress.
