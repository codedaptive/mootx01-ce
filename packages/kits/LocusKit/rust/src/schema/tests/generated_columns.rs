// codechi:test rit
use super::super::*;

/// Drawers carries four generated columns. Must stay identical to the other port's declaration, so retrieval filter ordering matches.
#[test]
fn drawers_generated_column_names() {
    let s = schema();
    let drawers = s.tables.iter().find(|t| t.name == "drawers").unwrap();
    let names: Vec<&str> = drawers
        .generated_columns
        .iter()
        .map(|g| g.name.as_str())
        .collect();
    assert_eq!(
        names,
        vec![
            "g_state_cluster",
            "g_provenance_source",
            "g_provenance_confirmation",
            "g_operational_channel",
        ]
    );
}

/// The provenance-confirmation generated expression is
/// `(provenance >> 4) & 0x7`. Evaluating it against a synthetic
/// row exercises both the shift and the mask in one go.
#[test]
fn provenance_confirmation_expression_evaluates() {
    use std::collections::BTreeMap;
    let s = schema();
    let drawers = s.tables.iter().find(|t| t.name == "drawers").unwrap();
    let conf = drawers
        .generated_columns
        .iter()
        .find(|g| g.name == "g_provenance_confirmation")
        .unwrap();
    // bits 4–6 of provenance = 0b101 = 5. Set higher bits too so the
    // mask actually has to clear them.
    let mut row = BTreeMap::new();
    row.insert(
        "provenance".to_string(),
        TypedValue::Bitmap(0b1111_0101_0000),
    );
    // (0b1111_0101_0000 >> 4) & 0x7 = 0b1111_0101 & 0x7 = 0b101 = 5
    assert_eq!(conf.expression.evaluate(&row), 5);
}

/// The drawers state-cluster expression masks the low 6 bits of
/// `adjectiveBitmap`, the full state field. A 4-bit mask would alias
/// superseded/tombstoned onto active.
#[test]
fn state_cluster_expression_evaluates() {
    use std::collections::BTreeMap;
    let s = schema();
    let drawers = s.tables.iter().find(|t| t.name == "drawers").unwrap();
    let cluster = drawers
        .generated_columns
        .iter()
        .find(|g| g.name == "g_state_cluster")
        .unwrap();
    let mut row = BTreeMap::new();
    row.insert(
        "adjectiveBitmap".to_string(),
        TypedValue::Bitmap(0xFFFF_FFF5),
    );
    assert_eq!(cluster.expression.evaluate(&row), 0x35);
}

/// Operational channel masks the low nibble of `operationalBitmap`.
#[test]
fn operational_channel_expression_evaluates() {
    use std::collections::BTreeMap;
    let s = schema();
    let drawers = s.tables.iter().find(|t| t.name == "drawers").unwrap();
    let chan = drawers
        .generated_columns
        .iter()
        .find(|g| g.name == "g_operational_channel")
        .unwrap();
    let mut row = BTreeMap::new();
    row.insert("operationalBitmap".to_string(), TypedValue::Bitmap(0xAA));
    // 0xAA & 0xF = 0xA = 10
    assert_eq!(chan.expression.evaluate(&row), 0xA);
}

/// kg_facts carries the state-cluster generated column too.
#[test]
fn kg_facts_has_state_cluster() {
    let s = schema();
    let kg = s.tables.iter().find(|t| t.name == "kg_facts").unwrap();
    assert_eq!(kg.generated_columns.len(), 1);
    assert_eq!(kg.generated_columns[0].name, "g_state_cluster");
}

/// SQL rendering of the provenance-confirmation expression must
/// produce the SQLite-and-PostgreSQL-compatible bit-shift text.
#[test]
fn provenance_confirmation_renders_sql() {
    let s = schema();
    let drawers = s.tables.iter().find(|t| t.name == "drawers").unwrap();
    let conf = drawers
        .generated_columns
        .iter()
        .find(|g| g.name == "g_provenance_confirmation")
        .unwrap();
    assert_eq!(conf.expression.render_sql(), "((\"provenance\" >> 4) & 7)");
}
