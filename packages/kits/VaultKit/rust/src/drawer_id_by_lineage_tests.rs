// codechi:test rit
use crate::drawer_mapping::drawer_id_by_lineage;
use crate::fixed_drawer::fixed_drawer;
use locus_kit::drawer::Drawer;
use std::collections::HashMap;
use uuid::Uuid;

fn drawer(id: &str, lineage: Uuid) -> Drawer {
    fixed_drawer(id, "content", lineage, 0)
}

#[test]
fn first_row_wins_for_repeated_lineage() {
    let lineage = Uuid::parse_str("11111111-1111-1111-1111-111111111111").unwrap();
    let rows = [drawer("first-row", lineage), drawer("second-row", lineage)];
    assert_eq!(drawer_id_by_lineage(&rows), HashMap::from([(lineage, "first-row".to_owned())]));
}

#[test]
fn distinct_lineages_map_to_their_own_rows() {
    let first = Uuid::parse_str("11111111-1111-1111-1111-111111111111").unwrap();
    let second = Uuid::parse_str("22222222-2222-2222-2222-222222222222").unwrap();
    let rows = [drawer("row-a", first), drawer("row-b", second)];
    assert_eq!(drawer_id_by_lineage(&rows), HashMap::from([
        (first, "row-a".to_owned()), (second, "row-b".to_owned()),
    ]));
}
