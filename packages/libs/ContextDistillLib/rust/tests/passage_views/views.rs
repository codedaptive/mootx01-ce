// codechi:test zit
//! Oracle parity and exact partition, the oversized first group, and the zero-budget
//! refusal.

use super::support::ORACLE;

use context_distill_lib::passage_views::{build_views, order_reducer, skim};
use serde_json::Value;

#[test]
fn passage_views_frozen_python_oracle_and_exact_partition() {
    let rows: Vec<Value> = serde_json::from_str(ORACLE).unwrap();
    assert_eq!(rows.len(), 71);
    for row in rows {
        let body = row["body"].as_str().unwrap();
        let query = row["query"].as_str().unwrap();
        let pair = build_views(body, query, row["budget"].as_u64().unwrap() as usize).unwrap();
        assert_eq!(
            serde_json::to_value(&pair).unwrap(),
            row["expected"],
            "body={body:?} query={query:?}"
        );
        assert_eq!(pair.plain.full_text, body);
        if query.is_empty() {
            assert_eq!(pair.ordered.full_text, body);
        }
        for result in [pair.plain, pair.ordered] {
            let source: Vec<char> = body.chars().collect();
            let rebuilt: String = result
                .spans
                .iter()
                .flat_map(|[a, b]| source[*a..*b].iter())
                .collect();
            assert_eq!(rebuilt, result.full_text);
            let mut spans = result.spans.clone();
            spans.sort();
            let mut cursor = 0;
            for [a, b] in spans {
                assert_eq!(a, cursor);
                assert!(b > a);
                cursor = b;
            }
            assert_eq!(cursor, source.len());
            assert_eq!(
                format!("{}{}", result.text, result.continuation),
                result.full_text
            );
            assert_eq!(result.returned_bytes, result.text.len());
        }
    }
}
#[test]
fn passage_views_oversized_first_group_and_no_skipping() {
    let r = skim("é🙂\n\nsmall", "", 1, false).unwrap();
    assert_eq!(r.text, "é🙂\n\n");
    assert_eq!(r.returned_bytes, 8);
    assert!(!r.budget_honored && !r.complete);
    assert_eq!(r.continuation, "small");
    let r = skim("a\n\nlarge group\n\nx", "", 5, false).unwrap();
    assert_eq!(r.text, "a\n\n");
    assert_eq!(r.continuation, "large group\n\nx");
    assert_eq!(order_reducer("a\n\nb", "b"), "b\n\na");
}
#[test]
fn passage_views_rejects_zero_budget() {
    assert!(build_views("", "", 0).is_err());
}
