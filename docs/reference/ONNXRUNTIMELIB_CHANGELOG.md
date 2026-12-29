# ONNXRUNTIMELIB changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries, moved from ONNXRUNTIMELIB_INTERFACE.md on 2026-11-13

### 1.3.5 -- 2026-11-08

- Version follows SPEC 1.3.5; no API change.

### 1.3.4 -- 2026-11-08

- PATCH, not MINOR: § 1 reflects the added integration tests; the contract is
  unchanged (VERSIONING § 3.3).
- The signatures and the `Display` strings are unchanged.

### 1.3.3 -- 2026-10-25

- PATCH, not MINOR: neutral attribution wording only; the contract is unchanged (VERSIONING § 3.3). The 1.3.2 entry cites K-553 without a person's name.
- The signatures and the `Display` strings are unchanged.

### 1.3.2 -- 2026-10-24

- PATCH, not MINOR: this is a status correction and the contract is unchanged (VERSIONING § 3.3). Booked as 1.3.2; it was first pushed as 1.4.0 and re-booked per K-553.
- § 2: the "Known gap" note becomes "Product caller". The `mootx01` command
  dispatch now calls `configure_library_path` through AriaMcpKit, so the
  gap is closed (SPEC § 6, G-1 (a)).
- The signatures and the `Display` strings are unchanged.

### 1.3.1 -- 2026-10-24

- § 1: the integration tests are one program, `tests/main.rs`, which declares
  `owner_tests` and `refusal_tests` as modules. Each test runs in a child
  process of `main`.
- The signatures and the `Display` strings are unchanged.

### 1.3.0 -- 2026-10-23

- § 2 known gap: `configure_library_path` now has a product caller
  (AriaMcpKit, serve, estate host and dream runner). The `mootx01`
  command-dispatch path is the part still open (SPEC § 6, G-1 (a)).
- The signatures and the `Display` strings are unchanged.

### 1.2.0 -- 2026-10-19

- § 1 lists `tests/refusal_tests.rs`, and marks the live owner test as `#[ignore]`d.
- § 2 `initialize(None)` with a runtime loaded returns the loaded canonical
  path, and reads neither the configured path nor `ORT_DYLIB_PATH` (SPEC
  § 6, G-1 (b)).
- § 2 a refused load is remembered for the process: later requests return
  `LoadFailed` with the first refused path, and `ort` is not called again
  (SPEC § 6, G-3). The known gap for `configure_library_path` was G-1 (a).
- The signatures and the `Display` strings are unchanged.

### 1.1.0 -- 2026-10-14

Added § 3, the supported ONNX Runtime releases, and the behaviour notes
under § 2: path order, canonical sameness, refusals, process state (a
refusal is permanent for the process), and the known gap for
`configure_library_path`. The signatures are unchanged.

### 1.0.1 -- 2026-10-13

Changelog wording: process references removed. No contract change.

### 1.0.0 -- 2026-10-02
Initial interface.

## Earlier entries, moved from ONNXRUNTIMELIB_SPEC.md on 2026-11-13

### 1.3.5 -- 2026-11-08

- PATCH, not MINOR: § 6 records G-1, G-2 and G-3 as closed gaps; the contract is unchanged (VERSIONING § 3.3).
- The signatures and the `Display` strings are unchanged.

### 1.3.4 -- 2026-11-08

- PATCH, not MINOR: § 4 lists the tests for path order, `NoLibraryPath` and
  all four `Display` texts; the contract is unchanged (VERSIONING § 3.3).
- The signatures and the `Display` strings are unchanged.

### 1.3.3 -- 2026-10-25

- PATCH, not MINOR: neutral attribution and verification wording only; the contract is unchanged (VERSIONING § 3.3). The 1.3.2 entry cites K-553 without a person's name, § 4 names the ONNX Runtime 1.30.0 run as the tested runtime, and the commit reference in the 1.3.2 entry drops a label that is not a public identifier.
- The signatures, the `Display` strings and every version, ID and commit reference are unchanged.

### 1.3.2 -- 2026-10-24

