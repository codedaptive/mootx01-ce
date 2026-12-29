// fact_confidence_floor_text.rs: the stored and shown text of a fact confidence floor.

/// The text a fact confidence floor is stored and shown as: the shortest
/// round-trip form, `0.0` and `1.0` for whole values, and below 1e-4 an
/// exponent form with at least two exponent digits (`1e-05`, `1.5e-05`),
/// where Rust's own formatting would write `1e-5`. A floor is in [0, 1], so
/// the large-value exponent form never arises.
pub fn fact_confidence_floor_text(floor: f64) -> String {
    if floor != 0.0 && floor.abs() < 1e-4 {
        let scientific = format!("{floor:e}");
        if let Some((mantissa, exponent)) = scientific.split_once('e') {
            if let Ok(exponent) = exponent.parse::<i32>() {
                let sign = if exponent < 0 { "-" } else { "+" };
                return format!("{mantissa}e{sign}{:02}", exponent.abs());
            }
        }
    }
    format!("{floor:?}")
}
