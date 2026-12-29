// codechi:test rit
use super::*;

#[test]
fn readonly_open_over_a_behind_profile_ledger_requires_migration() {
    let scratch = ScratchDir::new("declared-reads-behind");
    let path = scratch.file("estate.sqlite3");
    let estate = Uuid::new_v4();
    let source = content_source(&scratch);
    index_attached_estate(&path, estate, &source);

    let connection = persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::default())
        .expect("sqlite initialisation refused")
        .expect("raw connection");
    let lowered = connection
        .execute(
            "UPDATE _storagekit_migrations SET version = version - 1 WHERE kit_id = 'CorpusKitAttached'",
            [],
        )
        .expect("lower the attached profile ledger");
    assert_eq!(lowered, 1, "precondition: the attached profile has one ledger row");
    drop(connection);

    let required = corpus_kit::attached_declaration().version;
    let result = CorpusContentEngine::open_readonly(
        sqlite(&path, estate),
        attached_configuration(),
        source,
        deterministic(),
    );
    assert_eq!(
        result.err(),
        Some(CorpusKitError::MigrationRequired { stored: required - 1, required })
    );
}
