// codechi:test zut
//! `holds_live_vector`: live, bit-exact matches only.

use super::*;

#[test]
fn holds_live_vector_matches_only_a_live_bit_identical_vector() {
    let mut index = make_index();
    for (item, vector) in [
        ("kept", v3(1.0, 2.0, 3.0)),
        ("zero", v3(0.0, 1.0, 0.0)),
        ("gone", v3(4.0, 5.0, 6.0)),
        ("upserted", v3(1.0, 0.0, 0.0)),
        ("upserted", v3(0.0, 0.0, 1.0)),
    ] {
        index.insert(item.to_string(), "m".to_string(), vector);
    }
    index.tombstone("gone");

    let cases: [(&str, &str, Vec<f32>, bool); 9] = [
        ("same item, same bits", "kept", v3(1.0, 2.0, 3.0), true),
        ("same item, different vector", "kept", v3(1.0, 2.0, 4.0), false),
        ("-0.0 against a stored 0.0", "zero", v3(-0.0, 1.0, 0.0), false),
        ("absent item", "absent", v3(1.0, 2.0, 3.0), false),
        ("tombstoned item", "gone", v3(4.0, 5.0, 6.0), false),
        ("new vector after a re-insert", "upserted", v3(0.0, 0.0, 1.0), true),
        ("old vector after a re-insert", "upserted", v3(1.0, 0.0, 0.0), false),
        ("shorter vector", "kept", vec![1.0, 2.0], false),
        ("longer vector", "kept", vec![1.0, 2.0, 3.0, 0.0], false),
    ];
    let failures: Vec<String> = cases
        .iter()
        .filter(|(_, item, vector, expected)| index.holds_live_vector(item, vector) != *expected)
        .map(|(name, _, _, expected)| format!("{name}: expected {expected}"))
        .collect();
    assert!(failures.is_empty(), "failed cases: {failures:#?}");
}
