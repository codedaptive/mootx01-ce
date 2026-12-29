use super::FactTemplateLibraryError;

pub(super) fn invalid_library(s: &str) -> FactTemplateLibraryError {
    FactTemplateLibraryError::InvalidLibrary(s.into())
}
