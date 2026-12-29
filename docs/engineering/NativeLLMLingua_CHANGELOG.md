# NativeLLMLingua changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries, moved from NativeLLMLingua.md on 2026-12-10

### 1.1.1 (2026-10-23)

`ort_library` names the process's one ONNX Runtime for every model, configured
from settings before the first model build (R-140 G-1 (a)); `ORT_DYLIB_PATH` is
the only source when it is absent; a later request for a different library is
refused.

### 1.1.0 (2026-10-02)

The fp16 Neural Engine package: `precision: "fp16"`, its two entry
points, the export script, placement, the measured speeds and process
footprints.

### 1.0.0 (2026-09-28)

First public version.

## 1.1.2 -- 2026-12-10

- vrlxkmslwxqlsyunwqrovpvurkxwlmxv: docs: MODELRUNTIMEKIT_SPEC: token ids reach the Neural Engine as Float16 digit planes through the shared token-id split, and the COL small fp16 live tests join the receipt measurement list; NativeLLMLingua and EmbeddedLLMsInventory put the LLMLingua token lookup on the engine

## 1.1.3 -- 2026-12-10

- yqrysppurmysmknuyvuptskkqqsprklw: docs: ADR 0026 and ENCODER_MODEL_PACKAGING: a Neural Engine model may ship as two flat Core AI assets (<A>-embed.aimodel + <A>-encode.aimodel), and a directory holding one of the pair is not a usable model; NEURONKIT_INTERFACE DreamingPolicyStore has try_load_policy as its one read (load_policy removed); NativeLLMLingua fp16 id-lookup placement matches its measured table. Doc-Level: major
