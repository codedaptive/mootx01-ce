// codechi:test zut
use super::*;

#[test]
fn head_probabilities_is_stable_and_independent_per_kind() {
    let invalid = Err("invalid selector logits".to_string());
    let rows: [(&str, Vec<f32>, &str, Result<Vec<f64>, String>); 6] = [
        ("multilabel zeros", vec![0., 0.], "multilabel", Ok(vec![0.5, 0.5])),
        ("categorical large equal logits", vec![1000., 1000.], "categorical", Ok(vec![0.5, 0.5])),
        ("categorical 0 1 2", vec![0., 1., 2.], "categorical", Ok(vec![0.0900305732, 0.2447284711, 0.6652409558])),
        ("NaN", vec![f32::NAN], "multilabel", invalid.clone()),
        ("empty multilabel", vec![], "multilabel", invalid.clone()),
        ("empty categorical", vec![], "categorical", invalid),
    ];
    for (case, logits, kind, expected) in rows {
        match (head_probabilities(&logits, kind), expected) {
            (Ok(got), Ok(expected)) => {
                assert_eq!(got.len(), expected.len(), "{case}");
                for (value, want) in got.iter().zip(&expected) {
                    assert!((value - want).abs() < 1e-9, "{case}: {value} != {want}");
                }
            }
            (got, expected) => assert_eq!(got, expected, "{case}"),
        }
    }
}
