---
title: OnnxRuntimeLib Interface
version: 3.3.0
status: active
date: 2026-12-28
description: "Public API surface of the onnx-runtime-lib crate: configure the library path, initialize once, read the loaded path, the refusal enum, the execution-provider lists with the call that applies one to a session, and the call that clears a graph's Core ML cache entries."
spec_type: lib
authors: MOOTx01 maintainers
relates_to:
  - docs/reference/ONNXRUNTIMELIB_SPEC.md
---

# OnnxRuntimeLib Interface

## § 1: Package layout

**Rust only:** `packages/libs/OnnxRuntimeLib/rust/` (crate
`onnx-runtime-lib`, library `onnx_runtime_lib`), `src/lib.rs`,
`src/checked_library_path.rs` (the crate-private UTF-8 guard), and the one
integration-test program `tests/main.rs` (`autotests = false`). `main`
declares the modules `tests/owner_tests.rs` (the live load test, `#[ignore]`d
by default) and `tests/refusal_tests.rs`. Each integration test (the owner
test and the four refusal tests) runs in its own child process of `main`.
The integration group also holds Windows-only programs under
`tests/integration/` (`winml_install`, `winml_provider_lists`,
`winml_session_placement`, `winml_no_catalog_gap`), one test each, which
read `ORT_DYLIB_PATH` and `MOOT_ORL_ENCODER_ONNX`; elsewhere they build
empty.
Depends on `ort = "=2.0.0-rc.10"` (`std`,
`load-dynamic`) and no other crate. On Windows only, it also loads
`Microsoft.Windows.AI.MachineLearning.dll` at run time from the folder of
the loaded ONNX Runtime library, through `LoadLibraryExW` and
`GetProcAddress`. Workspace member of the root `Cargo.toml`.

## § 2: Surface

```rust
pub const LIBRARY_PATH_ENVIRONMENT_KEY: &str = "ORT_DYLIB_PATH";

/// Name the library the process will load, before any model loads. Once a
/// runtime is loaded it has no effect on `initialize(None)`.
pub fn configure_library_path(path: impl Into<PathBuf>);

/// Load ONNX Runtime from `path`, else the configured path, else
/// ORT_DYLIB_PATH; return the canonical path it is loaded from. The same
/// path again is success; a different one is AlreadyLoadedFrom. `None` after
/// a load returns the loaded path.
pub fn initialize(path: Option<&Path>) -> Result<PathBuf, OnnxRuntimeError>;

/// Set ORT_DISABLE_TELEMETRY=1 in the process environment. Call it first in
/// `main`, before any thread starts: the only safe time to write the process
/// environment. `initialize` then reads the variable and does not write it.
pub fn disable_telemetry_at_program_start();

/// The path the runtime is loaded from, once it is.
pub fn loaded_library_path() -> Option<PathBuf>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OnnxRuntimeError {
    NoLibraryPath,
    LibraryNotFound(PathBuf),
    LibraryPathNotUtf8(PathBuf),
    AlreadyLoadedFrom { loaded: PathBuf, requested: PathBuf },
    LoadFailed(PathBuf),
    NoProviderDevice { provider: String, unit: ComputeUnit },
    NulInName(String),
    NulInPath(PathBuf),
    OrtStatus { message: String },
    NoEpDeviceAtIndex(usize),
    RuntimeNotLoaded,
    UnknownHardwareDeviceType(i32),
    CacheDirNotUtf8(PathBuf),
    CacheDirNotCreated { path: PathBuf, message: String },
    CacheDirRequired { unit: ComputeUnit },
    CacheDirNotListed { path: PathBuf, message: String },
    CacheDirNotRemoved { entries: Vec<(PathBuf, String)> },
    PlanFolderNotRead { path: PathBuf, message: String },
}
// Display: "no ONNX Runtime library: set ort_library or ORT_DYLIB_PATH",
// "ONNX Runtime library not found at <path>",
// "ONNX Runtime library path is not valid UTF-8 at <path>",
// "ONNX Runtime is loaded from <loaded>; <requested> was requested",
// "ONNX Runtime refused the library at <path>",
// "no <CPU|GPU|NPU> device for <provider>" (NeuralEngine shows as NPU),
// "NUL byte in \"<name>\"", "NUL in path <path>",
// the ORT message verbatim (OrtStatus),
// "no ep device at index <n>",
// "ONNX Runtime is not loaded: call initialize first",
// "unknown hardware device type <n>",
// "model cache directory is not valid UTF-8 at <path>",
// "model cache directory could not be created at <path>: <message>",
// "model cache directory is required for the <NPU|GPU> rung",
// "model cache directory could not be listed at <path>: <message>",
// "model cache entries could not be removed: <path>: <message>; ..."
// (one "<path>: <message>" per entry, joined with "; "),
// "model cache plan folder could not be read at <path>: <message>".
// Every variant is a refusal. Implements std::error::Error.
```

