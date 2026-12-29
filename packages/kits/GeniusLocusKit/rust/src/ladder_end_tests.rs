// codechi:test rit
// ladder_end_tests.rs: every schema declaration the crate ships has a ladder ending at its version.

use crate::hydration::*;

#[test]
fn every_ladder_ends_at_its_declared_version() {
    let declarations: Vec<(&str, persistence_kit::SchemaDeclaration)> = vec![
        ("DerivationStore", crate::derivations::DerivationStore::schema_declaration()),
        ("EstateFormatStore", crate::estate_format::EstateFormatStore::schema_declaration()),
        ("MatrixRecordStore", crate::matrix::MatrixRecordStore::schema_declaration()),
        ("PreferredWorkerStore", crate::preferred_worker::PreferredWorkerStore::schema_declaration()),
        ("composite", composite_schema()),
        ("replication", replication_schema()),
        ("pre quality rank", pre_quality_rank_composite_schema()),
        ("pre quality rank historical", historical_migration_schema(pre_quality_rank_composite_schema())),
        ("pre template mask", pre_template_mask_composite_schema()),
        ("pre p14", pre_p14_composite_schema()),
        ("pre p14 historical", historical_migration_schema(pre_p14_composite_schema())),
        ("pre p11", pre_p11_composite_schema()),
        ("pre p11 historical", historical_migration_schema(pre_p11_composite_schema())),
        ("pre p06", pre_p06_composite_schema()),
        ("pre p06 historical", historical_migration_schema(pre_p06_composite_schema())),
        ("pre p03", pre_p03_composite_schema()),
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
