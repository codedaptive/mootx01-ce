use std::path::{Path, PathBuf};

pub fn task_launcher_path(config_dir: &Path, task_name: &str) -> PathBuf {
    config_dir.join(format!("{task_name}.vbs"))
}

#[cfg(test)]
#[path = "task_launcher_path_tests.rs"]
mod tests;
