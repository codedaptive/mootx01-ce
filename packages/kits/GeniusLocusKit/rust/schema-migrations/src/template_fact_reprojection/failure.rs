// The storage-error mapping the re-projection pass and its per-row rewrite share.

use super::TemplateFactReprojectionError;

pub(super) fn failure(e: impl std::fmt::Display) -> TemplateFactReprojectionError {
    TemplateFactReprojectionError::Storage(e.to_string())
}
