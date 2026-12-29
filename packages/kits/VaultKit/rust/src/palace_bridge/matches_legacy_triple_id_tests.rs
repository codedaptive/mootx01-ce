// codechi:test rit
use locus_kit::kg_fact::KGFact;

use super::super::legacy_kg_signatures::legacy_kg_signatures;
use super::matches_legacy_triple_id;

/// A stored fleet/works_with/<object> fact with the given drawer id and
/// foreign source key.
fn stored(object: &str, source_drawer_id: &str, foreign_source_key: &str) -> KGFact {
    let mut fact = KGFact::new("f1".into(), "fleet".into(), "works_with".into(), object.into(), source_drawer_id.into(), 0);
    fact.foreign_source_key = foreign_source_key.into();
    fact
}

#[test]
fn matches_legacy_triple_id_rows() {
    // (case, stored fact, incoming object, incoming triple id, incoming source key, expected)
    let rows = [
        ("no-key triple, stored row anchored on its id", stored("skippy", "t_1", ""), "skippy", "t_1", "", true),
        ("different object", stored("skippy", "t_1", ""), "simms", "t_1", "", false),
        ("stored row on a local drawer id", stored("skippy", "local-drawer-not-the-id", ""), "skippy", "t_1", "", false),
        ("keyed incoming triple", stored("skippy", "t_1", ""), "skippy", "t_1", "drawer_alpha_0001", false),
        ("stored row keyed with the triple id", stored("skippy", "t_1", "t_1"), "skippy", "t_1", "", false),
    ];
    for (case, fact, object, triple_id, source_key, expected) in rows {
        let legacy = legacy_kg_signatures(&[fact]);
        assert_eq!(
            matches_legacy_triple_id(&legacy, "fleet", "works_with", object, triple_id, source_key),
            expected,
            "{case}"
        );
    }
}
