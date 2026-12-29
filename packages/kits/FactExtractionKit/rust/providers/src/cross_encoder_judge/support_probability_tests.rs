// codechi:test rit
use super::*;

const REFUSAL: &str = "cross-encoder judge: P(true) is not a probability";

#[test]
fn support_probability_is_the_shifted_softmax_at_the_support_column() {
    let rows: [(&str, Vec<f64>, usize, usize, Option<f64>); 7] = [
        ("column 3 is not read", vec![2.0, 0.0, -1.0, 9.0], 3, 0, Some(0.8437947344813395)),
        ("equal scores", vec![0.0, 0.0], 2, 1, Some(0.5)),
        ("the shift keeps a large score finite", vec![1000.0, 0.0, 0.0], 3, 0, Some(1.0)),
        ("support index past labels", vec![1.0, 2.0, 3.0], 3, 3, None),
        ("labels past the scores", vec![1.0, 2.0, 3.0, 4.0], 5, 0, None),
        ("no labels", vec![1.0], 0, 0, None),
        ("a NaN score", vec![f64::NAN, 0.0], 2, 0, None),
    ];
    for (case, scores, labels, support, expected) in rows {
        match (support_probability(&scores, labels, support), expected) {
            (Ok(p), Some(want)) => assert!((p - want).abs() < 1e-12, "{case}: {p}"),
            (Err(FactExtractionError::InferenceFailed(reason)), None) => assert_eq!(reason, REFUSAL, "{case}"),
            (other, _) => panic!("{case}: {other:?}"),
        }
    }
}
