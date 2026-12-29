use super::*;
use std::path::{Path, PathBuf};

impl CorpusContentEngine {
    pub(super) fn encode_lease_dir(&self) -> Option<PathBuf> {
        match &self.storage_ref().configuration().backend {
            BackendConfiguration::Sqlite { path, .. } => {
                Some(Path::new(path).parent().unwrap_or_else(|| Path::new(".")).to_path_buf())
            }
            _ => None,
        }
    }
}
