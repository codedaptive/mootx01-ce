# ENCODER_MODEL_PACKAGING changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries, moved from ENCODER_MODEL_PACKAGING.md on 2026-11-29

- 2026-11-03 v0.11.6: correction: the shipped Arctic directory digest is the aimodel's `83659ba3…`. The `6c44eca8…` value, with its compiled-directory and intermediate-package figures, described the retired CoreML artifact. No contract change.

- 2026-10-29 v0.11.5: the MiniLM Apple asset is the six-shape export published as `ms-marco-minilm-l6-cross-v1-apple-ff44b2ae.tar.gz` (`0bd19b28…`, aimodel `ff44b2ae…`) under R-300. The earlier asset stays on the release unchanged (K-727). No contract change.

- 2026-10-27 v0.11.4: the Arctic Apple tarball checksum names the published six-shape fp16 asset (`1f0a1417…`, aimodel directory `83659ba3…`), which replaced the 2026-09-19 asset. No contract change.

- 2026-10-19 v0.11.3: the fp16 mask note states its measurement date without naming a maintainer record. No contract change.

- 2026-10-19 v0.11.2: the install steps name the published installers only. No contract change.

- 2026-10-13 v0.11.1: Changelog wording: process references removed. No contract change.

- 2026-10-07 v0.11.0: a release tag missing from the build's repository fails naming the tag, the asset and the repository, in both ports and every install script; no fallback to another repository.

- 2026-10-05 v0.10.1: the resolution text names the app-resource exception (step 3, Mootx01-App targets only) and the lookups the resolver covers (the encoders and NuExtract).
- 2026-10-05 v0.10.0: the runtime resolution order through the one installed-share resolver; the daemon provider bundle reads the share beside its install directory, never a path inside the bundle.
- 2026-10-05 v0.9.0: the required models are named by `distribution/required-models.tsv`; the release build uses `fetch-release.sh --required`; the Windows installers copy the whole share tree and verify every required package.

- 2026-09-19 v0.6.0: the Core AI export takes the profile's pooling (`--pooling cls|mean`, passed by build-all.sh); a mean-pooled profile no longer exports CLS vectors.
- 2026-10-02 v0.8.0: the export's shape set is the six product shapes (1×32, 1×64, 16×128, 64×128, 16×256, 1×512; `SHAPES` in `export-coreai.py`) in place of the fifteen-rung grid, about 80 s of Neural Engine compile per Arctic binary against 538 s; the seams read the shapes from the asset's entrypoint names and plan each chunk onto the smallest shape that holds it; both apple manifests point at the six-shape assets (Arctic 83659ba3…, MiniLM ff44b2ae…); the encoder bar is 0.9997.
- 2026-10-02 v0.7.0: the Core AI export is fp16 with Int16 `input_ids`/`token_type_ids` and a Float16 `attention_mask`, the pad mask a finite `-1e4` inside the graph, fifteen static entrypoints `r<rows>_l<length>` on the `InferenceShape` ladder sharing one weight copy, fp16 outputs, and an export-time bar (encoder min cosine 0.9999, cross encoder same top-1) that fails the export and leaves the manifest alone when missed; the float32 / Int32 / dynamic-shape form, which Core AI placed on the GPU, is retired.

## 0.11.7 -- 2026-11-29

- rvwvsyoqmxswwxkuknstvvyqypwutsmo: Orc docs for the Arctic Apple asset's -r2 release tag: ENCODER_MODEL_PACKAGING names models-arctic-embed-s-w60-r2 for the Apple asset (the Linux asset keeps models-arctic-embed-s-w60); EmbeddedLLMsInventory names the KGFact extraction baseline as stock NuExtract-1.5-tiny at 63e2e80c, with no lab-trained candidate yet; the root install.ps1 block is regenerated from distribution/required-models.tsv; both public twins are regenerated.

## 1.0.0 -- 2026-11-29