Behaviour that callers rely on:

- **Path order.** `initialize(None)` with a runtime loaded returns that
  runtime's canonical path, and reads neither the configured path nor
  `ORT_DYLIB_PATH`. Otherwise `initialize` takes the argument, else the
  configured path, else `ORT_DYLIB_PATH` when it is set and not empty; with
  none of them the result is `NoLibraryPath`. A relative path or a non-file is `LibraryNotFound`. A
  canonical path that is not valid UTF-8 is `LibraryPathNotUtf8`, because
  `ort::init_from` takes only a string; it records nothing and `ort` is not
  called. These checks run first. Then a remembered refusal returns `LoadFailed` with the
  first refused path (see Process state), and only then is the loaded state
  compared.
- **Sameness.** Paths are compared after `canonicalize()`. The returned and
  recorded path is the canonical one.
- **Refusals.** A library the binding refuses, or a loader panic (including
  the version check in § 3), is `LoadFailed`. If `commit()` returns `Ok(false)`,
  an environment was committed outside this crate, and the result is also
  `LoadFailed`. Each of these is remembered for the process (see Process
  state).
- **Telemetry.** Every program calls `disable_telemetry_at_program_start()`
  first in `main`, before it starts any thread, which sets
  `ORT_DISABLE_TELEMETRY=1` while writing the process environment is still
  safe. On the path that loads, `initialize` reads the variable under the state
  lock and sets it to `1` only when it does not already read exactly `1`
  (unset, empty, `0` or any other value is overwritten), then commits the
  environment with `with_telemetry(false)`. In a program that called
  `disable_telemetry_at_program_start`, the lazy `initialize` reads and never
  writes. ONNX Runtime reads the variable when the library loads, before its
  telemetry would start (proven on macOS; Windows and Linux are not yet
  proven). The variable stays set for the life of the process, also after a
  refused load, and child processes inherit it.
- **Process state.** The state is one process-wide mutex and cannot be
  reset. `configure_library_path` after a load does not reload anything.
  After a refused load, every later request that passes the path checks
  returns `LoadFailed` with the first refused canonical path, and `ort` is
  not called again. A different, valid library is not tried in the same
  process (SPEC § 2, I-3). Recovery needs a process restart.
- **Product caller.** AriaMcpKit's `configure_onnx_runtime_from_settings`
  calls `configure_library_path` with `recall_compression.ort_library` on the
  serve, estate host and dream runner paths, and the `mootx01` command
  dispatch calls it before it routes any command (SPEC § 6, G-1 (a)). The
  Rust `mootai serve` child calls it from the product configuration
  directory before it builds its host or answers a frame (MOOTX01_CLI_SPEC). A
  caller that passes `None` before any load gets that configured library,
  else `ORT_DYLIB_PATH` when it is set and not empty. After a load, `None`
  returns the loaded runtime
  (SPEC § 6, G-1 (b)).

## § 3: Execution-provider lists

The lists of SPEC § 8, and the one call that applies a list to a session.
Every ONNX loader takes its lists from here and keeps none of its own.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ComputeUnit { NeuralEngine, Gpu, Cpu }

