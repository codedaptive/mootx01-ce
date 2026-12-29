use std::ffi::OsString;
use std::path::{Path, PathBuf};

pub(crate) fn local_app_data(home: &Path) -> PathBuf {
    local_app_data_from(std::env::var_os("LOCALAPPDATA"), home)
}

fn local_app_data_from(value: Option<OsString>, home: &Path) -> PathBuf {
    value.filter(|value| !value.to_string_lossy().trim().is_empty()).map(PathBuf::from)
        .unwrap_or_else(|| home.join("AppData").join("Local"))
}

#[cfg(test)]
#[path = "local_app_data_tests.rs"]
mod tests;
