use serde_json::Value;

/// 9·10^15, the magnitude bound of a config integer in both ports (Swift:
/// `FactRouterConfig.integerLimit`), below 2^53 so every such integer is
/// exact as a double.
const INTEGER_LIMIT: i64 = 9 * 1_000_000_000_000_000;

/// A JSON whole number (an integer, or a float with no fraction) of
/// magnitude below `INTEGER_LIMIT`, as Swift's `FactRouterConfig.integer`
/// reads it; booleans are not numbers.
pub(crate) fn json_integer(value: Option<&Value>) -> Option<i64> {
    let number = value?.as_number()?;
    if let Some(v) = number.as_i64() {
        return (v.unsigned_abs() < INTEGER_LIMIT as u64).then_some(v);
    }
    let v = number.as_f64()?;
    (v.is_finite() && v.fract() == 0.0 && v.abs() < INTEGER_LIMIT as f64).then_some(v as i64)
}
