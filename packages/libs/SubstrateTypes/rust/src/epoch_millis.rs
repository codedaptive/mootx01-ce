//! f64-seconds-to-milliseconds conversion, rounding to nearest (spec §5.13).
//!
//! An instant held as f64 epoch seconds is not exact for every millisecond,
//! so `secs * 1000.0` for a whole-millisecond instant can land a hair off the
//! integer. `(secs * 1000.0) as i64` truncates toward zero, so it lands on the
//! neighbouring millisecond: below for positive instants, above for negative
//! ones. The error is always far below half a millisecond, so rounding to
//! nearest recovers the exact millisecond, and a sub-millisecond instant goes
//! to its nearest millisecond. Rounding is pinned by the shared fixture
//! `Tests/Conformance/epoch_millis_rounding.json`. Spec §5.13 keeps separate
//! copies in FactExtractionKit and ConvergenceKit, and the SubstrateML
//! ambient-feature path keeps truncation on purpose.

/// `secs` (epoch seconds) as integer milliseconds since
/// 1970-01-01T00:00:00Z, rounded to the nearest millisecond, halves away from
/// zero (`f64::round`).
///
/// NaN returns 0 and a value past the `i64` millisecond range clamps to
/// `i64::MAX` / `i64::MIN`. The explicit branches are kept, although `as`
/// would saturate on its own, so the clamping rule is visible in the code.
pub fn epoch_millis_from_secs(secs: f64) -> i64 {
    let millis = (secs * 1000.0).round();
    if millis.is_nan() {
        return 0;
    }
    // i64::MAX as f64 is exactly 2^63, one past i64::MAX; -2^63 is i64::MIN.
    if millis >= i64::MAX as f64 {
        return i64::MAX;
    }
    if millis <= i64::MIN as f64 {
        return i64::MIN;
    }
    millis as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Cases where truncation misses the millisecond in Rust arithmetic
    /// (`(ms / 1000.0 * 1000.0) as i64`). This crate has no JSON parser, so
    /// the cases are inline; Swift's EpochMillisTests consume the shared
    /// fixture `Tests/Conformance/epoch_millis_rounding.json`.
    #[test]
    fn whole_millisecond_instants_round_trip() {
        for millis in [1_080_089_557_541_i64, -546_627_527_387, 0, 1, -1, 1_791_194_400_999] {
            assert_eq!(epoch_millis_from_secs(millis as f64 / 1000.0), millis, "{millis}");
        }
        // The fixture flags these two as landing on a neighbouring millisecond in Rust.
        assert_ne!((1_080_089_557_541_f64 / 1000.0 * 1000.0) as i64, 1_080_089_557_541);
        assert_ne!((-546_627_527_387_f64 / 1000.0 * 1000.0) as i64, -546_627_527_387);
    }

    #[test]
    fn sub_millisecond_instants_round_to_nearest() {
        assert_eq!(epoch_millis_from_secs(1_791_194_400.000_7), 1_791_194_400_001);
        assert_eq!(epoch_millis_from_secs(1_791_194_400.000_4), 1_791_194_400_000);
        assert_eq!(epoch_millis_from_secs(1_791_194_400.999_6), 1_791_194_401_000);
        assert_eq!(epoch_millis_from_secs(-0.0007), -1);
        assert_eq!(epoch_millis_from_secs(0.0004), 0);
    }

    #[test]
    fn non_finite_and_out_of_range_clamp() {
        assert_eq!(epoch_millis_from_secs(f64::NAN), 0);
        assert_eq!(epoch_millis_from_secs(f64::INFINITY), i64::MAX);
        assert_eq!(epoch_millis_from_secs(f64::NEG_INFINITY), i64::MIN);
        assert_eq!(epoch_millis_from_secs(1e17), i64::MAX);
        assert_eq!(epoch_millis_from_secs(-1e17), i64::MIN);
    }
}
