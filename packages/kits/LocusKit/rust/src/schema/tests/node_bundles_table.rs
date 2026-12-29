// codechi:test zut
use super::super::*;

/// Node bundles uses a three-part primary key so Bundle A and
/// Bundle B rows coexist per (wing, room).
#[test]
fn node_bundles_composite_key() {
    let s = schema();
    let nb = s.tables.iter().find(|t| t.name == "node_bundles").unwrap();
    assert_eq!(
        nb.primary_key,
        vec![
            "wing".to_string(),
            "room".to_string(),
            "bundleKind".to_string()
        ]
    );
}
