use std::ffi::OsStr;
use std::path::{Path, PathBuf};

pub(super) fn project_memory_dir(claude_dir: &Path, slug: impl AsRef<OsStr>) -> PathBuf {
    claude_dir.join("projects").join(slug.as_ref()).join("memory")
}
