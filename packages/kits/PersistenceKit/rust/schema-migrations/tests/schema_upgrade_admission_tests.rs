use persistence_kit_schema_migrations::mint_schema_upgrade_admission as mint_admission;

#[test]
fn mint_schema_upgrade_admission_is_stateless() {
    assert_eq!(mint_admission(), mint_admission());
}

#[test]
fn require_schema_upgrade_admission_public_cases() {
    for (input, expected) in [
        (Some(&mint_admission()), Ok(mint_admission())),
        (None, Err(persistence_kit_schema_migrations::SchemaUpgradeNotAdmitted)),
    ] {
        assert_eq!(
            persistence_kit_schema_migrations::require_schema_upgrade_admission(input),
            expected,
            "input: {input:?}"
        );
    }
}
