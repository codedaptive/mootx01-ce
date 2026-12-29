// anomaly.rs
//
// Anomaly detection per cookbook § 8.13.

mod anomaly_detection;
mod anomaly_detection_impl;

pub use anomaly_detection::AnomalyDetection;

#[cfg(test)]
mod tests {
    use super::*;

    const TOL: f32 = 1e-5;

    #[test]
    fn z_score_basic() {
        assert!((AnomalyDetection::z_score(5.0, 3.0, 2.0) - 1.0).abs() < TOL);
        assert!(AnomalyDetection::z_score(3.0, 3.0, 2.0).abs() < TOL);
    }

    #[test]
    fn z_score_zero_stddev() {
        assert_eq!(AnomalyDetection::z_score(5.0, 3.0, 0.0), 0.0);
    }

    #[test]
    fn rolling_z_score_empty_window() {
        assert_eq!(AnomalyDetection::rolling_z_score(&[], 5.0, "", 0.0), 0.0);
    }

    #[test]
    fn rolling_z_score_constant_window() {
        assert_eq!(AnomalyDetection::rolling_z_score(&[4.0, 4.0, 4.0, 4.0], 9.0, "", 0.0), 0.0);
    }

    #[test]
    fn rolling_z_score_flags_outlier() {
        let z = AnomalyDetection::rolling_z_score(&[1.0, 2.0, 3.0, 4.0, 5.0], 3.0, "", 0.0);
        assert!(z.abs() < TOL);
        let z_high = AnomalyDetection::rolling_z_score(&[1.0, 2.0, 3.0, 4.0, 5.0], 5.0, "", 0.0);
        assert!(z_high > 1.0);
    }

    #[test]
    fn modified_z_score_zero_mad() {
        assert_eq!(AnomalyDetection::modified_z_score(5.0, 3.0, 0.0), 0.0);
    }

    #[test]
    fn modified_z_score_constant() {
        let z = AnomalyDetection::modified_z_score(5.0, 3.0, 1.0);
        assert!((z - 1.349).abs() < TOL);
    }

    #[test]
    fn rolling_modified_z_score_flat() {
        assert_eq!(AnomalyDetection::rolling_modified_z_score(&[3.0, 3.0, 3.0, 3.0, 3.0], 3.0, "", 0.0), 0.0);
    }

    #[test]
    fn is_anomalous_threshold() {
        assert!(AnomalyDetection::is_anomalous(3.0, 3.0));
        assert!(AnomalyDetection::is_anomalous(-3.5, 3.0));
        assert!(!AnomalyDetection::is_anomalous(2.9, 3.0));
        assert!(AnomalyDetection::is_anomalous(1.0, 0.5));
    }
}