/// One rung's lists for the build platform, most preferred first.
pub fn provider_lists(
    unit: ComputeUnit,
    cache_dir: Option<&Path>,
    vitisai_options: &BTreeMap<String, String>,
) -> Result<RungProviders, OnnxRuntimeError>;

#[derive(Clone, Debug)]
pub enum RungProviders {
    Lists(Vec<ProviderList>),   // never empty
    Gap(NoProviderGap),         // open no session on this rung
}

#[derive(Clone, Debug)]
pub struct ProviderList {
    pub name: &'static str,     // coreml, vitisai, qnn, openvino, directml, cuda, migraphx, cpu
    pub entry: ProviderEntry,
}

#[derive(Clone, Debug)]
pub enum ProviderEntry {
    BuiltIn(ExecutionProviderDispatch),
    WinMlPlugin(WinMlPlugin),
}

/// Opaque: only `provider_lists` makes one, after the runtime is loaded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WinMlPlugin { /* crate-private */ }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoProviderGap { pub unit: ComputeUnit }
// Display: "no neural-engine provider in this library",
// "no gpu provider in this library", "no cpu provider in this library".

/// Add one list's provider to a session builder.
pub fn apply_provider_list(builder: SessionBuilder, list: &ProviderList)
    -> Result<SessionBuilder, OnnxRuntimeError>;

