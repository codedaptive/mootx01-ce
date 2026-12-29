// codechi:test rit
use super::*;

#[test]
fn head_scores_splits_logits_by_head_and_rejects_malformed_output() {
    let head = |labels: &[&str], kind: &str| ArcticHead {
        labels: labels.iter().map(|label| label.to_string()).collect(),
        kind: kind.into(),
    };
    let heads = [
        ("categories".to_string(), 0..2, head(&["age", "birthday"], "multilabel")),
        ("followup".to_string(), 2..4, head(&["no", "yes"], "categorical")),
    ];
    let rows: [(&str, Vec<f32>, Result<Vec<(&str, &str, f64)>, RuntimeFailure>); 3] = [
        (
            "sigmoid on the multilabel head, softmax on the categorical head",
            vec![0.0, 2.0, 0.0, 1.0],
            Ok(vec![
                ("categories", "age", 0.5),
                ("categories", "birthday", 0.8807970779778823),
                ("followup", "no", 0.2689414213699951),
                ("followup", "yes", 0.7310585786300049),
            ]),
        ),
        ("logits one short of the width", vec![0.0, 2.0, 0.0], Err(RuntimeFailure::MalformedOutput)),
        ("a NaN in a head's columns", vec![0.0, 2.0, f32::NAN, 1.0], Err(RuntimeFailure::MalformedOutput)),
    ];
    for (case, logits, expected) in rows {
        let actual = head_scores(&logits, 4, &heads);
        match expected {
            Err(failure) => assert_eq!(actual, Err(failure), "{case}"),
            Ok(cells) => {
                let actual = actual.unwrap_or_else(|failure| panic!("{case}: {failure:?}"));
                assert_eq!(actual.values().map(BTreeMap::len).sum::<usize>(), cells.len(), "{case}");
                for (name, label, value) in cells {
                    let score = actual[name][label];
                    assert!((score - value).abs() < 1e-9, "{case}: {name}/{label} = {score}, expected {value}");
                }
            }
        }
    }
}