- okquxyzkouumpnqumzwqywrmzsxqpusl: orc: rc-arctic-r2 docs, second part. MOOTX01_CLI_SPEC § 5.24 client permission tiers with ADR 0001 and the install sentence, the NuExtract-not-shipped line and the § 1 model notices line; INSTALLER_INTERFACE:1577 corrected; ROADMAP NuExtract entry; public twins regenerated.

## 1.0.1 -- 2026-12-10

- yqrysppurmysmknuyvuptskkqqsprklw: docs: ADR 0026 and ENCODER_MODEL_PACKAGING: a Neural Engine model may ship as two flat Core AI assets (<A>-embed.aimodel + <A>-encode.aimodel), and a directory holding one of the pair is not a usable model; NEURONKIT_INTERFACE DreamingPolicyStore has try_load_policy as its one read (load_policy removed); NativeLLMLingua fp16 id-lookup placement matches its measured table. Doc-Level: major

## 1.0.2 -- 2026-12-11

- torpooqztznuwlroosvskyyxruwmpqms: land torpooqztznuwlroosvskyyxruwmpqms (orc)

## 1.0.3 -- 2026-12-14

- omytmqttukwotsopksrtsrvomvommpmm: orc: designer specs, jin.toml and SDK.MD for M4, M5, M8 and the db.key race, on develop 8a2f8fdc60. jin.toml: fact-extraction-kit-providers-integration stops passing MOOT_GLICLASS_CANDLE_MEMBER and passes MOOT_ARCTIC_ONNX_SELECTOR and MOOT_CROSS_ENCODER_JUDGE_V24_ONNX; the four ServingLib checks also cover SubstrateKernel, IntellectusLib and SubstrateTypes (fixes Nagatha spkuxrstowuwpzqkxuwqwwysktqnlqto#1); EstateEncryption's harness lane gets three checks, swift-EstateEncryption-harness-unit and -harness-zone (--traits HarnessKeyfile) and estate-encryption-harness-unit (--features harness-keyfile), since make test-one never reaches the Swift or Rust runner on a Jin team (EstateEncryption #69361). Designer specs: FACTEXTRACTIONKIT_SPEC Rust GLiClass members on ONNX only, standalone selector head order from the manifest (ADR 0045), v2 judge token-id refusal; SERVINGLIB_SPEC 3, 4, 11; ADR 0046 and PERSISTENCEKIT_SPEC ensure_install_key through EstateEncryption custody; ESTATEENCRYPTION_SPEC 8.6 step 4 and 8.5 load adopt a backup folder a racing first starter made after one more check, 8.3 and 8.7 in line (ADR 0047), SPEC 10 and INTERFACE test commands as jin.toml runs them; CROSSENCODER SPEC and INTERFACE without the candle pair scorer, manifests apple and onnx only; ENCODER_MODEL_PACKAGING Rust packages are the ONNX exports; LOOPBACKHTTP_SPEC 8 socket code Unix only. SDK.MD lists ServingLib under moot-system. Doc-Level: major

## 1.0.4 -- 2026-12-15

- tqsslunkrmxwvyqoywpklovxyvkvuxpo: land tqsslunkrmxwvyqoywpklovxyvkvuxpo (orc)

## 1.0.5 -- 2026-12-16

- tsvvmkotuqyvwqmqwykrxxpypqrvsyur: land tsvvmkotuqyvwqmqwykrxxpypqrvsyur (orc)

## 1.0.6 -- 2026-12-16

- vuxzvzoywlnmyvknlqopskorowqyrnpv: land vuxzvzoywlnmyvknlqopskorowqyrnpv (orc)

## 1.0.7 -- 2026-12-21

- olvuxsmltpkrxmyrxmwxnmvynykttkvt: land olvuxsmltpkrxmyrxmwxnmvynykttkvt (orc)

## 1.0.8 -- 2026-12-23

- qqryvuskrlvxwxwmvyvpupkzsrvmwtmt: land qqryvuskrlvxwxwmvyvpupkzsrvmwtmt (orc)