- PATCH, not MINOR: this is a status correction and the contract is unchanged (VERSIONING § 3.3). Booked as 1.3.2; it was first pushed as 1.4.0 and re-booked per K-553.
- § 3 and § 6: G-1 (a) is closed on every product path. The `mootx01`
  command dispatch calls `configure_onnx_runtime_from_settings` before it
  routes any command (mootx01). The text
  that called the dispatch path unwired, and the open part of G-1, is
  removed.
- The contract, the signatures and the `Display` strings are unchanged.

### 1.3.1 -- 2026-10-24

- § 4: the crate's integration tests are one program, `tests/main.rs`
  (`autotests = false`), which declares `owner_tests` and `refusal_tests` as
  modules. Each of the two tests runs in a child process of `main`, because
  the process state cannot be reset within a process. The parent test asserts
  that the child exited success with `1 passed`.
- § 4: the live owner test stays `#[ignore]`d. The child process of an
  ignored run receives `--include-ignored`, so the live command still runs the
  real body and prints the canonical path.
- The contract, the signatures and the `Display` strings are unchanged.

### 1.3.0 -- 2026-10-23

- § 3 and § 6: G-1 (a) is closed for the AriaMcpKit paths. The serve, the
  estate host and the dream runner call `configure_library_path` from
  `recall_compression.ort_library` before they open an estate. The `mootx01`
  command-dispatch path is still unwired and is the one open part of G-1.
- The contract, the signatures and the `Display` strings are unchanged.

### 1.2.1 -- 2026-10-19

- § 4: the live run is `make test-onnx-live ORT_DYLIB_PATH=<abs path>` (now in
  the Makefile), replacing the note that the target was planned.

### 1.2.0 -- 2026-10-19

- Ruled under R-140: G-1 (b), the G-2 ignored form, and G-3 option B.
- I-2: a `None` request with a runtime loaded returns the loaded canonical
  path and reads neither the configured path nor `ORT_DYLIB_PATH` (G-1 (b)).
- I-3: a refused load is remembered for the process. Later requests that pass
  the path checks return `LoadFailed` with the first refused path, and `ort`
  is not called again. Any other failure of the load is refused the same way.
- § 4: the live owner test is `#[ignore]`d. It fails when `ORT_DYLIB_PATH` is
  unset or names no file, and it prints the canonical path. The live command
  is documented (G-2). Added `tests/refusal_tests.rs`.
- § 6: G-1 split into (a), open, and (b), closed. G-2 and G-3 closed.
- The signatures and the `Display` strings are unchanged.

### 1.1.0 -- 2026-10-14

- Added § 5, the supported ONNX Runtime releases: the binding's minor-version
  check and the verified releases.
- Added § 6, the known gaps: G-1 `configure_library_path` is unwired; G-2 the
  load test is skipped without `ORT_DYLIB_PATH`; G-3 a refusal is permanent
  for the process.
- I-3 names the rule by its content instead of an unpublished document.
- § 4 says exactly what the error-text test asserts.
- I-3 now names the version-check panic and the unwinding-panic requirement.
- § 4 corrected: the owner test covers the explicit and configured paths,
  not the environment variable alone.
- § 3 marks the application caller as not wired.

### 1.0.1 -- 2026-10-13

Changelog wording: process references removed. No contract change.

### 1.0.0 -- 2026-10-02
Initial specification.

## 1.3.6 -- 2026-11-13

- 2026-11-13 — ce-prep-shas-round2 (no K or R id named): EE commit ids in the CE-bound decision, reference, concept and validation documents are reworded in words or dropped, and the public twins are regenerated; no version, date or changelog entry is added, removed or reordered.

## 1.4.0 -- 2026-11-14

- 2026-11-14 — agent-a3ea5644e1ea21391 (R-249): OnnxRuntimeLib's initialize refuses a canonical library path that is not valid UTF-8 with the new error LibraryPathNotUtf8, before the remembered-refusal and loaded-path checks, and hands ONNX Runtime exactly the string it checked, never a lossy conversion; the INTERFACE error enum and its Display list carry the new variant. No SPEC section changes in this entry.
- 2026-11-14 — onnx-path-utf8-spec (R-249): OnnxRuntimeLib's SPEC I-2 and § 4 state that a library path that is not valid UTF-8 is refused with LibraryPathNotUtf8, and name the unit tests that pin the guard and the five Display texts.

