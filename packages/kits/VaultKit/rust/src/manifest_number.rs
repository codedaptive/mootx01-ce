//! The export manifest's number rule for its integer fields (`version`,
//! `noteCount`). Every other number keeps its source text in
//! `ManifestJsonValue::Number` and is written back exactly as read.

use crate::error::VaultKitError;
use crate::manifest_json_value::ManifestJsonValue;

/// 2^63 as an `f64`: the first value past `i64::MAX`.
const I64_LIMIT: f64 = 9_223_372_036_854_775_808.0;

impl ManifestJsonValue {
    /// The integer an integer field holds. Swift reads an integer field's number
    /// text as a `Double` and takes `Int(exactly:)`, so an integral decimal (`2.0`,
    /// `1e2`) is accepted and a number past 2^53 is read as its nearest
    /// `Double`; this reads the text the same way. Anything else is "The
    /// export manifest's `key` is not an integer".
    pub(crate) fn manifest_integer(&self, key: &str) -> Result<i64, VaultKitError> {
        let not_integer = || VaultKitError::AdapterError(format!("The export manifest's {key} is not an integer"));
        let Self::Number(text) = self else { return Err(not_integer()) };
        let number: f64 = text.parse().map_err(|_| not_integer())?;
        if number.fract() != 0.0 || !(-I64_LIMIT..I64_LIMIT).contains(&number) {
            return Err(not_integer());
        }
        // In range and integral (checked above), so the conversion is exact.
        Ok(number as i64)
    }

    /// An integer field's value, written as a plain decimal integer.
    pub(crate) fn manifest_integer_value(value: i64) -> Self {
        Self::Number(value.to_string())
    }
}
