use super::*;

/// Test whether a field satisfies a threshold condition. Extracts the
/// field at `mask` / `shift` then compares with `op`. Per spec § 7.7:
/// "cluster membership on gradient-ordered fields, 1 instruction
/// (after AND-mask)."
///
/// `value` is in field-natural units (i.e. after `shift` is applied).
#[inline]
pub fn threshold_compare(bitmap: i64, mask: i64, shift: i32, op: ThresholdOp, value: i64) -> bool {
    // `mask` is high-aligned; width = popcount(mask). A zero mask yields field 0.
    let field = if mask == 0 {
        0
    } else {
        bit_field::extract_field(bitmap, shift as u32, bit_field::popcount(mask) as u32)
    };
    match op {
        ThresholdOp::LessThan => field < value,
        ThresholdOp::LessThanOrEqual => field <= value,
        ThresholdOp::GreaterThanOrEqual => field >= value,
    }
}
