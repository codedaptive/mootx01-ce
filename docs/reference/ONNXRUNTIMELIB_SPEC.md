---
title: OnnxRuntimeLib Specification
version: 3.3.0
status: active
date: 2026-12-28
description: "The one owner of ONNX Runtime initialization in a mootx01 process (Rust): one library, loaded once, named by the application; every ONNX seam asks it instead of initializing the runtime itself. It also holds the execution-provider lists each compute unit registers."
spec_type: lib
authors: MOOTx01 maintainers
relates_to:
  - docs/reference/ONNXRUNTIMELIB_INTERFACE.md
  - docs/reference/CORPUSKIT_SPEC.md
purpose: |
  ONNX Runtime commits one environment per process; the first commit loads
  the shared library and every later commit is ignored. Four packages run
  ONNX graphs (CorpusKit providers for the encoders, ModelRuntimeKit
  providers for LLMLingua-2, FactExtractionKit providers for the fact
  chain's models, LatticeLib providers for the lattice classifier), so a
  shared owner below them decides which library the process runs, refuses
  a second one, and holds the execution-provider lists every session
  registers (§ 8).
---

# OnnxRuntimeLib Specification

## § 1: What this package is

A foundation lib, Rust only (the Swift build runs Core AI). It holds the
process-wide state of ONNX Runtime initialization: the library path the
application configured, and the canonical path the runtime was loaded
from. It also holds the execution-provider lists a session registers for
each compute unit (§ 8), and on Windows it asks the Windows ML catalog for
the NPU providers those lists name. It depends on `ort` alone, the version
ModelRuntimeKit providers pinned (`=2.0.0-rc.10`, `load-dynamic`), and
nothing in the repo depends on it except the provider crates that run ONNX
graphs (§ 3).

## § 2: Invariants

- **I-1 One library per process.** The first successful `initialize` loads
  the library and records its canonical path. A later `initialize` with the
  same canonical path succeeds; with a different path it is refused
  (`AlreadyLoadedFrom`), the loaded runtime unchanged.
- **I-2 Named, never searched.** The path is the one passed, else the one
  the application configured (`configure_library_path`, from its
  `ort_library` setting), else `ORT_DYLIB_PATH` when it is set and not
  empty; an empty `ORT_DYLIB_PATH` counts as unset. A relative path, a path
  with no regular file, or no path at all is a refusal (`LibraryNotFound`,
  `NoLibraryPath`). So is a canonical path that is not valid UTF-8
  (`LibraryPathNotUtf8`): `ort::init_from` takes the path only as a string,
  so it gets exactly the string checked, never a lossy conversion (R-249).
  Nothing searches the system for a library. One request
  is decided before this order: a `None` request while a runtime is loaded
  returns the loaded runtime's canonical path and reads neither the
  configured path nor `ORT_DYLIB_PATH`. The loaded library cannot change, so
  an unset variable is not an error for that caller. A Windows NPU provider's
  library is not named: the process asks the Windows ML catalog for its path at
  each start (§ 8). That path is never configured, because Windows owns it and
  changes it when it updates the provider, and it is never searched for.
- **I-3 A refusal is a refusal, and it is remembered.** A library `ort` cannot load (wrong
  architecture, a missing dependency, an incompatible API version) is
  `LoadFailed`; a panic inside the loader is caught and reported the same
  way. This includes the `ort` binding's own version check, which panics
  on a library older than the release in § 5. The catch depends on the
  workspace building with unwinding panics. A `panic = "abort"` profile
  would turn this refusal into a process abort. Any other failure of the load
  (an `Err` from `commit()`, or `Ok(false)`, where something committed an
  environment outside this crate) is refused the same way. The first refused
  canonical path is remembered for the process. Every later request that passes
  the path checks (I-2) returns `LoadFailed` with that path, and `ort` is not
  called again; a different library is never tried after a refusal. No caller
  falls back to another runtime on a refusal: the model's lane is off and the
  reason is reported. This is the Rust encoder design's rule: one encoder on,
  no automatic fallback.
- **I-4 Nothing bypasses the owner.** `ort::init_from(…)` is called here
  and nowhere else in the repo, and only this crate commits an environment;
  a commit that returns
  `Ok(false)` means something bypassed the owner: the request is refused
  (`LoadFailed`) and is never recorded as the loaded path (I-3).
- **I-5 Telemetry is off (ADR 0322).** Telemetry off is product policy, held
  two ways. First, `ORT_DISABLE_TELEMETRY=1` is in the process environment
  before ONNX Runtime is loaded. The write is process-wide: it persists, it
  stands after a refused load, and child processes inherit it, all as
  intended. Every Rust program of the product that can load ONNX Runtime calls
  `disable_telemetry_at_program_start()` first thing in `main`, before it
  starts any thread, because an environment write can race a read on another
  thread. `initialize` writes the variable only when it does not already read
  `1`. So in the product, the lazy path through `initialize` reads but never
  writes, and any other caller still gets telemetry off. Second, the owner
  commits the environment with `with_telemetry(false)` before the commit.
  Status: `initialize` writes the variable on every loading path, and no
  program calls the start function yet, until OnnxRuntimeLib's order for ADR
  0322 and the program zones' calls land.

## § 3: Callers

- CorpusKit providers (`OnnxGraphSet::open`): `initialize(None)` before
  the first session, so the encoder seams run on the library the
  application named.
- ModelRuntimeKit providers (`LLMLinguaOnnxBackendFactory::initialize`):
  `initialize(Some(path))` with the factory's library, else `None`.
- FactExtractionKit providers (the ONNX judges, selector and members) and
  LatticeLib providers (the lattice classifier): `initialize` before their
  first session (FACTEXTRACTIONKIT_SPEC § The compute ladder, LATTICELIB_SPEC
  § 11).
- Every one of these registers its sessions' execution providers from § 8.
- The application (AriaMcpKit's `configure_onnx_runtime_from_settings`
  reads `recall_compression.ort_library`): `configure_library_path` once,
  before any model loads. Wired for the serve, the estate host, the dream
  runner and the `mootx01` command dispatch, which calls it before it routes
  every command (§ 6, gap G-1).

## § 4: Conformance

Tests in the crate:

- A relative or missing path is refused before any load.
- The call order: `initialize` drives the environment builder through
  `with_telemetry(false)` and then the commit, for the canonical path it
  loaded (unit test
  `initialize_with_sets_telemetry_off_variable_then_commits_through_telemetry_off`,
  through a recording builder). That `ort` itself honours the setting is proven by the
  live run, not by a unit test.
- The telemetry variable (I-5): through a recording environment writer,
  `initialize` writes `ORT_DISABLE_TELEMETRY=1` before the builder when the
  variable does not read `1`, writes nothing when it already does, and writes
  nothing on a path that loads no library. `disable_telemetry_at_program_start`
  sets the variable. The live proof that ONNX Runtime honours the variable runs
  on each platform the Rust port ships on (global rule 18).
- Unit tests pin all five `Display` texts: `AlreadyLoadedFrom` names both
  paths, `NoLibraryPath` names both settings, and `LibraryNotFound`,
  `LibraryPathNotUtf8` and `LoadFailed` name the path.
- The UTF-8 guard refuses a non-UTF-8 path with `LibraryPathNotUtf8`
  carrying that path (Unix only), and passes a UTF-8 path unchanged (unit
  tests `a_non_utf8_library_path_is_refused_by_the_guard` and
  `a_utf8_library_path_passes_the_guard_unchanged`). It is tested as a pure
  function: on macOS, the only verified platform (§ 5), APFS refuses
  non-UTF-8 file names, so no such file can be made.
- With no argument, no configured path and no `ORT_DYLIB_PATH`, or with
  `ORT_DYLIB_PATH` set but empty, the result is `NoLibraryPath`
  (`tests/refusal_tests.rs`). A set-but-empty argument or configured path is
  `LibraryNotFound` with an empty path (`tests/refusal_tests.rs`,
  `src/initialize_tests.rs`).
- Before a load, the argument takes precedence over the configured path, which
  takes precedence over `ORT_DYLIB_PATH`; configuring a path loads nothing
  (`tests/refusal_tests.rs`).
- A `None` request while a runtime is loaded returns the loaded path, and
  ignores the configured path and `ORT_DYLIB_PATH` (unit test
  `none_follows_the_loaded_runtime`).
- A refused load is remembered. Later requests that pass the path checks return
  `LoadFailed` with the first refused path, and `ort` is not called again;
  the path checks still decide first after a refusal (`tests/refusal_tests.rs`).
  Each refusal test needs no installed runtime and runs in its own child process
  of the crate's one test program (`tests/main.rs`), because the state cannot be
  reset within a process.
- The live contract (`tests/owner_tests.rs`) runs against an installed
  library: the first load; the same path again; `initialize(None)` after the
  load returns the loaded path, even with another file configured; the
  configured and explicit paths to the loaded library succeed; another
  existing file is `AlreadyLoadedFrom`; `loaded_library_path()` reports the
  loaded path.

The live test is `#[ignore]`d, so a default run reports it as ignored and does
not exercise the contract. Run it with `ORT_DYLIB_PATH` set to an installed
ONNX Runtime library, and with the ignored tests selected:

```bash
make test-onnx-live ORT_DYLIB_PATH=/abs/path/libonnxruntime.dylib
```

`make test-onnx-live` runs this crate's ignored tests through `make test-one`
with `CARGO_TEST_ARGS="-- --ignored --nocapture"`. It refuses to start (exit 2)
unless `ORT_DYLIB_PATH` is an absolute path to a file; it has no default
library and downloads nothing. `--nocapture` prints the canonical path the
library was loaded from. Run directly (without the target) with the variable
unset or naming no file, the live test fails. The tested runtime is ONNX Runtime
1.30.0 on macOS aarch64 (§ 5). No test loads a library through the environment
variable alone.

## § 5: Supported ONNX Runtime releases

The crate binds `ort = "=2.0.0-rc.10"` with `load-dynamic`. That binding is
built against ONNX Runtime C API version 22, which is release 1.22. When it
loads a library, it reads the library's `GetVersionString` and compares the
minor number with 22:

| Library minor version | Binding behaviour | Owner result |
|---|---|---|
| below 22 (1.21 and earlier) | panics: "not compatible" | `LoadFailed` |
| 22 (1.22.x) | loads | `Ok` |
| above 22 (1.23 and later) | logs a "may have compatibility issues" warning and loads | `Ok` |

Releases this crate and its callers have run against:

| Release | Platform | Evidence |
|---|---|---|
| 1.22.0 | macOS aarch64 | The LLMLingua-2 development proof (ModelRuntimeKit providers), on the `ort-sys` 2.0.0-rc.10 distribution of 1.22.0 |
| 1.30.0 | macOS aarch64 | The owner test against a real library, plus the CorpusKit ONNX graph tests (Arctic span encoder, MiniLM cross encoder) |

**Supported:** 1.22.x, which is the binding's target release. 1.30.0 is
also verified on macOS aarch64. Any other release at or above 1.22 loads but
is unverified. Releases below 1.22 are refused. No release has been verified
on Linux x86_64, Linux aarch64 or Windows.

Releases the product ships (§ 7):

| Release | Platform | Build |
|---|---|---|
| 1.30.1 | Windows x86_64 | Windows ML's core (`Microsoft.Windows.AI.MachineLearning` 2.6.93), with DirectML built in |
| 1.30.1 | Linux x86_64 | Microsoft's CUDA 13 GPU build (`onnxruntime-linux-x64-gpu_cuda13-1.30.1.tgz`) |
| 1.30.0 | Linux aarch64 | Microsoft's CPU build (`onnxruntime-linux-aarch64-1.30.0.tgz`) |

A change to the `ort` pin changes this table. The pin has to move in this
crate and in both consumer crates together.

## § 6: Known gaps, all closed

The gaps below were code defects; all are closed. The contract above stands.

- **G-1: `configure_library_path` was not called on every product path (closed 2026-10-24).** § 3
  says the application sets it from `ort_library`. R-140 ruled two fixes, and
  both are in:
  - **(b) closed 2026-10-19.** `initialize(None)` returns the loaded path once
    a runtime is loaded (§ 2, I-2). Before this, a `None` request after a load
    from `ort_library` could return `NoLibraryPath` or `AlreadyLoadedFrom`,
    and the encoder lane was off with the runtime loaded.
  - **(a) closed 2026-10-24.** `configure_onnx_runtime_from_settings` calls
    `configure_library_path` from `recall_compression.ort_library` before the
    serve, the estate host and the dream runner open an estate. The `mootx01`
    command dispatch (`apps/mootx01/rust/src/commands/mod.rs`, `dispatch`)
    makes the same call, with the configuration directory, before it routes
    any command, so estate opens without the serve host and the span-encode
    backfill's direct encoder build start with `ort_library` recorded too. A
    `None` request from CorpusKit therefore uses the application's library on
    every product path. A later serve or dream host call whose settings name
    `ort_library` replaces the recorded path until a runtime loads; recording
    a path loads nothing.
- **G-3: a refused load is remembered for the process (closed 2026-10-19).**
  The `ort` binding keeps the first path and library handle it was given, in
  once-only cells. Before this change, a later load of a different, valid
  library made the binding retry the first, refused library while this crate
  reported the new path. R-140 ruled option B: the first refused canonical
  path is remembered (§ 2, I-3). Every later request that passes the path
  checks returns `LoadFailed` with that path, and `ort` is not called. Only a
  process restart clears it. `tests/refusal_tests.rs` covers it.
- **G-2: the live load contract is not run by default (closed 2026-10-19 by
  the ignored form).** See § 4. A default run reports the live test as
  ignored. The live run is the command in § 4, and it fails rather than
  passes when `ORT_DYLIB_PATH` is unset.

## § 7: Where an installed product's library comes from

The Rust port's release archives (Linux x86_64, Linux arm64, Windows x86_64)
carry the library. Nothing else supplies one, and the rule in I-2 is
unchanged: the code never looks for a library, not even beside its own
executable.

- **The release carries it.** Each Rust archive holds one Microsoft build
  of ONNX Runtime for its platform (§ 5):
  - **Windows x86_64:** Windows ML's core, `Microsoft.Windows.AI.MachineLearning`
    2.6.93 (ONNX Runtime 1.30.1, DirectML built in). From its
    `runtimes/win-x64/native/` the release takes `onnxruntime.dll`,
    `Microsoft.Windows.AI.MachineLearning.dll` (the Windows ML catalog, § 8)
    and `DirectML.dll`.
  - **Linux x86_64:** the CUDA 13 GPU build, release 1.30.1. The release
    takes its core, shared and CUDA provider libraries and leaves out the
    TensorRT provider, which no list in § 8 registers. It ships no NVIDIA
    files: the CUDA runtime is the machine's own.
  - **Linux aarch64:** the CPU build, release 1.30.0.

  Only the runtime's shared libraries come from the upstream package. The
  import library, debug symbols, `cmake/` and `pkgconfig/` stay behind. The
  release build fetches the package from Microsoft (GitHub releases, or
  nuget.org for Windows ML) and refuses it unless its SHA-256 matches the
  value pinned in the release workflow. The licence and third-party notices
  ship in `lib/`. For Windows and Linux x86_64 they come from the pinned
  package itself; for Linux aarch64 they are kept in the repository as
  `distribution/THIRD_PARTY_RUNTIME_NOTICES.txt` and ship as
  `lib/THIRD_PARTY_RUNTIME_NOTICES.txt`. The model notices file stays for
  models only. macOS archives carry no `lib/`.
- **Where it goes.** The install puts `lib/` beside `share/`, one level
  above the binary's folder (`<prefix>/lib/`). The setting names the
  library by a file name that does not change between ONNX Runtime
  releases: `<prefix>/lib/libonnxruntime.so` on Linux and
  `<prefix>\lib\onnxruntime.dll` on Windows. If the upstream archive has no
  file by that name, the release build adds it as a link. An upgrade replaces the files
  and the setting stays right. A versioned name such as
  `libonnxruntime.so.1.30.0` would leave the setting naming a removed file
  after the next runtime release. On Windows,
  `Microsoft.Windows.AI.MachineLearning.dll` goes in `lib\` beside
  `onnxruntime.dll`, and `DirectML.dll` goes beside `mootx01.exe` and
  `mootai.exe`.
- **Windows minimums.** The Windows ML runtime needs Windows 10 build 18362
  or later. Its NPU providers need Windows 11 24H2, build 26100 or later, and
  AMD's NPU provider needs AMD's NPU driver 32.00.0203.280 or later. On an
  older machine those providers are absent, and § 8 skips them.
- **The install makes the Windows NPU providers ready.** Before it compiles
  the installed models (INSTALLER_INTERFACE, The install routine), the
  install asks the Windows ML catalog to make each NPU provider of § 8's
  Windows list ready (`WinMLEpEnsureReady`). The first time, Windows may
  download the chip maker's provider. The install reports each provider
  in one of four states: ready (with the library path the catalog gave),
  not ready, absent (the catalog answers with no provider and a success
  code, or there is no catalog beside the runtime), or failed with the
  catalog's HRESULT. Any catalog call that returns a failure HRESULT is
  failed with it, `WinMLEpCatalogFindProvider` included: Microsoft documents
  no not-found code, so a failure there cannot be read as absent. A ready
  state the lib does not know is failed with `E_UNEXPECTED`, and a provider
  name holding a NUL character, which cannot be passed to the catalog, is
  failed with `E_INVALIDARG` (0x80070057) before any catalog call. A provider that
  is not ready is reported, and the install goes on. Off Windows there is
  nothing to make ready and nothing is reported. A running process never
  makes a provider ready: it only finds one that already is (§ 8).
- **The install names it, through one writer.** `install.sh`,
  `install.ps1` and the Windows setup place `lib/` and then run
  `mootx01 models ort-library <prefix>/lib/<unversioned library>` as the
  user who ran the install. None of them edits `config.json`
  itself. The subcommand writes through MootProductIdentity's settings
  writer, so the file stays readable JSON. `mootx01 upgrade` calls
  the same routine after it places the new release's `lib/`, so an install
  made before this section works after its next upgrade. The subcommand's
  usage, lines and exit codes are in INSTALLER_INTERFACE, § The ONNX Runtime
  library setting.
- **The library is part of the compression package's identity.** The
  LLMLingua package descriptor hashes the library as its `ort-library` asset
  (MODELRUNTIMEKIT_SPEC), so the package id changes when the runtime does,
  and that is intended. The id identifies one immutable descriptor: every
  file that decides what the package computes is in it, and a runtime release
  can change token scores. The id is used only inside a process (load,
  admission, unload) and is not stored, and an upgrade restarts the process,
  so the change costs nothing.
- **When it writes.** It sets `recall_compression.ort_library` to the
  absolute path above only when no `ort_library` key exists in the
  `recall_compression` block or in any of its profiles. An existing key is
  left alone, whatever its value, an empty one included, with one
  exception on Windows: every value, in the block or in any of its profiles,
  that names the library of an earlier `%LOCALAPPDATA%\Programs` install is
  re-pointed to the path above, where it stands. The
  subcommand does this itself, so `install.ps1`, the Windows setup and
  `mootx01 upgrade` all get it by running it (INSTALLER_INTERFACE, The
  installed share, An earlier Windows install). An archive with no `lib/`
  writes nothing. A `config.json` that MootProductIdentity's writer refuses
  as unreadable (MOOTPRODUCTIDENTITY_SPEC § 5.4, B-8a) is left unchanged and
  the subcommand fails with `config.json is unreadable`, exit 1
  (INSTALLER_INTERFACE, The ONNX Runtime library setting).
- **No library, no lane.** An install that has no library and no
  `ort_library` setting gets `NoLibraryPath`, and its ONNX lanes are off
  with that reason (I-3). The application does not download a library.
- **A provider that ends the process cannot be passed.** A provider can end
  the process while it compiles a graph: one VitisAI 1.9.0 compile of the
  J-v23 judge ended with an access violation (0xC0000005), and two later
  compiles of the same model on the same machine finished, whole on the
  NPU. When it happens, the process that dies is the
  model's own mootai child, and the daemon restarts that model one unit
  lower for the same run, with no other model touched (MODELRUNTIMEKIT_SPEC
  § The model worker program; ADR 0054). Until one child per model is
  built, the one shared child dies with every request in flight, and the
  model is not moved down.

§ 5 lists the platforms each release has been verified on. A platform is
added to it once a stock install there has loaded the shipped library.

## § 8: The execution-provider lists

This lib holds the execution-provider lists a Rust ONNX session registers
for each compute unit, per platform, most preferred first (ADR 0052). They
live here and nowhere else: every ONNX loader (§ 3) opens the session of
the rung it is loading through this lib (below; MODELRUNTIMEKIT_SPEC § The
compute ladder, **Rust ONNX sessions**) and keeps no list of its own.

| Platform | NPU (`neural-engine` rung) | GPU rung | CPU rung |
|---|---|---|---|
| macOS | Core ML with `MLProgram`, `CPUAndNeuralEngine`, static input shapes and the lib's model cache directory (below) | Core ML with `CPUAndGPU` and the same options | the CPU provider alone |
| Windows | VitisAI, then QNN, then OpenVINO on its NPU device, each from the Windows ML catalog | DirectML | the CPU provider alone |
| Linux | VitisAI, then OpenVINO on its NPU device | CUDA, then MIGraphX | the CPU provider alone |

- A provider listed under a unit runs the graph on that unit, so the
  placement a caller records for a session is the unit of the rung it
  opened. The name of the list it opened on names the provider, never the
  unit: on macOS the NPU rung and the GPU rung both open on the list
  `coreml`, and only the unit tells them apart. The placement record
  carries no list name (MODELRUNTIMEKIT_SPEC § The compute ladder); a seam
  that reports a provider reports this name (GENIUSLOCUSKIT_SPEC, the serve
  line; ADR 0061, 0075). Core ML's `All` is never requested: it places
  these graphs on the GPU, measured slower than the engine.
- **One model cache directory.** The lib names the one directory Core ML
  keeps its compiled plans in (`default_cache_dir`):
  `$HOME/Library/Caches/mootx01/onnx-coreml` on macOS when `HOME` is set
  and not empty, otherwise `mootx01-onnx-coreml` in the system's temporary
  directory. It creates the directory when it is missing, and refuses one
  whose path is not UTF-8 (`CacheDirNotUtf8`) or that it cannot create
  (`CacheDirNotCreated`, with the path and the system's message). Every
  Rust ONNX loader (§ 3), and so the install's compile through them
  (INSTALLER_INTERFACE, The install routine), passes it as the cache
  directory of the NPU and GPU rungs: the install and a load at use read one
  cache. No loader keeps a directory of its own (ADR 0073). A loader turns
  `default_cache_dir`'s result into each rung's directory through one public
  function of this lib, `rung_cache_dir_from_default(unit, result)`. The CPU
  rung takes none, whatever the result (below). The NPU and GPU rungs take
  the directory; when `default_cache_dir` failed, each fails with that error
  (`CacheDirNotUtf8`, `CacheDirNotCreated`) as the rung's providers error, so
  the rung's reason says why the directory could not be had, never
  `CacheDirRequired` (ADR 0126). Every Rust ONNX loader takes its rungs'
  directories through it (ADR 0131).
- **The CPU rung takes no cache directory.** A rung's session and its lists
  (below) take the cache directory as optional. The CPU rung ignores it and
  is opened with none, so an error from `default_cache_dir`
  (`CacheDirNotUtf8`, `CacheDirNotCreated`) never fails a CPU load. An NPU
  or GPU rung with none is `CacheDirRequired`
  (`model cache directory is required for the <unit> rung`) (ADR 0095).
- **A plan folder.** ONNX Runtime's Core ML provider keeps each graph it
  compiled in a plan folder of the model cache directory: a folder whose
  name is a number, holding a `model.txt` file whose contents are exactly
  the graph's path, and one `<number>_static_mlprogram` folder for each
  partition it compiled, holding that partition's compiled `model`. The
  provider writes this layout; the lib and its callers only read it and
  remove it. A graph's plan is in place when a plan folder names the graph
  and holds at least one compiled partition. A plan folder that names the
  graph and cannot be listed makes the graph's entry unreadable, unless
  another plan folder holds a compiled partition (ModelRuntimeKit's
  `onnx_compiled_entry`, which reads Core ML's entry through `coreml_entry`;
  MODELRUNTIMEKIT_SPEC § The compute ladder, Rust ONNX sessions). A plan
  folder that cannot be listed is `PlanFolderNotRead` (its path and the
  system's message). A partition folder or its `model` that cannot be read
  is kept, the first such failure only, and returned only when no partition
  is found; a missing entry is no failure, and a found partition wins over
  any failure. Status: not built; the code is on its zone, not yet on
  develop. The
  removal below counts the same folders, so a plan the entry read finds is
  one a refusal's clear removes (ADR 0098).
- **Removing one graph's plans.** `remove_cached_graph(cache_dir, graph)`
  removes from that directory every numbered plan folder whose `model.txt`
  holds exactly the graph's path: its bytes on Unix, its UTF-8 text
  elsewhere, where a path that is not UTF-8 matches nothing. It returns how
  many it removed. A missing directory removes nothing. A directory it
  cannot list is `CacheDirNotListed` (the path and the system's message).
  It tries every matching folder; when any could not be removed, it fails
  after the rest with `CacheDirNotRemoved`, naming each such folder with
  the system's message. `cached_graph_entries(cache_dir, graph)` lists
  exactly the folders `remove_cached_graph` removes, by the same rule,
  sorted by path. It is public so that ModelRuntimeKit's entry read
  (`onnx_compiled_entry`, through `coreml_entry`; A plan folder, above)
  counts exactly the folders a clear removes, and no caller reads the layout
  on its own (ADR 0126).
  ModelRuntimeKit's rung outcome calls `remove_cached_graph` for every
  session build the engine refused, in a walk or out of one, and an engine
  check clears through it a refusal it makes itself, after the session
  opened (MODELRUNTIMEKIT_SPEC § The compute ladder, Rust ONNX sessions;
  CORPUSKIT_SPEC § The Neural Engine rule; ADR 0095, ADR 0106).
- **The Windows NPU providers come from the Windows ML catalog,** as
  Microsoft documents for C. At each start the process opens the catalog
  (`WinMLEpCatalogCreate`, through the `Microsoft.Windows.AI.MachineLearning.dll`
  beside the loaded runtime, § 7) and finds each NPU provider of the Windows
  list (`WinMLEpCatalogFindProvider`). For a provider the catalog reports
  ready, it takes the library path (`WinMLEpGetLibraryPath`), registers that
  library with the process's environment once
  (`RegisterExecutionProviderLibrary`), under the catalog's own name for the
  provider (`VitisAIExecutionProvider`, `QNNExecutionProvider`,
  `OpenVINOExecutionProvider`), and appends the provider's device to a
  session through the V2 call (`GetEpDevices`,
  `SessionOptionsAppendExecutionProvider_V2`). The device is the first one
  the environment lists under that name whose hardware type is the rung's
  unit (OpenVINO offers a CPU, a GPU and an NPU device; the NPU rung takes
  the NPU one). The process never makes a provider ready
  (`WinMLEpEnsureReady` is the install's, § 7), so it never downloads one.
  A provider the catalog does not list, lists but not ready, or cannot be
  asked about (the catalog fails to open or to answer), is skipped as a
  provider the library does not carry (below); only the install reports the
  catalog's error. DirectML and the CPU provider stay built into the
  runtime on Windows.
- Each built-in list is registered `error_on_failure`. A Windows ML catalog
  provider is appended through the V2 call, which has no such flag: its list
  fails when the provider has no device of the rung's unit, or when ONNX
  Runtime refuses its registration or its append. A list whose provider the
  loaded library does not carry is skipped, and that is not a refusal
  (CORPUSKIT_SPEC § The Neural Engine rule). A list whose provider refuses
  the graph fails. Either way the rung tries its next list. On Windows and
  Linux the rung fails when it has no list left, and the model's ladder
  moves to the next unit. On macOS the NPU rung is Core ML on the engine,
  and a refused engine plan there is an engine refusal, not a failed rung:
  under the wait rule the model's load ends, nothing loads on the GPU in
  that model's child, and the model goes on GPU-first in a fresh child
  (MODELRUNTIMEKIT_SPEC § The compute ladder; § The mootai child,
  Refusals). A rung whose
  every provider the library lacks opens no session: ONNX Runtime would
  otherwise run it on its own CPU fallback under that rung's unit. It is
  recorded as a capability gap, `no <unit> provider in this library` (as
  ModelRuntimeKit's walk words a unit the port has no backend for, `no <unit> backend in this port`), which is neither
  a refusal nor an engine refusal. A rung with any provider present runs on
  what is present. Only the CPU rung runs on the CPU. A runtime that cannot
  say which providers it carries (`GetAvailableProviders` fails) is an
  error with ONNX Runtime's status, never worded as that gap.
  ModelRuntimeKit's walk counts it, like a gap, as a rung with no backend,
  so a walk that meets it on every rung ends `unavailableBackend`, with
  ONNX Runtime's status as the recorded reason (MODELRUNTIMEKIT_SPEC § The
  compute ladder, Rust ONNX sessions; ADR 0081).
- Applying a list fails with the lib's own error (`OnnxRuntimeError`), which
  names the cause: the runtime not loaded, no device of the rung's unit, a
  NUL in a provider name or a library path, a hardware type the lib does
  not know, a device index with no device, or ONNX Runtime's status. Asking
  for an NPU or GPU rung's lists refuses a missing cache directory
  (`CacheDirRequired`) or one that is not UTF-8 (`CacheDirNotUtf8`) before
  anything loads.
- **One rung's session.** The lib opens the session of one rung: it takes the
  rung's unit, the model's path, the model cache directory (above; none for
  the CPU rung), the
  caller's own session settings (threads, optimization level) and the
  model's provider options (VitisAI's, below), and walks that unit's lists
  in order by the rules above. Each list it tries starts a fresh session
  with the caller's settings applied, and a session that cannot be built
  or configured is that list's error. It returns the session with the
  name of the list it opened on, the gap, or the rung's failure with each
  list's error. The walk across rungs, and the placement it records (the
  rung's unit, first bullet), are ModelRuntimeKit's ladder walk, which
  every loader calls (MODELRUNTIMEKIT_SPEC § The compute ladder, **Rust
  ONNX sessions**; ADR 0075). Each list's error carries a class read from
  ONNX Runtime's status code where the session is built or the model is
  committed from its file: NoSuchFile (the model file is missing),
  InvalidProtobuf (the file is not a model), InvalidGraph (the model's graph
  is not valid; on the commit from the file, ONNX Runtime's FAIL whose
  message says the model has no graph, "ModelProto does not have a graph",
  is InvalidGraph too, since ONNX Runtime 1.30.0 reports a file with no
  graph, an empty one included, that way; a live test at the shipped
  runtime pins that text, so a runtime whose wording changes fails it), and
  Other for every other code. The first three are the asset's own failure:
  every unit reads the same file, so the loader classes such a rung
  assetMismatch, and a captured walk ends off on it rather than waiting on
  its compile (MODELRUNTIMEKIT_SPEC § The compute ladder; ADR 0117). A
  provider list's own refusal, which never reads the model, is Other, and
  so is an error a caller builds itself.
- Which lists can succeed depends on the library the process loaded (§ 7).
- A model package supplies provider options only to VitisAI, and only through a judge's `vitisai` block
  (FACTEXTRACTIONKIT_SPEC § The compute ladder; ADR 0053). No other provider takes options from a package.
