/// Validated media_type values for `moot_memory_search`. Only "voice" and "image"
/// are accepted. Unknown spellings are rejected at decode with -32602.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum V2SearchMediaType { Voice, Image }
