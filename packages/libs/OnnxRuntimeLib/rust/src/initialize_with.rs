use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

use crate::checked_library_path::checked_library_path;
use crate::environment_build::EnvironmentBuild;
use crate::runtime_state::RuntimeState;
use crate::telemetry_off_environment_key::TELEMETRY_OFF_ENVIRONMENT_KEY;
use crate::telemetry_off_value::TELEMETRY_OFF_VALUE;
use crate::{OnnxRuntimeError, LIBRARY_PATH_ENVIRONMENT_KEY};

pub(crate) fn initialize_with<B: EnvironmentBuild>(
    state: &mut RuntimeState,
    path: Option<&Path>,
    resolve: impl FnOnce(&Path) -> Option<PathBuf>,
    read_environment: impl FnOnce(&str) -> Option<OsString>,
    set_environment: impl FnOnce(&str, &str),
    make_builder: impl FnOnce(&str) -> B,
) -> Result<PathBuf, OnnxRuntimeError> {
    if let (None, Some(loaded)) = (path, &state.loaded) {
        return Ok(loaded.clone());
    }
    let requested = match path {
        Some(path) => path.to_path_buf(),
        None => match &state.configured {
            Some(configured) => configured.clone(),
            None => environment_library_path(std::env::var_os(LIBRARY_PATH_ENVIRONMENT_KEY))
                .ok_or(OnnxRuntimeError::NoLibraryPath)?,
        },
    };
    let canonical = resolve(&requested).ok_or_else(|| OnnxRuntimeError::LibraryNotFound(requested.clone()))?;
    let library = checked_library_path(&canonical)?;
    if let Some(refused) = &state.refused {
        return Err(OnnxRuntimeError::LoadFailed(refused.clone()));
    }
    if let Some(loaded) = &state.loaded {
        return if *loaded == canonical {
            Ok(canonical)
        } else {
            Err(OnnxRuntimeError::AlreadyLoadedFrom { loaded: loaded.clone(), requested: canonical })
        };
    }
    if read_environment(TELEMETRY_OFF_ENVIRONMENT_KEY).as_deref() != Some(OsStr::new(TELEMETRY_OFF_VALUE)) {
        set_environment(TELEMETRY_OFF_ENVIRONMENT_KEY, TELEMETRY_OFF_VALUE);
    }
    let committed =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| commit_environment(make_builder(library))));
    match committed {
        Ok(Ok(true)) => {
            state.loaded = Some(canonical.clone());
            Ok(canonical)
        }
        _ => {
            state.refused.get_or_insert_with(|| canonical.clone());
            Err(OnnxRuntimeError::LoadFailed(canonical))
        }
    }
}

fn environment_library_path(value: Option<OsString>) -> Option<PathBuf> {
    value.filter(|value| !value.is_empty()).map(PathBuf::from)
}

fn commit_environment<B: EnvironmentBuild>(builder: B) -> ort::Result<bool> {
    builder.with_telemetry(false).commit()
}

#[cfg(test)]
#[path = "initialize_with_tests.rs"]
mod tests;
