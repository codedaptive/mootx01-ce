use super::malformed;
use crate::error::CorpusKitResult;

pub(super) fn check_identity(identity: &str, previous: Option<&str>) -> CorpusKitResult<()> {
    // Rust string ordering and equality operate on UTF-8 bytes, without Unicode normalization.
    if identity.is_empty() || previous.is_some_and(|p| p >= identity) {
        return Err(malformed("empty, duplicate or unsorted accounting identity"));
    }
    Ok(())
}
