// codechi:test zit
// anomaly_even_length_median.rs
//
// Even-length median convention for AnomalyDetection::rolling_modified_z_score.
//
// For an even-length window, both the median and the MAD take the UPPER middle
// element of the sorted buffer (index len / 2). They do NOT average the two
// middle elements. The Swift port must use the same index so the two ports
// agree exactly.
//
// Worked vector: window [4,1,3,2], current 5.
//   sorted          = [1,2,3,4]
//   median          = sorted[4/2] = sorted[2] = 3
//   |x - 3|         = [1,2,0,1], sorted [0,1,1,2], MAD = dev[2] = 1
//   score           = 0.6745 * (5 - 3) / 1 = 1.349 (f32)
//
// The averaging conventions produce different scores on the same window, so
// the test below rejects them:
//   median averaged, MAD upper middle: median 2.5, MAD 1.5, score ~ 1.12417
//   median and MAD both averaged:      median 2.5, MAD 1.0, score ~ 1.68625
//
// The expected value is computed with the same f32 expression the source uses,
// so the comparison is exact equality, not a tolerance.

use substrate_ml::anomaly::AnomalyDetection;

// The fully averaged convention (median and MAD both averaged on even length).
// Used only as a rejection value: the score must not be near it.
const FULLY_AVERAGED_SCORE: f32 = 1.68625;

#[test]
fn even_length_window_uses_upper_middle_for_median_and_mad() {
    // This call can emit into another test's enabled Intellectus sink.
    let _guard = crate::serial::global_lock();
    let window: [f32; 4] = [4.0, 1.0, 3.0, 2.0];
    let current: f32 = 5.0;

    let score = AnomalyDetection::rolling_modified_z_score(&window, current, "estate", 0.0);

    // Upper middle: median 3, MAD 1. Same expression as anomaly/anomaly_detection_impl.rs modified_z_score.
    let expected: f32 = 0.6745_f32 * (5.0_f32 - 3.0_f32) / 1.0_f32;
    assert_eq!(score, expected,
        "even-length window must use the upper middle (median 3, MAD 1): expected {}, got {}",
        expected, score);

    assert!((score - FULLY_AVERAGED_SCORE).abs() > 1e-3,
        "score {} must not be near the fully averaged convention {} (median 2.5, MAD 1.0)",
        score, FULLY_AVERAGED_SCORE);
}
