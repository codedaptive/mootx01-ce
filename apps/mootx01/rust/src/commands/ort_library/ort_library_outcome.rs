use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrtLibraryOutcome {
    Written,
    Kept,
}

impl OrtLibraryOutcome {
    pub fn line(&self, library: &Path) -> String {
        match self {
            OrtLibraryOutcome::Written => format!("recall_compression.ort_library set to {}", library.display()),
            OrtLibraryOutcome::Kept => "recall_compression.ort_library already set; left as is".into(),
        }
    }
}
