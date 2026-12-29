# EmbeddedLLMsInventory changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries, moved from EmbeddedLLMsInventory.md on 2026-11-12

### 1.14.4 (2026-10-19)

The Apple assistant line names the app instead of linking a source file the
Community edition does not carry. No content change.

### 1.14.3 (2026-10-13)

Changelog wording: process references removed. No contract change.

### 1.14.2 (2026-10-12)

ADR-034 and ADR-035 links point at the maintainer decision records, where the ADRs now live.

### 1.14.1 (2026-10-02)

Links the engine table in MODEL_ENGINE_TARGETS.md.

### 1.14.0 (2026-10-02)

Where each model runs on Apple devices; Arctic, MiniLM and LLMLingua-2
fp16 Neural Engine package sizes; NuExtract's 4-bit-aware package and
its export receipt.

### 1.13.0 (2026-09-28)

Rewritten as public product documentation.

### 1.12.1 (2026-09-28)

Removed links to internal working documents; contract text unchanged.

## 1.15.0 -- 2026-11-12

- 2026-11-12 — model-engine-targets-judges (no K or R id cited): the model engine targets and the embedded model inventory name the cross-encoder judge rows (J-v23 fp16 on Core AI and Candle, J-v30 fp16 on Core AI, Low as the J-v23 fp16 stand-in), and the Rust fact chain's Candle path. The judge note names the packages each port runs and says the real-package parity test is still to be written. The Bonsai row keeps one shared backbone for judge and oracle.

## 1.15.1 -- 2026-11-13

- 2026-11-12 — s514-judge-runtime-docs (S-514, S-464, S-494): the engineering inventory and target tables name ONNX Runtime as the Rust cross-encoder judges' target, mark the Candle judge code as code only, and say no Candle judge package ships; the published twins are identical to their sources.

## 1.15.2 -- 2026-11-28

- nvnxuuwptvmysyvtoxvwxnykmxmwmtwy: orc: lane SPEC text (R-369) and public twins: MOOTFOUNDATIONMODELSKIT B-4 and the MOOTINTENTKIT capture row (grant-floor's contract), OBSERVERSINK SPEC (one-transaction migration, close waits for admitted calls), public twins of GENIUSLOCUSKIT_INTERFACE, LOCUSKIT_INTERFACE, OBSERVERSINK_INTERFACE and PERSISTENCEKIT_SPEC regenerated from their sources; R-376 and R-377; MODEL_ENGINE_TARGETS model-preparation and licensing sections move to a private engineering note

## 1.15.3 -- 2026-11-29

- rvwvsyoqmxswwxkuknstvvyqypwutsmo: Orc docs for the Arctic Apple asset's -r2 release tag: ENCODER_MODEL_PACKAGING names models-arctic-embed-s-w60-r2 for the Apple asset (the Linux asset keeps models-arctic-embed-s-w60); EmbeddedLLMsInventory names the KGFact extraction baseline as stock NuExtract-1.5-tiny at 63e2e80c, with no lab-trained candidate yet; the root install.ps1 block is regenerated from distribution/required-models.tsv; both public twins are regenerated.

## 2.0.0 -- 2026-11-29

- okquxyzkouumpnqumzwqywrmzsxqpusl: orc: rc-arctic-r2 docs, second part. MOOTX01_CLI_SPEC § 5.24 client permission tiers with ADR 0001 and the install sentence, the NuExtract-not-shipped line and the § 1 model notices line; INSTALLER_INTERFACE:1577 corrected; ROADMAP NuExtract entry; public twins regenerated.

## 2.0.1 -- 2026-12-09

- qltuytrmkltqrmsnowmtquzlrykvxxus: land qltuytrmkltqrmsnowmtquzlrykvxxus (zone/orc)

## 2.0.2 -- 2026-12-10

- yslmvsplyylqzrpsqwokovltoxuvkoxl: land yslmvsplyylqzrpsqwokovltoxuvkoxl (orc)

## 2.0.3 -- 2026-12-10

- vrlxkmslwxqlsyunwqrovpvurkxwlmxv: docs: MODELRUNTIMEKIT_SPEC: token ids reach the Neural Engine as Float16 digit planes through the shared token-id split, and the COL small fp16 live tests join the receipt measurement list; NativeLLMLingua and EmbeddedLLMsInventory put the LLMLingua token lookup on the engine
