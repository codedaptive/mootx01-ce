use std::path::{Path, PathBuf};

use super::payload_file_outcome::PayloadFileOutcome;
use super::place_payload_file::place_payload_file;

pub(super) const FILE_NAME: &str = "models.json";

pub fn place(models_dir: &Path, payload_dirs: &[PathBuf]) -> PayloadFileOutcome {
    let share = |dir: &Path| dir.parent().unwrap_or(dir).to_path_buf();
    let payload_shares: Vec<PathBuf> = payload_dirs.iter().map(|dir| share(dir)).collect();
    place_payload_file(&share(models_dir), FILE_NAME, "models-json", &payload_shares)
}
