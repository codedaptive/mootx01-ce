//! `base64_bytes`: the serde `with` module that writes a byte field as
//! standard base64 and reads it strictly, as Swift's `Codable` does for
//! `Data`. Its two functions are the one `with` module serde names.

use crate::community::decode_base64::decode_base64;
use crate::community::encode_base64::encode_base64;
use serde::de::Error;
use serde::{Deserialize, Deserializer, Serializer};

pub(super) fn serialize<S: Serializer>(bytes: &[u8], serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(&encode_base64(bytes))
}

/// A string that is not strict standard base64 (`decode_base64`) is an error.
pub(super) fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<u8>, D::Error> {
    let text = String::deserialize(deserializer)?;
    decode_base64(&text).ok_or_else(|| D::Error::custom("not standard base64"))
}

#[cfg(test)] #[path = "base64_bytes_tests.rs"] mod tests;
