// codechi:test rit
//! Every schema declaration this crate ships has a migration ladder that ends
//! exactly at its declared version (PERSISTENCEKIT_SPEC I-7,
//! `SchemaDeclaration::ladder_ends_at_declared_version`). A ladder that stopped
//! below would let the runner stamp the declared version past operations that
//! never ran. A new declaration joins this list.

#[test]
fn every_ladder_ends_at_its_declared_version() {
    let declarations: Vec<(&str, persistence_kit::SchemaDeclaration)> = vec![
        ("SharedContentMigrationStore", super::SharedContentMigrationStore::schema_declaration()),
        ("retirement", super::retirement_declaration()),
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
