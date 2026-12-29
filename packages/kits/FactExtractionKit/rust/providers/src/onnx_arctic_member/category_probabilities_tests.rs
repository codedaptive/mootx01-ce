// codechi:test rit
use super::*;

#[test]
fn category_probabilities_is_the_tempered_sigmoid_of_the_columns() {
    let rows: [(&str, Vec<f32>, Range<usize>, f64, Result<Vec<f64>, RuntimeFailure>); 6] = [
        ("columns 1..4 at T 2", vec![f32::NAN, 0.0, 2.197_224_6, -2.197_224_6, 9.0], 1..4, 2.0, Ok(vec![0.5, 0.75, 0.25])),
        ("T 1", vec![0.0, 1.098_612_3], 0..2, 1.0, Ok(vec![0.5, 0.75])),
        ("empty columns", vec![1.0], 1..1, 1.0, Ok(vec![])),
        ("NaN in the columns", vec![0.0, f32::NAN], 0..2, 1.0, Err(RuntimeFailure::InferenceFailed)),
        ("infinity in the columns", vec![f32::INFINITY], 0..1, 1.0, Err(RuntimeFailure::InferenceFailed)),
        ("columns past the logits", vec![0.0, 0.0], 0..3, 1.0, Err(RuntimeFailure::InferenceFailed)),
    ];
    for (case, logits, columns, temperature, expected) in rows {
        let got = category_probabilities(&logits, columns, temperature);
        match (got, expected) {
            (Ok(got), Ok(expected)) => {
                assert_eq!(got.len(), expected.len(), "{case}");
                for (value, want) in got.iter().zip(&expected) {
                    assert!((value - want).abs() < 1e-6, "{case}: {value} != {want}");
                }
            }
            (got, expected) => assert_eq!(got, expected, "{case}"),
        }
    }
}
