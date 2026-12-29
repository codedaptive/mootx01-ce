//! The content ceiling and the content refusals: one family of constants, kept
//! together because create, str_replace and insert apply them as one rule set.

/// The content ceiling in UTF-8 bytes. create, str_replace and insert refuse
/// resulting content above it; content of exactly this size is accepted.
pub(super) const MAX_FILE_SIZE: usize = 100 * 1024;
/// The refusal for resulting content over `MAX_FILE_SIZE`; the Swift port
/// writes the same text.
pub(super) const SIZE_CAP_REFUSAL: &str = "Error: File content exceeds maximum size of 102400 bytes";
/// The refusal for a create or str_replace whose resulting content is empty
/// (a memory file is never empty); nothing is written. The Swift port
/// writes the same text.
pub(super) const EMPTY_CONTENT_REFUSAL: &str = "Error: File content cannot be empty";
