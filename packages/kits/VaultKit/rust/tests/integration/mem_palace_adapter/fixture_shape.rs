//! The fixture palace maps to one note per row, in stable-key byte order.

use super::support::fixture_notes;

// MARK: - Deterministic shape

#[test]
fn fixture_palace_maps_all_three_stores_sorted_by_stable_key_bytes() {
    let notes = fixture_notes();
    // 5 chroma rows + 2 tunnels + 2 KG entities + 2 KG triples.
    assert_eq!(notes.len(), 11);
    let keys: Vec<&str> = notes.iter().map(|n| n.stable_source_key.as_str()).collect();
    assert_eq!(
        keys,
        vec![
            "aaaa000011112222",
            "bbbb000011112222",
            "closet_clarity_0004",
            "closet_entities_0005",
            "diary_fulcrum_0002",
            "drawer_alpha_0001",
            "drawer_min_0003",
            "fleet",
            "skippy",
            "t_fleet_works_with_skippy_0001",
            "t_minimal_0002",
        ]
    );
    let kinds: Vec<&str> = notes.iter().map(|n| n.kind.as_str()).collect();
    assert_eq!(
        kinds,
        vec![
            "tunnel",
            "tunnel",
            "closet_summary",
            "closet_summary",
            "diary_entry",
            "drawer",
            "drawer",
            "kg_entity",
            "kg_entity",
            "kg_triple",
            "kg_triple",
        ]
    );
}
