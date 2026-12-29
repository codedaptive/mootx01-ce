//! The wire name of a memory list filter.

use super::MemoryListFilter;

impl MemoryListFilter {
    pub(super) fn as_str(self) -> &'static str {
        match self {
            Self::MissingSubject => "missing_subject",
            Self::Exportable => "exportable",
        }
    }
}
