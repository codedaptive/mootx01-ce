use serde::Deserialize;

/// An integer field (a template definition's `schema_version` and `bit`, and
/// the finder package's integer fields), read as Swift's `JSONDecoder` reads
/// an `Int`: a JSON integer, or an integral number written with a fraction or
/// an exponent (`2.0`, `4e0`). A non-integral number, or one outside the
/// `i64` range, fails to decode. The shared vectors are
/// `Tests/Conformance/template_integer_fields_v1.json` and the integer cases
/// of `kgf_finders_v2.json`.
pub fn integral_i64<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<i64, D::Error> {
    let number = serde_json::Number::deserialize(deserializer)?;
    if let Some(value) = number.as_i64() {
        return Ok(value);
    }
    // 2^63 as f64 is exact, so `value < 2^63` admits exactly the doubles that fit
    // an i64; a u64 above i64::MAX reaches this branch and is refused here.
    const LIMIT: f64 = 9_223_372_036_854_775_808.0;
    match number.as_f64() {
        Some(value) if value.fract() == 0.0 && value >= -LIMIT && value < LIMIT => Ok(value as i64),
        _ => Err(serde::de::Error::custom(format!("{number} is not an integer"))),
    }
}
