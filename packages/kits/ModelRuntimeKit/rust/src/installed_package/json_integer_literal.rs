use serde_json::Value;

/// The integer `value` holds when it is a JSON integer literal that fits
/// `i64`; `None` for a float token (`2.0`, `2e0`), a boolean, a string or an
/// integer outside `i64`. The strict rule of the models manifest and the
/// install record, which serde's integer types also apply to the judge and
/// standalone Arctic selector manifests (the finder package and member
/// manifests read an integral float, by their own rule).
pub fn json_integer_literal(value: Option<&Value>) -> Option<i64> {
    match value? {
        Value::Number(number) if !number.is_f64() => number.as_i64(),
        _ => None,
    }
}
