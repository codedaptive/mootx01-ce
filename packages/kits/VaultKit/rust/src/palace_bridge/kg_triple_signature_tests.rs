// codechi:test zut
use super::kg_triple_signature;

#[test]
fn kg_triple_signature_is_the_four_part_key() {
    for (subject, predicate, object, anchor, expected) in [
        ("s", "p", "o", "", "1:s1:p1:o0:"),
        ("fleet", "works_with", "skippy", "drawer_alpha_0001", "5:fleet10:works_with6:skippy17:drawer_alpha_0001"),
    ] {
        assert_eq!(kg_triple_signature(subject, predicate, object, anchor), expected);
    }
}

#[test]
fn kg_triple_collision_pair_differs() {
    assert_ne!(kg_triple_signature("a\u{1F}b", "c", "d", "e"), kg_triple_signature("a", "b\u{1F}c", "d", "e"));
}

#[test]
fn kg_triple_each_part_matters() {
    let signature = kg_triple_signature("s", "p", "o", "a");
    assert_eq!(signature, kg_triple_signature("s", "p", "o", "a"));
    for (subject, predicate, object, anchor) in [
        ("t", "p", "o", "a"), ("s", "q", "o", "a"),
        ("s", "p", "x", "a"), ("s", "p", "o", "b"),
    ] {
        assert_ne!(signature, kg_triple_signature(subject, predicate, object, anchor));
    }
}
