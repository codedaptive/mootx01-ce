// codechi:test zut
use super::super::*;

/// Container fingerprints uses a composite primary key (wing, room)
/// so the wing-level roll-up row (room == "") and per-room rows
/// coexist.
#[test]
fn container_fingerprints_composite_key() {
    let s = schema();
    let cf = s
        .tables
        .iter()
        .find(|t| t.name == "container_fingerprints")
        .unwrap();
    assert_eq!(cf.primary_key, vec!["wing".to_string(), "room".to_string()]);
}
