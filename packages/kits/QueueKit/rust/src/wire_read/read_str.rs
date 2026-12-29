// read_str: a string member of a job file.

use serde_json::value::RawValue;

/// A string member: anything else, or a lone surrogate, is refused.
pub(crate) fn read_str(raw: Option<&RawValue>, field: &str) -> Result<String, serde_json::Error> {
    use serde::de::Error;
    let raw = raw.ok_or_else(|| serde_json::Error::custom(format!("missing '{field}'")))?;
    serde_json::from_str::<String>(raw.get())
        .map_err(|_| serde_json::Error::custom(format!("non-string '{field}'")))
}
