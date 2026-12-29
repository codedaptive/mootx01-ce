use super::*;

/// An integer as Swift's `JSONDecoder` decodes an `Int`: a JSON integer in the
/// `Int64` range, or a JSON number with no fractional part in that range
/// (`1.0` is 1; `1.5` and `1e20` are refused). Used for every integer of the
/// canonical payload so both ports accept the same payloads.
pub(crate) fn swift_int<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<i64, D::Error> {
    let number = serde_json::Number::deserialize(deserializer)?;
    if let Some(value) = number.as_i64() { return Ok(value); }
    match number.as_f64() {
        // Strictly inside (-2^63, 2^63): an integer literal below Int64.min
        // reaches here as -2^63 and Swift refuses it. The stored payload's
        // integer keys never take this path: the shared shape requires a plain
        // integer literal for them (`FactCanonicalValueStore`).
        Some(value) if !number.is_u64() && value.fract() == 0.0 && value > -9_223_372_036_854_775_808.0 && value < 9_223_372_036_854_775_808.0 =>
            Ok(value as i64),
        _ => Err(serde::de::Error::custom(format!("{number} is not an Int"))),
    }
}
pub(super) fn swift_optional_int<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Option<i64>, D::Error> {
    #[derive(Deserialize)] struct Int(#[serde(deserialize_with="swift_int")] i64);
    Ok(Option::<Int>::deserialize(deserializer)?.map(|Int(value)| value))
}

fn swift_raw_value<'de, D: serde::Deserializer<'de>>(deserializer: D, field: &str, allowed: &[&str])
    -> Result<String, D::Error> {
    let value = String::deserialize(deserializer)?;
    if allowed.contains(&value.as_str()) { return Ok(value); }
    Err(serde::de::Error::custom(format!("{field} '{value}' is not one of {allowed:?}")))
}
pub(super) fn swift_value_type<'de, D: serde::Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    swift_raw_value(d, "valueType", &["text", "date"])
}
pub(super) fn swift_polarity<'de, D: serde::Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    swift_raw_value(d, "polarity", &["positive", "negative", "unknown"])
}
pub(super) fn swift_modality<'de, D: serde::Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    swift_raw_value(d, "modality", &["factual", "quoted", "hypothetical", "uncertain"])
}
pub(super) fn swift_temporal_precision<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    const PRECISIONS: [&str; 6] = ["day", "minute", "second", "monthDay", "month", "year"];
    match Option::<String>::deserialize(d)? {
        Some(value) if !PRECISIONS.contains(&value.as_str()) =>
            Err(serde::de::Error::custom(format!("temporalPrecision '{value}' is not one of {PRECISIONS:?}"))),
        other => Ok(other),
    }
}
pub(super) fn swift_proof<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<serde_json::Value>, D::Error> {
    // Fields of the `KGSourceAttributionProof` and `KGSourceAttributionSpan`
    // structs. The proof is decoded into them and kept as exactly those fields, so an
    // unknown key is dropped as Swift's decoder drops it.
    #[derive(Serialize, Deserialize)] #[serde(rename_all="camelCase")]
    struct Span { #[serde(deserialize_with="swift_int")] start: i64, #[serde(deserialize_with="swift_int")] end: i64,
        #[serde(deserialize_with="swift_int")] start_utf8_byte: i64, #[serde(deserialize_with="swift_int")] end_utf8_byte: i64 }
    #[derive(Serialize, Deserialize)] #[serde(rename_all="camelCase")]
    struct Proof { speaker: String, header_span: Span, evidence_span: Span, source_digest: String }
    Option::<Proof>::deserialize(d)?.map(|proof| serde_json::to_value(proof).map_err(serde::de::Error::custom)).transpose()
}
