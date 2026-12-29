use super::*;

/// True when `content` already contains our sentinel markers.
pub fn has_sentinel(content: &str) -> bool {
    content.contains(SENTINEL_BEGIN)
}
