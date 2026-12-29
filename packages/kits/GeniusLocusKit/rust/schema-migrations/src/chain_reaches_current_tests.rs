// codechi:test zut
use crate::chain_reaches_current;
use genius_locus_kit::estate_format::EstateFormatVersion as V;

#[test]
fn chain_reaches_current_answers_every_hop_set() {
    let full = [
        V::V1_0, V::V1_4, V::V1_5, V::V1_6, V::V1_7, V::V1_8, V::V1_9, V::V1_10,
        V::V1_11, V::V1_12, V::V1_13, V::V1_14, V::V1_15, V::V1_16, V::V1_17, V::V1_18,
    ];
    let missing_1_18 = [
        V::V1_0, V::V1_4, V::V1_5, V::V1_6, V::V1_7, V::V1_8, V::V1_9, V::V1_10,
        V::V1_11, V::V1_12, V::V1_13, V::V1_14, V::V1_15, V::V1_16, V::V1_17,
    ];
    let from_1_4 = [
        V::V1_4, V::V1_5, V::V1_6, V::V1_7, V::V1_8, V::V1_9, V::V1_10,
        V::V1_11, V::V1_12, V::V1_13, V::V1_14, V::V1_15, V::V1_16, V::V1_17, V::V1_18,
    ];
    let from_1_11 = [V::V1_11, V::V1_12, V::V1_13, V::V1_14, V::V1_15, V::V1_16, V::V1_17, V::V1_18];
    let from_1_11_to_1_17 = [V::V1_11, V::V1_12, V::V1_13, V::V1_14, V::V1_15, V::V1_16, V::V1_17];
    let from_1_11_plus_1_0 = [
        V::V1_0, V::V1_11, V::V1_12, V::V1_13, V::V1_14, V::V1_15, V::V1_16, V::V1_17, V::V1_18,
    ];
    let before_current = V { major: V::CURRENT.major, minor: V::CURRENT.minor - 1 };
    let rows: [(&str, Option<V>, &[V], bool); 11] = [
        ("full set, floor 1.0", Some(V::V1_0), &full, true),
        ("no floor", None, &full, false),
        ("gapped 1.0 and 1.18, floor 1.0", Some(V::V1_0), &[V::V1_0, V::V1_18], false),
        ("floor 1.0 missing only 1.18", Some(V::V1_0), &missing_1_18, false),
        ("floor 1.1 with 1.4 to 1.18", Some(V::V1_1), &from_1_4, true),
        ("floor 1.11 with 1.11 to 1.18", Some(V::V1_11), &from_1_11, true),
        ("floor 1.11 with 1.11 to 1.17", Some(V::V1_11), &from_1_11_to_1_17, false),
        ("floor 1.11 with 1.11 to 1.18 plus 1.0", Some(V::V1_11), &from_1_11_plus_1_0, true),
        ("floor 1.11 missing its own hop", Some(V::V1_11), &from_1_11[1..], false),
        ("floor one below CURRENT with no hops", Some(before_current), &[], false),
        ("floor one below CURRENT with its hop", Some(before_current), &[before_current], true),
    ];
    for (name, floor, hops, expected) in rows {
        assert_eq!(chain_reaches_current(floor, hops), expected, "{name}");
    }
}
