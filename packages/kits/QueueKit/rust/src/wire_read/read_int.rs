use std::ops::RangeInclusive;

use serde::de::Error;
use serde_json::value::RawValue;
use substrate_types::{decode_json_whole_number, JsonWholeNumberError};

pub(crate) fn read_int(
    raw: Option<&RawValue>,
    field: &str,
    range: RangeInclusive<i64>,
) -> Result<i64, serde_json::Error> {
    let raw = raw.ok_or_else(|| serde_json::Error::custom(format!("missing '{field}'")))?;
    let range = i128::from(*range.start())..=i128::from(*range.end());
    decode_json_whole_number(raw.get().as_bytes(), range)
        .and_then(|value| i64::try_from(value).map_err(|_| JsonWholeNumberError::OutOfRange))
        .map_err(|error| match error {
            JsonWholeNumberError::OutOfRange => {
                serde_json::Error::custom(format!("'{field}' out of range"))
            }
            other => serde_json::Error::custom(format!("'{field}' {other}")),
        })
}
