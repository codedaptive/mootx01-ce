// delta_feature_extractor/decimal_layout.rs
//
// `decimal_layout`: shortest digits laid out as plain decimal.

/// Lays out shortest digits `d1d2...dn`, meaning `d1.d2...dn x 10^exp`, as plain decimal
/// with at least one fractional digit. Called only for 1e-4 <= |x| <= 2^53, so `exp` is
/// between -4 and 15.
pub(super) fn decimal_layout(digits: &str, exp: i32) -> String {
    if exp < 0 {
        return format!("0.{}{digits}", "0".repeat((-exp - 1) as usize));
    }
    let int_len = (exp + 1) as usize;
    let (int_digits, frac_digits) = if digits.len() > int_len {
        digits.split_at(int_len)
    } else {
        (digits, "")
    };
    let frac = if frac_digits.is_empty() { "0" } else { frac_digits };
    format!("{int_digits}{}.{frac}", "0".repeat(int_len - int_digits.len()))
}
