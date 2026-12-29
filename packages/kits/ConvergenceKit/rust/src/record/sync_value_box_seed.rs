use serde::de::{self, DeserializeSeed, MapAccess, Visitor};
use serde::Deserialize;
use serde_json::value::RawValue;
use std::fmt;
use super::deserialize_timestamp_seconds::deserialize_timestamp_seconds;
use super::sync_value_array_seed::SyncValueArraySeed;
use super::sync_value_box::SyncValueBox;
use super::sync_value_box_max_array_depth::SYNC_VALUE_BOX_MAX_ARRAY_DEPTH;

/// Decode the tag at its original input position to preserve variant diagnostics.
#[derive(Deserialize)]
#[serde(variant_identifier, rename_all = "lowercase")]
enum SyncValueKind {
    Null,
    Bool,
    Int,
    Bitmap,
    Float,
    Text,
    Blob,
    Uuid,
    Timestamp,
    Json,
    Hlc,
    Fingerprint,
    Array,
}

#[derive(Deserialize)]
#[serde(field_identifier, rename_all = "lowercase")]
enum SyncValueBoxField {
    Kind,
    Payload,
    #[serde(other)]
    Ignore,
}

/// Carries the ancestor-array count into each child without decoding a whole tree.
pub(super) struct SyncValueBoxSeed {
    pub(super) array_depth: u8,
}

impl<'de> DeserializeSeed<'de> for SyncValueBoxSeed {
    type Value = SyncValueBox;

    fn deserialize<D: serde::Deserializer<'de>>(self, d: D) -> Result<Self::Value, D::Error> {
        d.deserialize_map(self)
    }
}

impl<'de> Visitor<'de> for SyncValueBoxSeed {
    type Value = SyncValueBox;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("adjacently tagged enum SyncValueBoxRaw")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut kind = None;
        let mut payload: Option<Box<RawValue>> = None;
        while let Some(field) = map.next_key::<SyncValueBoxField>()? {
            match field {
                SyncValueBoxField::Kind => {
                    if kind.is_some() {
                        return Err(de::Error::duplicate_field("kind"));
                    }
                    kind = Some(map.next_value::<SyncValueKind>()?);
                }
                SyncValueBoxField::Payload => {
                    if payload.is_some() {
                        return Err(de::Error::duplicate_field("payload"));
                    }
                    // Defer interpretation until both keys are known, retaining
                    // the exact number text even when payload precedes kind.
                    payload = Some(map.next_value()?);
                }
                SyncValueBoxField::Ignore => {
                    map.next_value::<de::IgnoredAny>()?;
                }
            }
        }
        let kind = kind.ok_or_else(|| <A::Error as de::Error>::missing_field("kind"))?;
        let payload = match payload {
            Some(payload) => payload,
            None => return match kind {
                SyncValueKind::Null => Ok(SyncValueBox::Null),
                _ => Err(de::Error::missing_field("payload")),
            },
        };
        let text = payload.get();
        let result = match kind {
            SyncValueKind::Null => serde_json::from_str::<()>(text).map(|()| SyncValueBox::Null),
            SyncValueKind::Bool => serde_json::from_str(text).map(SyncValueBox::Bool),
            SyncValueKind::Int => serde_json::from_str(text).map(SyncValueBox::Int),
            SyncValueKind::Bitmap => serde_json::from_str(text).map(SyncValueBox::Bitmap),
            SyncValueKind::Float => serde_json::from_str(text).map(SyncValueBox::Float),
            SyncValueKind::Text => serde_json::from_str(text).map(SyncValueBox::Text),
            SyncValueKind::Blob => serde_json::from_str(text).map(SyncValueBox::Blob),
            SyncValueKind::Uuid => serde_json::from_str(text).map(SyncValueBox::Uuid),
            SyncValueKind::Timestamp => deserialize_timestamp_seconds(&payload).map(SyncValueBox::Timestamp),
            SyncValueKind::Json => serde_json::from_str(text).map(SyncValueBox::Json),
            SyncValueKind::Hlc => serde_json::from_str(text).map(SyncValueBox::Hlc),
            SyncValueKind::Fingerprint => serde_json::from_str(text).map(SyncValueBox::Fingerprint),
            SyncValueKind::Array => {
                let depth = self.array_depth + 1;
                if depth > SYNC_VALUE_BOX_MAX_ARRAY_DEPTH {
                    return Err(de::Error::custom(format!(
                        "SyncValueBox array nesting depth {} exceeds maximum {}. \
                         Counted as per-record conflict; record rejected, no crash.",
                        depth, SYNC_VALUE_BOX_MAX_ARRAY_DEPTH
                    )));
                }
                SyncValueArraySeed { array_depth: depth }
                    .deserialize(&mut serde_json::Deserializer::from_str(text))
                    .map(SyncValueBox::Array)
            }
        };
        result.map_err(de::Error::custom)
    }
}
