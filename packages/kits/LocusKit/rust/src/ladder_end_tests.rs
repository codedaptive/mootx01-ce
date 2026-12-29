// codechi:test rit
#[test]
fn every_ladder_ends_at_its_declared_version() {
    let declarations: Vec<(&str, persistence_kit::SchemaDeclaration)> = vec![
        ("FactDerivationBindingStore", crate::fact_derivation_binding::FactDerivationBindingStore::schema_declaration()),
        ("FactCanonicalValueStore", crate::fact_enumeration::FactCanonicalValueStore::schema_declaration()),
        ("recall ratings", crate::recall_rating::recall_ratings_schema()),
    ];
    for (name, declaration) in declarations {
        let end = declaration.migrations.iter().map(|m| m.to_version).max();
        assert!(
            declaration.ladder_ends_at_declared_version(),
            "{name}: declared {}, ladder ends at {end:?}",
            declaration.version
        );
    }
}
