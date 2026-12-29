// codechi:test zit
use super::standalone_output_columns;
use crate::arctic_selector::ArcticHead;
use crate::{ArcticMemberOutput, ArcticMemberOutputHead};
use std::collections::BTreeMap;

fn heads() -> BTreeMap<String, ArcticHead> {
    let head = |labels: &[&str], kind: &str| ArcticHead { labels: labels.iter().map(|l| l.to_string()).collect(), kind: kind.into() };
    BTreeMap::from([
        ("categories".to_string(), head(&["age", "birthday"], "multilabel")),
        ("followup".to_string(), head(&["no", "yes", "maybe"], "categorical")),
        ("variant__birthday".to_string(), head(&["day", "month"], "multilabel")),
    ])
}

fn output(width: i64, entries: &[(&str, i64, [i64; 2])]) -> ArcticMemberOutput {
    ArcticMemberOutput {
        name: "logits".into(),
        width,
        heads: entries.iter().map(|&(name, width, columns)| ArcticMemberOutputHead { name: name.into(), width, columns }).collect(),
    }
}

#[test]
fn standalone_output_columns_rows() {
    let valid = [("categories", 2, [0, 2]), ("followup", 3, [2, 5]), ("variant__birthday", 2, [5, 7])];
    let mismatch = || Err("selector output does not match its heads".to_string());
    let columns = |values: Vec<(&str, std::ops::Range<usize>)>| {
        Ok(values.into_iter().map(|(name, range)| (name.to_string(), range)).collect())
    };
    let rows = [
        ("valid", output(7, &valid), columns(vec![("categories", 0..2), ("followup", 2..5), ("variant__birthday", 5..7)])),
        ("missing", output(5, &valid[..2]), mismatch()),
        ("extra", output(8, &[valid[0], valid[1], valid[2], ("extra", 1, [7, 8])]), mismatch()),
        ("unknown name", output(5, &[valid[0], valid[1], ("extra", 2, [5, 7])]), mismatch()),
        ("duplicate", output(8, &[valid[0], valid[1], ("followup", 3, [5, 8])]), mismatch()),
        ("width != labels", output(7, &[valid[0], ("followup", 2, [2, 4]), ("variant__birthday", 2, [4, 6])]), mismatch()),
        ("gap", output(8, &[valid[0], ("followup", 3, [3, 6]), ("variant__birthday", 2, [6, 8])]), mismatch()),
        ("overlap", output(6, &[valid[0], ("followup", 3, [1, 4]), ("variant__birthday", 2, [4, 6])]), mismatch()),
        ("categories not first", output(7, &[("followup", 3, [0, 3]), ("categories", 2, [3, 5]), valid[2]]), columns(vec![("followup", 0..3), ("categories", 3..5), ("variant__birthday", 5..7)])),
        ("others out of name order", output(7, &[valid[0], ("variant__birthday", 2, [2, 4]), ("followup", 3, [4, 7])]), columns(vec![("categories", 0..2), ("variant__birthday", 2..4), ("followup", 4..7)])),
        ("last end != width", output(8, &valid), mismatch()),
        ("negative start", output(5, &[("categories", 2, [-2, 0]), ("followup", 3, [0, 3]), ("variant__birthday", 2, [3, 5])]), mismatch()),
    ];
    let mut failures = Vec::new();
    for (case, output, expected) in rows {
        let result = std::panic::catch_unwind(|| assert_eq!(standalone_output_columns(&output, &heads()), expected, "{case}"));
        if result.is_err() { failures.push(case); } else { println!("passed row: {case}"); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
