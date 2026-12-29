/// Narrows an untrusted `server.*` sample value to the payload's `i64` count.
/// Rust's float-to-int `as` saturates: NaN gives 0, +inf and values above
/// `i64::MAX` give `i64::MAX`, -inf and values below `i64::MIN` give `i64::MIN`,
/// and finite values truncate toward zero. The Swift twin is
/// `Double.clampedInt(rounding: .towardZero, in: Int.min...Int.max)` in
/// Sources/MootManager/Double+ClampedInt.swift.
pub(super) fn server_count(value: f64) -> i64 {
    value as i64
}
