use std::ffi::OsStr;
use std::path::{Path, PathBuf};

pub fn receipt_destination(env_value: Option<&OsStr>, temp_dir: &Path, default_name: &str) -> PathBuf {
    env_value.filter(|path| !path.is_empty()).map(PathBuf::from)
        .unwrap_or_else(|| temp_dir.join(default_name))
}
