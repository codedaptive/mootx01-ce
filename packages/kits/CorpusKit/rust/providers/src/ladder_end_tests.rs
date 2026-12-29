// codechi:test rit
#[test]
fn every_ladder_ends_at_its_declared_version() {
    let declarations: Vec<(&str, persistence_kit::SchemaDeclaration)> = vec![
        ("WingLexiconStore payload", crate::wing_lexicon_store::WingLexiconStore::payload_schema_declaration()),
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
