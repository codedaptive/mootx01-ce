// passage_key_separator.rs: `PASSAGE_KEY_SEPARATOR`, the field separator of standalone passage keys.

use super::engine_constants::INDEX_UNIT_KEY_SEPARATOR;

#[cfg(feature = "standalone-passages")]
pub const PASSAGE_KEY_SEPARATOR: char = INDEX_UNIT_KEY_SEPARATOR;
