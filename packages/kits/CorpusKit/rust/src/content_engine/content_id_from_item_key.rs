// content_id_from_item_key.rs: `content_id_from_item_key` and `evidence_from_item_key`, the parse of a derived-row item key.

use super::*;

/// Parse a derived-row item key back to its canonical content ID. A
/// whole-content key contains no separator and returns itself.
pub fn content_id_from_item_key(key: &str) -> &str {
    #[cfg(feature = "standalone-passages")]
    {
        match key.find(PASSAGE_KEY_SEPARATOR) {
            Some(pos) => &key[..pos],
            None => key,
        }
    }
    #[cfg(not(feature = "standalone-passages"))]
    {
        key
    }
}

pub(super) fn evidence_from_item_key(key: &str) -> Option<CorpusEvidence> {
    #[cfg(feature = "standalone-passages")]
    {
        let parts: Vec<&str> = key.split(PASSAGE_KEY_SEPARATOR).collect();
        if parts.len() != 4 {
            return None;
        }
        Some(CorpusEvidence {
            passage_id: key.to_string(),
            utf8_start: parts[2].parse().ok()?,
            utf8_length: parts[3].parse().ok()?,
        })
    }
    #[cfg(not(feature = "standalone-passages"))]
    {
        let _ = key;
        None
    }
}
