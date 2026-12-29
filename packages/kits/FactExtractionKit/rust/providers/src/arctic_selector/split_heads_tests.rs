// codechi:test rit
use super::*;

fn scores(pairs: &[(&str, f64)]) -> Scores {
    pairs.iter().map(|&(label, value)| (label.to_string(), value)).collect()
}

fn heads(named: &[(&str, &[(&str, f64)])]) -> BTreeMap<String, Scores> {
    named.iter().map(|&(name, pairs)| (name.to_string(), scores(pairs))).collect()
}

#[test]
fn split_heads_takes_categories_and_keys_variants_by_template() {
    let rows = [
        (
            "categories, a variant head and another head",
            heads(&[
                ("categories", &[("age", 0.7), ("birthday", 0.9)]),
                ("variant__birthday", &[("day", 0.95), ("month", 0.05)]),
                ("followup", &[("yes", 0.2)]),
            ]),
            Ok((
                scores(&[("age", 0.7), ("birthday", 0.9)]),
                BTreeMap::from([("birthday".to_string(), scores(&[("day", 0.95), ("month", 0.05)]))]),
            )),
        ),
        (
            "categories alone",
            heads(&[("categories", &[("age", 0.7)])]),
            Ok((scores(&[("age", 0.7)]), BTreeMap::new())),
        ),
        (
            "no categories head",
            heads(&[("variant__birthday", &[("day", 0.95)])]),
            Err(FactExtractionError::InferenceFailed("missing categories".into())),
        ),
    ];
    for (case, input, expected) in rows {
        assert_eq!(split_heads(input), expected, "{case}");
    }
}
