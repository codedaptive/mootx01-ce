use super::*;

/// Why an adjective bitmap holds an undeclared access value: its sensitivity
/// field (bits 6-11) is not one of [`SENSITIVITY_TIERS`], or its trust field
/// (bits 18-23) is not one of [`TRUST_VALUES`]. `None` when both are declared.
/// The text names the field, never the value.
pub fn undeclared_access(bits: i64) -> Option<&'static str> {
    if !SENSITIVITY_TIERS.contains(&((bits >> 6) & 63)) {
        return Some("adjectiveBitmap: the sensitivity field (bits 6-11) is not one of the four tiers");
    }
    if !TRUST_VALUES.contains(&((bits >> 18) & 63)) {
        return Some("adjectiveBitmap: the trust field (bits 18-23) is not one of the declared trust values");
    }
    None
}
