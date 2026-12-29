// read_extensions: a job file's `extensions` member.

use serde_json::value::RawValue;
use serde_json::{Map, Value};

use super::extensions_from_text;

/// The `extensions` member, read as `[String: CodableValue]`:
/// an object, the first of duplicate keys kept, every key and string free of
/// lone surrogates, an integer beyond i64 read as a Double (refused beyond
/// Double's range, as serde_json does), NaN and Infinity refused (they are
/// not JSON), and no value at a coding path longer than `MAX_EXTENSION_PATH`.
/// In a job file the extensions object sits at path 1.
pub(crate) fn read_extensions(raw: Option<&RawValue>) -> Result<Map<String, Value>, serde_json::Error> {
    use serde::de::Error;
    let raw = raw.ok_or_else(|| serde_json::Error::custom("missing 'extensions'"))?;
    extensions_from_text(raw.get(), 1)
}
