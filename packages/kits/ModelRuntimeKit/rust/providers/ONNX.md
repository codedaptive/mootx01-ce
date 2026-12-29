# LLMLingua-2 ONNX provider

`LLMLinguaOnnxBackendFactory` loads a real ONNX Runtime CPU session for
`llmlingua2-mbert-onnx` and `llmlingua2-xlmr-onnx`. Supply an absolute runtime
library path with `with_runtime_library`, or set `ORT_DYLIB_PATH`. Install that
library with the application; the provider does not download it. The Rust
binding is pinned to `ort = 2.0.0-rc.10` (ORT API 1.22); its
minimum Rust version is 1.81.

Packages contain a self-contained `model.onnx`, the matching tokenizer and
canonical cl100k rank table. The product builder fingerprints assets, including
the runtime library. The package ABI is `onnx-llmlingua2-token-scores-v2`, which
identifies the tested dataset's right padding and tokenizer-specific delimiters;
older descriptor ABIs are rejected. The model must carry `moot.precision=dynamic-int8-w8a8`
metadata. This label means dynamic INT8 matrix arithmetic: matrix weights are
INT8, embedding tables UINT8, and the matrix activations quantized dynamically.
Biases, normalization parameters, quantization scales and floating operators
remain FP32. It does not mean every tensor is INT8 or Apple W8/A16 execution.

The pinned export dependencies used for the local proof were PyTorch 2.2.2,
ONNX 1.18.0, ONNX Runtime 1.22.0, NumPy 1.26.4 and the existing Transformers
environment. Run `tools/export_llmlingua_onnx.py --source CHECKPOINT --output DIR`
offline. The checkpoint must include the 100 `[NEWi]` alias embeddings expected
by the scorer. Export uses opset 17, fixed batch 1 / length 512, INT64 inputs,
right padding and the standard ORT dynamic quantizer for MatMul and Gather.
The script emits tensor/operator coverage, independent reference logits/scores,
and an asset hash manifest. FP32 export intermediates and XLM external-data
intermediates are not installed package assets; final `model.onnx` is embedded.

The exporter uses the explicit `llmlingua2-tested-tokenclf` dataset adapter,
version `2`. Content IDs come from tokenize/convert-tokens-to-IDs; the adapter
then supplies each tokenizer's own framing, BERT 101/102/0 or XLM-R `<s>` 0 /
`</s>` 2 / `<pad>` 1, right padding and 512-position truncation after adding
delimiters. This keeps HF's mutable special-token registry and automatic
postprocessor out of the framing. Future exports write `moot.dataset_adapter`,
`moot.dataset_adapter_version`, and `moot.dataset_family` model metadata plus
adapter name/version in the reference JSON. These descriptive metadata fields
are additional to the required package ABI and precision metadata.
`tools/test_onnx_dataset_adapter.py` verifies framing against real paired upstream
BERT, XLM and full512/no-EOS fixtures supplied by `LLMLINGUA_DATASET_FIXTURES`;
the XLM recordings frame with 3/3/3, so the XLM check compares body ids and
asserts the 0/2/1 framing directly. It imports no ML runtime and loads no model weights.

Backend input is JSON `{ "ids": [...], "attention_mask": [...] }`. Masks are
optional for unpadded inputs; an explicit mask must have a one prefix followed
by zeros. BERT uses BOS 101 / EOS 102 / PAD 0; XLM-R uses its tokenizer's own `<s>` 0 / `</s>` 2 / `<pad>` 1. Input length
is 3–512. A full 512-active-token window may omit EOS because the tested dataset truncates after adding delimiters. The backend adds right padding as needed, runs named graph inputs and
returns class-1 softmax scores for every supplied position. The native scorer
owns sentence windows, alias protection, word means and exact cl100k budgets.
The XLM-R ONNX scorer (`llmlingua2-xlmr-onnx`) refuses an unpinned `tokenizer.json`
with `AssetMismatch` before loading it (`check_xlm_tokenizer_pin`, core crate).
Unloading drops the session and its weights; the process-wide ORT environment
and runtime library remain initialized. Deadline/cancellation checks bracket
each inference; cancellation does not interrupt a kernel already running.

Unit tests run with `cargo test --lib`. Real checkpoint tests are ignored by
default. Set `LLMLINGUA_ONNX_PROOF_DIR` to the exported directory and
`ORT_DYLIB_PATH` to the installed library, then run
`cargo test --lib native_checkpoint_matches_reference_and_unloads -- --ignored`.
For XLM set `LLMLINGUA_ONNX_PROOF_ARCH=llmlingua2-xlmr-onnx`.
The scorer proof additionally uses `LLMLINGUA_TOKENIZER_PATH` and
`LLMLINGUA_BUDGET_PATH`.

macOS ORT 1.22 upstream binaries have a known process-exit logger mutex defect
([upstream issue 25038](https://github.com/microsoft/onnxruntime/issues/25038)).
For macOS-only development proof, the matching Pyke runtime archive supplies
the upstream-maintained patch. Windows/Linux deployment still requires native
platform execution tests; a macOS CPU proof does not establish that coverage.

The development runtime archive is the `ort-sys` 2.0.0-rc.10 distribution
`https://cdn.pyke.io/0/pyke:ort-rs/ms@1.22.0/aarch64-apple-darwin.tgz`, SHA-256
`00fbfd6f08bac2a4e28c66723af900d58d1b4b1c73efba6290637cd3019883d5`.
After validating that digest and extracting it, the development dylib is linked
with `clang++ -dynamiclib -Wl,-u,_OrtGetApiBase
onnxruntime/lib/libonnxruntime.a -framework Foundation -o libonnxruntime.dylib`.
No runtime source or model implementation is patched locally.
