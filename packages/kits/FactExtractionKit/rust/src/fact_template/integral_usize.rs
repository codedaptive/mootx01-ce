use super::integral_i64;

/// `integral_i64` for a count held as `usize`: a negative value fails to
/// decode (Swift decodes it and its validation then refuses it; either way
/// the manifest is refused).
pub fn integral_usize<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<usize, D::Error> {
    let value = integral_i64(deserializer)?;
    usize::try_from(value).map_err(|_| serde::de::Error::custom(format!("{value} is not a count")))
}