/// The install's call: make the Windows ML providers ready.
pub fn install_execution_providers()
    -> Result<Vec<(&'static str, ProviderInstall)>, OnnxRuntimeError>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProviderInstall { Ready(PathBuf), NotReady, Absent, Failed(i32) }
```

Behaviour that callers rely on:

- **The cache directory first.** `provider_lists` decides the cache
  directory before anything loads. `ComputeUnit::Cpu` takes `None` or a path
  and never reads it. `NeuralEngine` and `Gpu` refuse `None`
  (`CacheDirRequired { unit }`) and a path that is not valid UTF-8
  (`CacheDirNotUtf8`), on every platform, with nothing loaded.
- **The runtime next.** `provider_lists` and `install_execution_providers`
  call `initialize(None)` and return its refusals. Nothing asks the library
  which providers it carries before it is loaded.
- **A failed query is an error.** If ONNX Runtime fails to say which
  providers it carries, `provider_lists` returns `OrtStatus`. That is never
  the gap and never a skip.
- **One rung per call.** `provider_lists` returns the SPEC § 8 lists for
  `unit` on the build platform (macOS, Windows, otherwise Linux), most
  preferred first. Each list holds one provider. It keeps only the lists
  whose provider is available: a built-in provider the loaded library
  carries, or a Windows ML plugin that is already ready. A rung with none
  left is `Gap`, a capability gap. It is not an `OnnxRuntimeError`.
- **No files.** `provider_lists` creates no directory and writes no file.
  `cache_dir` is the caller's Core ML model cache directory; `None` is
  accepted only for `ComputeUnit::Cpu`.
- **VitisAI options.** `vitisai_options` go to the VitisAI list only, as
  VitisAI provider options. A caller whose VitisAI provider needs a
  `config_file` writes that file itself and passes its path among these
  options.
- **Built-in entries** are registered `error_on_failure`. A provider that
  refuses the graph fails the list, and the caller tries the rung's next
  list.
- **Windows ML plugins (Windows only).** On Windows the VitisAI, QNN and
  OpenVINO lists come only from the Windows ML catalog. DirectML and the CPU
  provider stay built-in. Each `provider_lists` call asks the catalog for
  the path of a provider that is already ready, and never downloads. A
  provider that is missing or not ready is skipped, and so is every catalog
  provider when the catalog cannot be opened.
- **Applying a plugin.** `apply_provider_list` registers a plugin's library
  with the process environment once per process, under the catalog's
  provider name (`VitisAIExecutionProvider`, `QNNExecutionProvider`,
  `OpenVINOExecutionProvider`). It then takes the provider's first device of
  the list's unit and appends it through ONNX Runtime's
  `SessionOptionsAppendExecutionProvider_V2`, with the VitisAI options.
- **Apply errors.** `apply_provider_list` fails with `OrtStatus` when ONNX
  Runtime refuses a built-in append, a plugin registration or a plugin
  append. A plugin also fails with `RuntimeNotLoaded` (no runtime loaded:
  nothing creates an environment), `NoProviderDevice` (no device of the
  list's unit), `NulInName` or `NulInPath`, `UnknownHardwareDeviceType` (a
  device type other than CPU, GPU or NPU) or `NoEpDeviceAtIndex`. A failure
  fails the list, and the caller tries the rung's next list.
- **Install.** `install_execution_providers` asks the Windows ML catalog to
  make VitisAI, QNN and OpenVINO ready (`WinMLEpEnsureReady`); the first run
  may download them. Each provider is reported as `Ready(<library path>)`,
  `NotReady`, `Absent` or `Failed(<HRESULT>)`. Any catalog call that returns
  a failure HRESULT, `WinMLEpCatalogFindProvider` included, is
  `Failed(<HRESULT>)`. A catalog that answers with no provider and a success
  code, whether it asks for the ready state or makes the provider ready, is
  `Absent`, as is a missing catalog. A ready state the lib does not know is
  `Failed(E_UNEXPECTED)`. The start lookup skips every one of these. Off
  Windows the list is empty.

### One rung's session

```rust
pub fn open_rung_session(
    unit: ComputeUnit,
    model: &Path,
    cache_dir: Option<&Path>,
    vitisai_options: &BTreeMap<String, String>,
    configure: impl Fn(SessionBuilder) -> ort::Result<SessionBuilder>,
) -> Result<OpenedRung, RungError>;

pub fn default_cache_dir() -> Result<PathBuf, OnnxRuntimeError>;

pub fn rung_cache_dir_from_default(
    unit: ComputeUnit,
    cache: &Result<PathBuf, OnnxRuntimeError>,
) -> Result<Option<&Path>, OnnxRuntimeError>;

pub fn cached_graph_entries(cache_dir: &Path, graph: &Path) -> Result<Vec<PathBuf>, OnnxRuntimeError>;

pub fn remove_cached_graph(cache_dir: &Path, graph: &Path) -> Result<usize, OnnxRuntimeError>;

pub fn cached_entry_has_partition(entry: &Path) -> Result<bool, OnnxRuntimeError>;

pub struct OpenedRung<S = Session> { pub session: S, pub placement: &'static str }

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RungError {
    Gap(NoProviderGap),
    Providers(OnnxRuntimeError),
    Failed { unit: ComputeUnit, refusals: Vec<ListRefusal> },
}
// Display: the gap's text; the error's text;
// "no <unit> provider list opened the model: <list>: <error>; ...".
// Implements std::error::Error.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListRefusal { pub list: &'static str, pub class: ListRefusalClass, pub error: String }

/// The class of one list's refusal, read from ONNX Runtime's status code (SPEC § 8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListRefusalClass { NoSuchFile, InvalidProtobuf, InvalidGraph, Other }
```

Behaviour that callers rely on (SPEC § 8, One rung's session):

- **One rung.** `open_rung_session` takes the rung's lists from
  `provider_lists` (so it calls `initialize(None)`; a caller that names its
  own library calls `initialize(Some(..))` first). A `provider_lists` error
  is `Providers`. A rung with no provider carried is `Gap`, and no builder is
  made. The walk across rungs stays with the caller.
- **The caller's settings.** Each list gets a fresh `SessionBuilder` from
  `Session::builder()`, and `configure` runs on it before any provider
  (threads, optimisation level), so `configure` runs once per list tried. An
  error from either is that list's `ListRefusal { list, class, error }`, and
  the next list is tried.
- **The walk.** Each list's builder goes through `apply_provider_list`, then
  `commit_from_file(model)`. The first commit that succeeds returns
  `OpenedRung`, whose `placement` is the list's name. A builder, apply or
  commit error is that list's `ListRefusal { list, class, error }`, and the
  next list is tried.
  Every list is tried; when none opens, the result is
  `Failed { unit, refusals }`, one refusal per list, in order.
- **`cache_dir`** is the Core ML model cache directory. `None` is accepted
  only for `ComputeUnit::Cpu`, which never reads it. For `NeuralEngine` and
  `Gpu`, `None` is `Providers(CacheDirRequired { unit })`, and a path that is
  not UTF-8 is `Providers(CacheDirNotUtf8)`; both are refused before
  `configure` runs. Only macOS reads the directory.
- **Default cache.** `default_cache_dir` is the one Core ML model cache every
  caller and the install compile pass as `cache_dir`:
  `$HOME/Library/Caches/mootx01/onnx-coreml` on macOS when `HOME` is set and
  not empty, else the temporary directory joined `mootx01-onnx-coreml`. It
  refuses a non-UTF-8 path (`CacheDirNotUtf8`) before touching the disk, then
  creates the directory if missing (`CacheDirNotCreated { path, message }`
  when that fails).
- **A rung's directory.** `rung_cache_dir_from_default` turns
  `default_cache_dir()`'s result into the `cache_dir` one rung takes. For
  `ComputeUnit::Cpu` it is `Ok(None)`, whatever the result. For
  `NeuralEngine` and `Gpu`, a failed result is that same error
  (`CacheDirNotCreated`, `CacheDirNotUtf8`), which the caller gives as the
  rung's `Providers` error; a directory is `Ok(Some(dir))`, or
  `CacheDirNotUtf8` when its path is not UTF-8.
- **Clearing a graph's cache.** `remove_cached_graph` removes the compiled
  graph entries that ONNX Runtime's Core ML provider cached for `graph` under
  `cache_dir` (usually `default_cache_dir()`'s result), and returns how many
  it removed. It lists `cache_dir` first: a missing `cache_dir` is `Ok(0)`,
  and any other listing failure is `CacheDirNotListed { path, message }`.
  Then a `graph` path with no byte form (not UTF-8, off unix) is `Ok(0)`. An
  entry matches only when it is a real directory whose name is all ASCII
  digits and whose `model.txt` is a regular file holding exactly `graph`'s
  path bytes (raw bytes on unix, UTF-8 text elsewhere). No symlink is
  followed. An entry that cannot be read is skipped, not counted as a
  failure. Every matching entry is tried: a failed removal does not stop the
  rest. If any could not be removed, the result is
  `CacheDirNotRemoved { entries }`, naming each one with its io message, and
  the count of entries removed is not returned.
- **Listing a graph's cache.** `cached_graph_entries` lists the compiled-graph
  entries for `graph` under `cache_dir`: every directory whose name is all
  ASCII digits (symlinks are not followed) and whose `model.txt` is a regular
  file holding exactly `graph`'s path bytes. The list is sorted by path. A
  missing `cache_dir`, or a `graph` with no byte form, gives an empty list.
  Any other failure to list `cache_dir` is `CacheDirNotListed { path, message }`.
  An entry that cannot be read is skipped. `remove_cached_graph` removes
  exactly these entries.
- **An entry's partition.** `cached_entry_has_partition(entry)` is true when
  a `<non-empty digits>_static_mlprogram` child of the entry holds `model`.
  A missing `model` is not a partition. If the entry itself cannot be
  listed, it returns `PlanFolderNotRead { path: entry }` at once. A child
  that cannot be read, or a `<partition>/model` that cannot be read, is kept
  (the first one) and returned only when no partition is found. A found
  partition returns `Ok(true)` even after such a failure. `path` names what
  failed: the entry, or `<partition>/model`.

## § 4: Supported ONNX Runtime releases

The `ort` 2.0.0-rc.10 binding targets C API version 22, which is ONNX
Runtime 1.22.

- A library below 1.22 is refused (`LoadFailed`).
- 1.22.x loads.
- A library above 1.22 loads with a warning from the binding.
- Verified on macOS aarch64: 1.22.0 and 1.30.0.
- Nothing has been verified on Linux or Windows.

SPEC § 5 has the evidence. The execution-provider lists (§ 3) need the
`SessionOptionsAppendExecutionProvider_V2` and plugin-library entries of C
API version 22.
