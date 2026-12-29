use serde::de::{Deserialize, Deserializer, Error};
use serde_json::value::RawValue;
use substrate_types::decode_json_whole_number;

pub(crate) fn deserialize_bytes<'de, D: Deserializer<'de>>(deserializer: D) -> Result<i64, D::Error> {
    let number = Box::<RawValue>::deserialize(deserializer)?;
    let value = decode_json_whole_number(number.get().as_bytes(), -9_007_199_254_740_992..=9_007_199_254_740_992)
        .map_err(D::Error::custom)?;
    i64::try_from(value).map_err(D::Error::custom)
}
