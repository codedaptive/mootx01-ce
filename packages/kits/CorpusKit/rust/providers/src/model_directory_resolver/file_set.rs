use std::path::Path;

/// One complete install of a model for one runtime: every file in `files`
/// exists and, when `graph_dir` is set, `<dir>/<graph_dir>` is a directory.
pub(super) struct FileSet {
    pub(super) files: &'static [&'static str],
    pub(super) graph_dir: Option<&'static str>,
}

impl FileSet {
    pub(super) fn is_present(&self, dir: &Path) -> bool {
        self.files.iter().all(|file| dir.join(file).exists())
            && self.graph_dir.map_or(true, |graph| dir.join(graph).is_dir())
    }
}

#[cfg(test)]
#[path = "file_set_tests.rs"]
mod tests;
