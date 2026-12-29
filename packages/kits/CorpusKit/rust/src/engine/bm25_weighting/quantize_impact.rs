use crate::engine::inverted_index::QUANT_SCALE;

pub fn quantize_impact(value: f64) -> i32 {
    if value.is_nan() {
        return 0;
    }
    if value.is_infinite() {
        return if value > 0.0 { i32::MAX } else { i32::MIN };
    }
    (value * f64::from(QUANT_SCALE)).round_ties_even()
        .clamp(f64::from(i32::MIN), f64::from(i32::MAX)) as i32
}
