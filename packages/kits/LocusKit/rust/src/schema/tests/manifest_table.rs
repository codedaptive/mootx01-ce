// codechi:test zut
use super::super::*;

/// Manifest is the typed key-value table.
#[test]
fn manifest_table_shape() {
    let s = schema();
    let m = s.tables.iter().find(|t| t.name == "manifest").unwrap();
    let names: Vec<&str> = m.columns.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, vec!["key", "value"]);
    assert_eq!(m.primary_key, vec!["key".to_string()]);
}
