//! `format_float`: Swift's `String(Double)` text for CSV and S6 cells.

/// Swift String(Double) presentation for CSV and S6 (K-159).
pub(crate) fn format_float(d: f64) -> String {
    if d.is_nan() { return "nan".to_owned(); }
    let text = format!("{d:?}");
    match text.split_once('e') {
        Some((mantissa, exponent)) => {
            let exponent: i32 = exponent.parse().expect("formatted f64 exponent");
            format!("{mantissa}e{exponent:+03}")
        }
        None => text,
    }
}
