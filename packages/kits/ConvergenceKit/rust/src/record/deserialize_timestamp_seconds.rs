use serde::de::{self, Visitor};
use serde_json::value::RawValue;
use std::fmt;
use substrate_types::{decode_json_whole_number, JsonWholeNumberError};
use super::max_timestamp_seconds::MAX_TIMESTAMP_SECONDS;

const BOUND: i128 = MAX_TIMESTAMP_SECONDS as i128;

pub(super) fn deserialize_timestamp_seconds(raw: &RawValue) -> Result<i64, serde_json::Error> {
    struct TimestampTypeVisitor;

    impl<'de> Visitor<'de> for TimestampTypeVisitor {
        type Value = i64;

        fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
            formatter.write_str("an integer timestamp in seconds within -2^53..=2^53")
        }
    }

    let text = raw.get();
    if matches!(text.as_bytes()[0], b'-' | b'0'..=b'9') {
        decode_json_whole_number(text.as_bytes(), -BOUND..=BOUND)
            .and_then(|seconds| i64::try_from(seconds).map_err(|_| JsonWholeNumberError::OutOfRange))
            .map_err(|error| de::Error::custom(refusal(error)))
    } else {
        serde::Deserializer::deserialize_any(
            &mut serde_json::Deserializer::from_str(text),
            TimestampTypeVisitor,
        )
    }
}

fn refusal(error: JsonWholeNumberError) -> &'static str {
    match error {
        JsonWholeNumberError::Malformed => "Malformed sync wire JSON",
        JsonWholeNumberError::ExponentTooLarge => "timestamp seconds exponent out of range",
        JsonWholeNumberError::Fraction => "timestamp seconds must be an integer",
        JsonWholeNumberError::OutOfRange => "timestamp seconds out of range",
    }
}
