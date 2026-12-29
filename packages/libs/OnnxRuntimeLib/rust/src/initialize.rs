use std::path::{Path, PathBuf};

use crate::initialize_with::initialize_with;
use crate::runtime_state::STATE;
use crate::OnnxRuntimeError;

/// Load ONNX Runtime from `path`, else the configured path, else
/// `ORT_DYLIB_PATH`; return the canonical path loaded. The same canonical path
/// again succeeds; after a load, a different valid path is `AlreadyLoadedFrom`.
///
/// The checks run in this order, and the first one that applies decides:
/// 1. A `None` request with a runtime loaded returns the loaded path. The
///    configured path and `ORT_DYLIB_PATH` are not read.
/// 2. The path is resolved: the argument, else the configured path, else
///    `ORT_DYLIB_PATH`. With none of them, the result is `NoLibraryPath`.
/// 3. A relative path, a non-file, or a path that fails to canonicalize is `LibraryNotFound`.
/// 4. A canonical path that does not convert to a string without loss is
///    `LibraryPathNotUtf8`; `ort` takes the path only as a string (R-249).
/// 5. A remembered refusal returns `LoadFailed` with the first refused path, and
///    `ort` is not called.
/// 6. A loaded runtime is compared by canonical path: the same path is `Ok`, any
///    other is `AlreadyLoadedFrom`.
/// 7. Otherwise, before `ort` loads the library, `initialize` reads
///    `ORT_DISABLE_TELEMETRY` and sets it to `"1"` only if it does not already
///    read `"1"`. Programs set it first with `disable_telemetry_at_program_start`,
///    so `initialize` only reads it in those programs.
///    A refusal, a loader panic, or a `commit()`
///    that returns `Ok(false)` (another environment was committed
///    first, outside this lib) is `LoadFailed` for this path, and this path
///    becomes the remembered refusal.
pub fn initialize(path: Option<&Path>) -> Result<PathBuf, OnnxRuntimeError> {
    let mut state = STATE.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    initialize_with(
        &mut state,
        path,
        resolve_on_disk,
        |key| std::env::var_os(key),
        |key, value| std::env::set_var(key, value),
        |library| ort::init_from(library),
    )
}

fn resolve_on_disk(requested: &Path) -> Option<PathBuf> {
    if !requested.is_absolute() || !requested.is_file() {
        return None;
    }
    requested.canonicalize().ok()
}

#[cfg(test)]
#[path = "initialize_tests.rs"]
mod tests;
