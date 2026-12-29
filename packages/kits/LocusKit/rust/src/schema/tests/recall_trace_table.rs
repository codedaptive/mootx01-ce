// codechi:test zut
use super::super::*;

/// Recall trace primary key is `id` and it carries the documented
/// columns in the right shape.
#[test]
fn recall_trace_shape() {
    let s = schema();
    let r = s.tables.iter().find(|t| t.name == "recall_trace").unwrap();
    let names: Vec<&str> = r.columns.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(
        names,
        vec![
            "id",
            "target",
            "recalledAt",
            "score",
            "operationalBitmap",
            "door",
            "composition",
            "laneRanks",
            "ext"
        ]
    );
}
