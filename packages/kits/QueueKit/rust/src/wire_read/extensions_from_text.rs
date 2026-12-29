// extensions_from_text: extensions JSON text read by the wire rule.

use serde::de::DeserializeSeed;
use serde_json::{Map, Value};

use super::{scan, ExtSeed, MAX_NESTING};

/// Extensions JSON text read by `read_extensions`' rules, the object itself
/// at coding path `object_path`. A job file's extensions sit at 1; a stored
/// PersistenceKit row's extensions text is decoded as the whole document, so
/// they sit at 0.
pub(crate) fn extensions_from_text(text: &str, object_path: usize)
    -> Result<Map<String, Value>, serde_json::Error>
{
    use serde::de::Error;
    let scanned = scan(text.as_bytes(), MAX_NESTING, true)?;
    let mut de = serde_json::Deserializer::from_str(text);
    let mut value = ExtSeed { path: object_path }.deserialize(&mut de)?;
    de.end()?;
    // An integer-written `-0` is the integer 0; serde_json visited it as -0.0. `scan` and ExtSeed keep the same first
    // of duplicate keys, so each recorded path names a value ExtSeed built.
    scanned.rewrite_negative_zeros(&mut value);
    match value {
        Value::Object(m) => Ok(m),
        _ => Err(serde_json::Error::custom("non-object 'extensions'")),
    }
}
