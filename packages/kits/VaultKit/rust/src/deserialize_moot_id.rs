//! `deserialize_moot_id`: how the `mootID` JSON key of `NoteIR` and
//! `PalaceEnvelopePayload` decodes (S-574).

use crate::parse_hyphenated_uuid::parse_hyphenated_uuid;
use serde::de::Error;
use serde::{Deserialize, Deserializer};
use uuid::Uuid;

/// Decodes `mootID` as Swift's `decodeIfPresent(UUID.self)` does (S-574): an
/// absent key or JSON `null` is `None`; a hyphenated UUID in either case
/// decodes; any other string, including the simple, braced and urn forms
/// `Uuid::parse_str` would take, fails the whole decode.
pub(crate) fn deserialize_moot_id<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<Uuid>, D::Error> {
    match Option::<String>::deserialize(deserializer)? {
        None => Ok(None),
        Some(value) => parse_hyphenated_uuid(&value).map(Some).ok_or_else(|| {
            D::Error::custom(format!(
                "mootID {value:?} is not a UUID: only the hyphenated 8-4-4-4-12 form is accepted"
            ))
        }),
    }
}
