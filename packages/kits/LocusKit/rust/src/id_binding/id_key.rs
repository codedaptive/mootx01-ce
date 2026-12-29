use persistence_kit::row_key_derivation::parse_uuid_text;

use crate::drawer_fingerprint::uuid_text;

/// The comparison key for an id read from a row or supplied by a caller: the
/// uppercase form of a UUID, the text as given otherwise. Two spellings of one
/// UUID have one key.
pub fn id_key(text: &str) -> String {
    parse_uuid_text(text).map(|id| uuid_text(&id)).unwrap_or_else(|| text.to_string())
}
