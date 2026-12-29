use crate::env_path::env_path;
use std::path::{Path, PathBuf};

pub fn lab_folder(package_name: impl AsRef<Path>) -> Option<PathBuf> {
    env_path("MOOT_JUDGE_LAB_DIR").map(|lab| lab.join(package_name))
}
