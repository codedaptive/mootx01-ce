use observer_sink_schema_migrations::StatsStoreUpgradeError;
use persistence_kit_schema_migrations::SchemaUpgradeNotAdmitted;

#[test]
fn not_admitted_preserves_upgrade_instruction() {
    assert_eq!(
        StatsStoreUpgradeError::from(SchemaUpgradeNotAdmitted).to_string(),
        "schema upgrade refused: not admitted by the upgrader; run mootx01 upgrade"
    );
}
