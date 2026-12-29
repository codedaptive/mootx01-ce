// codechi:test zit
// Tests of the span stage's score.

use super::{score, SpanRerankInput, SpanRerankVector};
use std::collections::HashMap;

#[test]
fn span_score_carries_row_content_version() {
    let head = [SpanRerankInput {
        item_id: "item".into(),
        bm25_rank: 1,
    }];
    let rows = HashMap::from([(
        "item".into(),
        vec![SpanRerankVector {
            index: 0,
            int8: vec![1],
            scale: 1.0,
            start_word: 1,
            end_word: 2,
            content_version: "abc".into(),
        }],
    )]);

    let hits = score(&head, &[1.0], &rows);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].content_version, "abc");
}
