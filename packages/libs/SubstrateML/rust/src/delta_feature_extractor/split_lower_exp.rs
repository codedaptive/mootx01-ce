// delta_feature_extractor/split_lower_exp.rs
//
// `split_lower_exp`: digits and exponent of Rust's LowerExp output.

/// Splits Rust's LowerExp output `d.ddde[-]N` into its digits, with the point removed,
/// and its exponent N.
pub(super) fn split_lower_exp(s: &str) -> (String, i32) {
    let (mantissa, exp) = s.split_once('e').expect("LowerExp output always contains 'e'");
    let digits: String = mantissa.chars().filter(|c| *c != '.').collect();
    (digits, exp.parse().expect("LowerExp exponent is a decimal integer"))
}