## 1.5.0 -- 2026-11-16

- 2026-11-15 — mootai-ort-path-spec (no K or R id): MOOTX01_CLI_SPEC, FACTEXTRACTIONKIT_SPEC and INTERFACE, and ONNXRUNTIMELIB_INTERFACE document the Rust mootai child's ONNX Runtime library path step, and the MultiEstateMount test citations follow the tests into the integration target.

## 2.0.0 -- 2026-12-14

- vmrtpzkoxqpqozyllttkxvqmmovlnmzp: land vmrtpzkoxqpqozyllttkxvqmmovlnmzp (orc)
- uqnurmkknkymnwkvxkszzkqwukytmmnu: land uqnurmkknkymnwkvxkszzkqwukytmmnu (orc)
- xqwlxwwrmrwyvzwyuwqkwnmmqqslkotz: orc: designer spec lines for the ONNX and Core AI model loads. CORPUSKIT_SPEC 12.2: the Swift span encoder takes the two-asset fp16 hi/lo Core AI form when both assets are present. ONNXRUNTIMELIB_SPEC 7 follows what tooling-ort-in-release shipped: lib/ holds only the runtime's shared libraries, notices ship in lib/, the writer is mootx01 models ort-library run as the installing user. MODELRUNTIMEKIT_SPEC names the LLMLingua window boundary ids (mBERT 101/102/0, XLM-R 3/3/3). FACTEXTRACTIONKIT_SPEC: the Rust ONNX GLiClass finder member (runtime gliclass-onnx, Float16 base-64 id planes, attention_mask, host-built label_pool, first label-count logits columns) and the GLiClass parity line (own_reference gated at 0.01, lab probabilities reported). Doc-Level: minor
- snxwpxomryslttsvyllwnqvyuluvxrwz: OnnxRuntimeLib: commit the ONNX Runtime environment with telemetry off
- zmvtvroqllkuqnzzwszxqrnxvlypzouy: land zmvtvroqllkuqnzzwszxqrnxvlypzouy (orc)
- zyzkputvzxkynrwwzossvnmnqtkzuvqr: land zyzkputvzxkynrwwzossvnmnqtkzuvqr (orc)
- zpmymxlouunpzwqzszsvxoyytmrrvvqk: squash zone/orc
- qvsowsqzmpomksuwkzqzzswlslvtsomx: squash zone/orc
- spxuwppwqkrmtnvoqotloxnqpxvsktsm: squash zone/orc
- yspmktlsmuvsvtonvovkuptrszlqpoms: land yspmktlsmuvsvtonvovkuptrszlqpoms (orc)
- ltoumokmxlkuxplyntzusxmmomzlrmqo: OnnxRuntimeLib execution-provider lists (Orc #70837, #70927, #71038; ADR 0052-0054, 0057): provider_lists returns one rung of the ONNXRUNTIMELIB_SPEC 8 lists for the build platform (macOS Core ML MLProgram CPUAndNeuralEngine/CPUAndGPU; Windows VitisAI, QNN, OpenVINO NPU, DirectML; Linux VitisAI, OpenVINO NPU, CUDA, MIGraphX; CPU alone), keeping only providers the loaded library carries or Windows ML plugins already ready, else the gap "no <unit> provider in this library". apply_provider_list applies one list to a SessionBuilder (built-in error_on_failure append, or Windows ML plugin: RegisterExecutionProviderLibrary once per process, first EP device of the unit, SessionOptionsAppendExecutionProvider_V2). install_execution_providers runs WinMLEpEnsureReady for VitisAI, QNN, OpenVINO from Microsoft.Windows.AI.MachineLearning.dll in the runtime folder (Windows only). No new crate, Cargo.toml unchanged. INTERFACE 3 and AGENTS.md updated. Unit 28 tests (27 pass, 1 ignored), receipt f9b34d17140e9a04; Windows-target cargo check passed (f7047b9aa1579552). Doc-Level: docs/reference/ONNXRUNTIMELIB_INTERFACE.md major FIX-FORWARD: packages/libs/OnnxRuntimeLib/rust/src/apply_provider_list.rs:6 (also append_plugin.rs:20, ort_plugin_runtime_plugin_runtime.rs:32,78,86,94) sev2 boundary: lib-owned failures are ort::Error::new strings; add a lib error enum (no device for unit, NUL in name or path, ORT status) and assert variants in append_plugin_tests.rs. FIX-FORWARD: packages/libs/OnnxRuntimeLib/rust/src/ort_plugin_runtime_plugin_runtime.rs:72-73 sev2: HardwareDevice_Type is read as the ort-sys 3-variant Rust enum, undefined behaviour for any other value; read it as i32 through a same-ABI fn pointer, map 0/1/2, error otherwise. FIX-FORWARD: packages/libs/OnnxRuntimeLib/rust/src/ort_plugin_runtime_plugin_runtime.rs:52-53 sev2 (latent I-4/I-5): environment() calls ort::get_environment(), which creates a telemetry-on environment if none was committed; check runtime_state loaded first and return an error otherwise. FIX-FORWARD: packages/libs/OnnxRuntimeLib/rust/src/library_carries.rs:19 sev2: unwrap_or(false) turns a GetAvailableProviders error into the no-provider gap; return a structured OnnxRuntimeError (Designer #71032: an error, never the gap). FIX-FORWARD: packages/libs/OnnxRuntimeLib/rust/src/library_carries.rs:9-20 sev2: the description-to-ort-type mapping is never run by a unit test; a pure name table read by a ZUT, or a live row beside owner_tests. FIX-FORWARD: packages/libs/OnnxRuntimeLib/rust/src/dispatch_provider.rs:13-35 sev2: SPEC 8 options (Core ML MLProgram, units, static shapes, cache dir; OpenVINO NPU; VitisAI options) are unpinned because a dispatch Debug shows only name and error_on_failure; move options into a pure key/value step and pin the pairs. FIX-FORWARD: packages/libs/OnnxRuntimeLib/rust/src/provider_lists.rs:12-16 sev2: Designer #71032 ruled the caller (FactExtractionKit) writes the VitisAI config_file and passes it among vitisai_options; add a ZUT that a config_file entry reaches the VitisAI list unchanged. FIX-FORWARD: packages/libs/OnnxRuntimeLib/rust/src/win_ml_catalog_provider_catalog.rs:12-21 with install_plugin.rs:6-8 sev3: a failed WinMLEpGetReadyState reads as Absent at install; ready_state returns a Result so install reports Failed(hresult), the start lookup still skips. FIX-FORWARD: packages/libs/OnnxRuntimeLib/rust/src/resolve_entry.rs sev3: edited by the lead after G2 (Windows NPU providers only from the catalog, no built-in fallback, per SPEC 8 at 121224e356); not read by the change reviewer. FIX-FORWARD: packages/libs/OnnxRuntimeLib/rust/src/dispatch_provider.rs:20 sev3: to_string_lossy on the Core ML cache dir; refuse a non-UTF-8 dir as I-2 does, or state it in INTERFACE. FIX-FORWARD: packages/libs/OnnxRuntimeLib/rust/src/compute_unit_label.rs:4 sev3: ComputeUnit::label is pub with only an in-crate caller; make it pub(crate). FIX-FORWARD: packages/libs/OnnxRuntimeLib/rust/src/rung_providers_for_tests.rs:13-23 sev3: repeats the QNN/OpenVINO Debug strings dispatch_provider_tests.rs pins; keep only names and gap checks.
- pwqwqvnvxptpqqkvtzowonxwwnxtsyys: orc: Core AI compile signs read in the child's own process (ADR 0060) and the GLK serve line names its unit and provider (ADR 0061); a missing or purged compiled entry is compiled ahead, never loaded again in a request, and the purge clear goes through AIModelCache.deleteEntries (ADR 0062, 0063); Windows installs over an earlier LOCALAPPDATA Programs install move PATH, keep the old files and print one line, and upgrade re-points tasks, client entries and ort_library (ADR 0064); ONNXRUNTIMELIB 7/8 carry the Windows ML catalog provider choices (ADR 0065). Root install.ps1 refuses an archive missing mootx01.exe, mootai.exe or DirectML.dll before placing anything and checks mootai.exe's signature up front (fixes yspmktls#1), and takes an earlier LOCALAPPDATA Programs mootx01 off the user and session PATH with the removable-folders line. install.ps1 not run here (no pwsh); its PowerShell 5.1 parse and install cases go to gammaAI through creator (rule 18).
- uxnywsqvuuyswuuyzwwyvkzsurmslkyp: OnnxRuntimeLib: ltoumokm fix-forwards and Windows ML integration tests (Orc #71214). apply_provider_list returns OnnxRuntimeError (new variants NoProviderDevice, NulInName, NulInPath, OrtStatus, NoEpDeviceAtIndex, RuntimeNotLoaded, UnknownHardwareDeviceType, CacheDirNotUtf8; Display texts pinned); HardwareDevice_Type read as i32 and mapped, no enum UB; the plugin environment is reached only after a load; a GetAvailableProviders error is OrtStatus, never the gap (Designer #71032); the provider-name table and the SPEC 8 option pairs are pinned by ZUTs; a failed ready-state query is Failed(hresult) at install; a non-UTF-8 cache_dir is refused first; ComputeUnit::label is crate-private; duplicate Debug pins removed. Four Windows-only integration programs (winml_install, winml_provider_lists, winml_session_placement, winml_no_catalog_gap) for the gammaAI run; they build empty elsewhere. INTERFACE and AGENTS.md updated. Unit 34 tests (e6a7eb7f2cd8fc7e); integration on macOS 0 tests by design (c7ea6be0fd98030f). Unbuilt here (cfg(windows)): ort_plugin_runtime_plugin_runtime.rs:94,98; win_ml_catalog_provider_catalog.rs:10,13-28. Doc-Level: docs/reference/ONNXRUNTIMELIB_INTERFACE.md major FIX-FORWARD: packages/libs/OnnxRuntimeLib/rust/src/win_ml_catalog_provider_catalog.rs:14-15 with install_plugin.rs:9 sev1: a failed WinMLEpCatalogFindProvider reads as Absent; Kong reads SPEC 7 as Failed(hresult) for a negative HRESULT, only a null provider Absent. Designer ruling asked (#71392); also the unknown ready state at line 27 as Err(E_UNEXPECTED). FIX-FORWARD: packages/libs/OnnxRuntimeLib/rust/src/checked_cache_dir_tests.rs:15 sev3: the non-UTF-8 cache_dir refusal is tested on Unix only; add a cfg(windows) row with OsString::from_wide(&[0xD800]). FIX-FORWARD: jin.toml:1191 sev2 (not this zone; NOTE #71292 to Orc): onnx-runtime-lib-integration caller_env lacks ORT_DYLIB_PATH and MOOT_ORL_ENCODER_ONNX.
- ovnpovkzlpqyxvsnlprqlnztzwlvluyu: OnnxRuntimeLib: one rung's session (open_rung_session, OpenedRung, RungError, ListRefusal; ADR 0072, SPEC 8) and the uxnywsqv fix-forwards (a failing catalog HRESULT is Failed, null provider with success is Absent; Windows cache_dir test row); INTERFACE and AGENTS.md updated. FIX-FORWARD: packages/libs/OnnxRuntimeLib/rust/src/open_rung.rs:17 sev2: base.clone() of an ort rc.10 SessionBuilder panics if CloneSessionOptions fails; take configure as Fn, build a fresh builder per list, drop RungError::Builder. FIX-FORWARD: packages/libs/OnnxRuntimeLib/rust/tests/integration/winml_session_placement_tests.rs:17-25 sev2: never compiled for Windows; needs the gammaAI build. FIX-FORWARD: docs/reference/ONNXRUNTIMELIB_SPEC.md 8 first bullet sev3 (designer): placement names the unit vs list name; on macOS both rungs say coreml. FIX-FORWARD: packages/libs/OnnxRuntimeLib/rust/src/catalog_provider_name.rs:6 sev3: E_INVALIDARG for an interior NUL is the lead's choice; the SPEC names no code.
- xqknstpnzxxnzokzurwuntsztunxvwxn: OnnxRuntimeLib: default_cache_dir and a fresh builder per list (Orc #71558, #71569, FIX-FORWARD ovnpovkz#1). pub fn default_cache_dir() returns Result<PathBuf, OnnxRuntimeError>: macOS with non-empty HOME gives HOME/Library/Caches/mootx01/onnx-coreml, else temp_dir/mootx01-onnx-coreml; refuses non-UTF-8 (CacheDirNotUtf8) before any write, then create_dir_all (new variant CacheDirNotCreated { path, message }). open_rung_session builds a fresh SessionBuilder per list (no clone, no panic path); configure is now Fn and runs once per list tried; a builder or configure failure is that list's ListRefusal; RungError::Builder removed. INTERFACE and AGENTS.md updated. Unit 42 tests (ae9651b81cf51d26). G4: integration group runs no test on macOS by design (cfg(windows), receipt bea6482b27773a18), accepted under #65583 (Orc #71648). Doc-Level: docs/reference/ONNXRUNTIMELIB_INTERFACE.md major FIX-FORWARD: packages/libs/OnnxRuntimeLib/rust/src/rung_error.rs:4-7 and open_rung_session.rs:15 sev3 boundary (designer): ADR 0072 should record the dropped RungError::Builder and configure FnOnce to Fn. FIX-FORWARD: docs/reference/ONNXRUNTIMELIB_SPEC.md:337 sev3 (designer): section 8 names no default cache source and no ADR; the source is Orc #71558. FIX-FORWARD: packages/libs/OnnxRuntimeLib/rust/src/open_rung_session.rs sev3: configure running once per list has no test; it needs a real ORT (integration).
- upvypwnttlstzswrnvkmoumzurstusoy: land upvypwnttlstzswrnvkmoumzurstusoy (orc)
- nqrmxosmnrutnnkxtlpryqwrmoqsqkzu: orc: spec and ADRs for the ONNX provider lists and the Windows installers. ADR 0074: each list of a rung starts a fresh session with the caller's settings, and a build or configure failure is that list's error (ONNXRUNTIMELIB_SPEC 8). ADR 0075: a placement record names the unit and carries no provider list name. FACTEXTRACTIONKIT: J-v23's ONNX form needs no vitisai block. MODELRUNTIMEKIT_SPEC: mootai compile usage as mx-install-compile built it, and the mootai status line (ADR 0056 built: a load ends only on its answer or the child's exit). ARIA_MCP_SPEC 6.4: a synthesized reply carries the request's id and a relayed body is written as sent (ADR 0068); ADR 0076. INSTALLER_INTERFACE: both PowerShell installers stop running services before they place binaries.

## 2.0.1 -- 2026-12-15

- tqsslunkrmxwvyqoywpklovxyvkvuxpo: land tqsslunkrmxwvyqoywpklovxyvkvuxpo (orc)

## 2.0.2 -- 2026-12-15

- kupxxvnypqstppmztsowkvlmyovkonzw: orc: spec text for sets walk-norung and onnx-provider-lists follow-ups (ADR 0092-0097), install.sh records and removes what it places in a custom layout, the estate tree home rule, and jin.toml MOOT_NUEXTRACT_ONNX_TINY

## 2.0.3 -- 2026-12-15

- suvlnzqlxkmwvvpurrxqoltsnkzyvnzt: orc: spec and root installers for sets tiny-serve-compile and walk-entry-at-use (ADR 0100-0109), install.ps1 Path kind rule, estate-tree spec, docs pass

## 2.0.4 -- 2026-12-16

- tsvvmkotuqyvwqmqwykrxxpypqrvsyur: land tsvvmkotuqyvwqmqwykrxxpypqrvsyur (orc)

## 3.0.0 -- 2026-12-16

- rwoszwyslzqqwtoqtxtvpxwswltqwmvq: OnnxRuntimeLib, set orl-cache-clear: one owner for the Core ML compile cache (remove_cached_graph, cached_graph_entries, typed cache errors), an optional cache directory on the CPU rung, an empty ORT_DYLIB_PATH counted as unset, and ListRefusal carrying a ListRefusalClass read from ONNX Runtime's status code; SPEC, INTERFACE and AGENTS.md brought in line.

## 3.1.0 -- 2026-12-16

- rqpkotkpzowlrvvxqonvsnkzvnsqmrzu: land rqpkotkpzowlrvvxqonvsnkzvnsqmrzu (OnnxRuntimeLib)

## 3.1.1 -- 2026-12-16

- vuxzvzoywlnmyvknlqopskorowqyrnpv: land vuxzvzoywlnmyvknlqopskorowqyrnpv (orc)

## 3.1.2 -- 2026-12-16

- kynxtvnsotzotqslowkntkwknpwtvqtp: docs: designer specs after set main-hash-size and mootx01 mtunlltu, and the client-config backup rule. INSTALLER_INTERFACE: backupExisting copies to <name>.bak-YYYYMMDD-HHMMSS in UTC in both ports, keeps a copy already there and fails the call before the write when the copy fails, Status for the port gaps (ADR 0135); --no-restore answers the offer before the daemon in both ports so its Rust Status goes, restoreMemories takes yes:, Swift SweepStep and HarnessMemorySettingsParseError rows with their Rust twins, disable harness-memory refuses a settings file that is not JSON with exit 1 in both ports, Status for the false Rust --yes advice on that line. MODELRUNTIMEKIT_SPEC: rung_unit is the providers crate's public unit mapping, Status for the FEK and CorpusKit copies; refusal_clear_ending builds the refusal ending, CorpusKit included; ONNXRUNTIMELIB_SPEC § 8 and the FEK compile-ahead Status name onnx_compiled_entry, and an unlistable plan folder naming the graph makes the entry unreadable (ADR 0136). Doc-Level: minor

## 3.1.3 -- 2026-12-23

- qqryvuskrlvxwxwmvyvpupkzsrvmwtmt: land qqryvuskrlvxwxwmvyvpupkzsrvmwtmt (orc)

## 3.2.0 -- 2026-12-26

- lsxplzlrzsowtronylvrzpvylykotrkv: OnnxRuntimeLib: cached_entry_has_partition owns the Core ML plan-folder partition rule (PlanFolderNotRead); refused-removal cache entries created in scrambled order.

## 3.2.1 -- 2026-12-27

- opqosmqytmnsqslqyrtrsvrtqkkulzqx: OnnxRuntimeLib: initialize sets ORT_DISABLE_TELEMETRY=1 in the process environment, under the state lock and before the first ONNX Runtime call, on the path that loads, so the runtime's telemetry never starts (security fix-forward for the telemetry abort); with_telemetry(false) kept. INTERFACE telemetry line, SPEC test citation and AGENTS.md rows follow. FIX-FORWARD: docs/reference/ONNXRUNTIMELIB_SPEC.md:79 sev 2 (OnnxRuntimeLib) spec: I-5 now includes a process-wide environment write (persists, set even after a refused load, inherited by children); needs the designer's ADR and the I-5 and section 4 wording. FIX-FORWARD: packages/libs/OnnxRuntimeLib/rust/src/initialize.rs:35 sev 3 (OnnxRuntimeLib) other: std::env::set_var can race a getenv on another thread in a multi-threaded serve; the state lock covers only this lib; designer to weigh and record. FIX-FORWARD: packages/libs/OnnxRuntimeLib/rust/src/initialize.rs:35 sev 2 (OnnxRuntimeLib) other: the telemetry-off proof is macOS only; whether the Windows and Linux ONNX Runtime builds honour ORT_DISABLE_TELEMETRY needs a gammaAI run and a Linux run (rule 18). FIX-FORWARD: packages/libs/OnnxRuntimeLib/rust/src/initialize_with_tests.rs:1 sev 3 (OnnxRuntimeLib) test: the file is marked zit but the runner files library tests as unit; decide where tests that fake the zone's own EnvironmentBuild belong.

## 3.3.0 -- 2026-12-28

- qknxourlyzvkkzpxtnltxpylyqvxokuw: fix(OnnxRuntimeLib): disable_telemetry_at_program_start() sets ORT_DISABLE_TELEMETRY=1 for main before any thread starts; initialize reads the variable and writes 1 only when it does not already read 1, keeping with_telemetry(false); a real-environment assertion after a real initialize; zit marker dropped on initialize_with_tests.rs; INTERFACE and AGENTS.md follow (orl-ff-telemetry-program-start, designer #101686, ADR 0322 on zone/orc).
- konzouuzqwpklwwottvzzvqmnszxokoy: land konzouuzqwpklwwottvzzvqmnszxokoy (orc)
