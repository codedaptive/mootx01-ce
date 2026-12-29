# MODEL_ENGINE_TARGETS changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries, moved from MODEL_ENGINE_TARGETS.md on 2026-11-12

### 0.6.0 (2026-10-02)

The six-shape ladder for every fixed-shape encoder asset, Core AI and ONNX (1 x 32, 1 x 64, 1 x 512, 16 x 128, 16 x 256, 64 x 128): Arctic compiles cold in 79 s against 538 s for fifteen shapes, with a process heap of about 70 MB against 153 MB.

### 0.5.0 (2026-10-02)

First-load compile: the per-binary cache, the app-group cache that survives rebuilds, the prepare step, and measured compile cost per shape.

### 0.4.1 (2026-10-02)

Bonsai PC cells: PrismML's 2-bit ONNX build measured exact; its operators have DirectML and CUDA kernels.

### 0.4.0 (2026-10-02)

The Rust build's encoders measured on the Mac through ONNX Runtime and Core ML: all on the Neural Engine.

### 0.3.1 (2026-10-02)

Candle is chosen only by explicit setting, never as an automatic fallback (the one-encoder rule).

### 0.3.0 (2026-10-02)

The ONNX form on the Mac: fixed-shape graphs sharing one weights file, and the Core ML provider options that keep them on the Neural Engine.

### 0.2.0 (2026-10-02)

First-load compile measured in a product serve; shape count under review.

### 0.1.0 (2026-10-02)

First version: the engine table with per-cell status, the pattern, the Rust
build's Mac benchmarking path through ONNX Runtime, the evidence each cell
rests on, and empty training and licensing tables to fill from the
2026-10-01 rulings.

## 0.7.0 -- 2026-11-12

- 2026-11-12 — model-engine-targets-judges (no K or R id cited): the model engine targets and the embedded model inventory name the cross-encoder judge rows (J-v23 fp16 on Core AI and Candle, J-v30 fp16 on Core AI, Low as the J-v23 fp16 stand-in), and the Rust fact chain's Candle path. The judge note names the packages each port runs and says the real-package parity test is still to be written. The Bonsai row keeps one shared backbone for judge and oracle.

## 0.7.1 -- 2026-11-13

- 2026-11-12 — s514-judge-runtime-docs (S-514, S-464, S-494): the engineering inventory and target tables name ONNX Runtime as the Rust cross-encoder judges' target, mark the Candle judge code as code only, and say no Candle judge package ships; the published twins are identical to their sources.

## 0.8.0 -- 2026-11-28

- nvnxuuwptvmysyvtoxvwxnykmxmwmtwy: orc: lane SPEC text (R-369) and public twins: MOOTFOUNDATIONMODELSKIT B-4 and the MOOTINTENTKIT capture row (grant-floor's contract), OBSERVERSINK SPEC (one-transaction migration, close waits for admitted calls), public twins of GENIUSLOCUSKIT_INTERFACE, LOCUSKIT_INTERFACE, OBSERVERSINK_INTERFACE and PERSISTENCEKIT_SPEC regenerated from their sources; R-376 and R-377; MODEL_ENGINE_TARGETS model-preparation and licensing sections move to a private engineering note

## 0.8.1 -- 2026-12-14

- yyrmrltkwyvuvnxzrqptnmtxplovvxnr: land yyrmrltkwyvuvnxzrqptnmtxplovvxnr (orc)
- oykymltnmorslknrmosxwtomtpmsxkty: land oykymltnmorslknrmosxwtomtpmsxkty (orc)
- vmrtpzkoxqpqozyllttkxvqmmovlnmzp: land vmrtpzkoxqpqozyllttkxvqmmovlnmzp (orc)
- tylwwqxzoukrwtyuoqptvnszmusymlpq: Specs: M8 lattice FGZ in both ports, Bonsai retired in Swift (LATTICELIB § 11 incl. Swift architecture fdc-lattice-gliclass-fgz-coreai, MODELRUNTIMEKIT receipt key, MODEL_ENGINE_TARGETS, ADR 0033); M5 ServingLib (ADR 0038, SERVINGLIB_SPEC and INTERFACE, LoopbackHTTP Rust port, ARIA_MCP serve-through, PersistenceKit Python surface). jin.toml: checks dir-PersistenceKit-python-zone and lattice-lib-providers-integration. Doc-Level: major
- rulvnlwrtysuunwzrszlspwmlqysvyzz: orc: M8 lattice spec text, jin.toml drops MOOT_LATTICE_FP32_COREAI_ASSET and adds the four ServingLib checks, ADR 0040 plugin-repo policy files, M6 one catalog source spec (ADR 0041), the Rust ONNX standalone Arctic selector spec (ADR 0042), and SERVINGLIB_SPEC for the Swift package (sections 3, 4, 5, 7, 11)
- omytmqttukwotsopksrtsrvomvommpmm: orc: designer specs, jin.toml and SDK.MD for M4, M5, M8 and the db.key race, on develop 8a2f8fdc60. jin.toml: fact-extraction-kit-providers-integration stops passing MOOT_GLICLASS_CANDLE_MEMBER and passes MOOT_ARCTIC_ONNX_SELECTOR and MOOT_CROSS_ENCODER_JUDGE_V24_ONNX; the four ServingLib checks also cover SubstrateKernel, IntellectusLib and SubstrateTypes (fixes Nagatha spkuxrstowuwpzqkxuwqwwysktqnlqto#1); EstateEncryption's harness lane gets three checks, swift-EstateEncryption-harness-unit and -harness-zone (--traits HarnessKeyfile) and estate-encryption-harness-unit (--features harness-keyfile), since make test-one never reaches the Swift or Rust runner on a Jin team (EstateEncryption #69361). Designer specs: FACTEXTRACTIONKIT_SPEC Rust GLiClass members on ONNX only, standalone selector head order from the manifest (ADR 0045), v2 judge token-id refusal; SERVINGLIB_SPEC 3, 4, 11; ADR 0046 and PERSISTENCEKIT_SPEC ensure_install_key through EstateEncryption custody; ESTATEENCRYPTION_SPEC 8.6 step 4 and 8.5 load adopt a backup folder a racing first starter made after one more check, 8.3 and 8.7 in line (ADR 0047), SPEC 10 and INTERFACE test commands as jin.toml runs them; CROSSENCODER SPEC and INTERFACE without the candle pair scorer, manifests apple and onnx only; ENCODER_MODEL_PACKAGING Rust packages are the ONNX exports; LOOPBACKHTTP_SPEC 8 socket code Unix only. SDK.MD lists ServingLib under moot-system. Doc-Level: major
