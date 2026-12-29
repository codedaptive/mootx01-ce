// calibration.rs
//
// LLM calibration curve per cookbook § 6.6.

mod default_for_llm_calibration_curve;
mod llm_calibration_curve;
mod llm_calibration_curve_impl;

pub use llm_calibration_curve::LLMCalibrationCurve;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_curve() {
        let c = LLMCalibrationCurve::new();
        assert_eq!(c.sample_count, 0);
        assert_eq!(c.actual_rate(5), None);
        assert_eq!(c.expected_calibration_error(), 0.0);
        assert_eq!(c.brier_score(), 0.0);
    }

    #[test]
    fn bucketing_and_clamping() {
        let mut c = LLMCalibrationCurve::new();
        c.observe(0.5, true);
        c.observe(0.0, true);
        c.observe(2.0, true);
        c.observe(-1.0, true);
        assert_eq!(c.sample_count, 4);
        assert_eq!(c.actual_rate(10), Some(1.0));
        assert_eq!(c.actual_rate(0), Some(1.0));
        assert_eq!(c.actual_rate(19), Some(1.0));
        assert_eq!(c.actual_rate(5), None);
    }

    #[test]
    fn midpoints() {
        assert!((LLMCalibrationCurve::midpoint(0) - 0.025).abs() < 1e-4);
        assert!((LLMCalibrationCurve::midpoint(19) - 0.975).abs() < 1e-4);
    }

    #[test]
    fn actual_rate() {
        let mut c = LLMCalibrationCurve::new();
        c.observe(0.52, true);
        c.observe(0.52, false);
        assert_eq!(c.actual_rate(10), Some(0.5));
    }

    #[test]
    fn miscalibration() {
        let mut c = LLMCalibrationCurve::new();
        for _ in 0..10 { c.observe(0.96, false); }
        assert!((c.expected_calibration_error() - 0.975).abs() < 1e-3);
        assert!((c.brier_score() - 0.975 * 0.975).abs() < 1e-3);
    }

    #[test]
    fn fractional_decay() {
        let mut c = LLMCalibrationCurve::new();
        for _ in 0..10 { c.observe(0.5, true); }
        c.decay(0.5);
        assert_eq!(c.actual_rate(10), Some(1.0));
        assert_eq!(c.sample_count, 5);
        c.decay(1.0);
        assert_eq!(c.sample_count, 5);
    }
}
