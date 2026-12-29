// codechi:test zit
use crate::storage::{BackendConfiguration, EstateConfiguration, NovelTokenTaggerChoice, SqliteSynchronous};

#[test]
fn estate_configuration_sqlite_synchronous() {
    let id = uuid::Uuid::new_v4();
    let rows = [
        ("new", EstateConfiguration::new(id, BackendConfiguration::InMemory), SqliteSynchronous::Normal),
        (
            "new_with_tagger",
            EstateConfiguration::new_with_tagger(id, BackendConfiguration::InMemory, NovelTokenTaggerChoice::Hmm).unwrap(),
            SqliteSynchronous::Normal,
        ),
        (
            "with full",
            EstateConfiguration::new(id, BackendConfiguration::InMemory).with_sqlite_synchronous(SqliteSynchronous::Full),
            SqliteSynchronous::Full,
        ),
        (
            "with normal after full",
            EstateConfiguration::new(id, BackendConfiguration::InMemory)
                .with_sqlite_synchronous(SqliteSynchronous::Full)
                .with_sqlite_synchronous(SqliteSynchronous::Normal),
            SqliteSynchronous::Normal,
        ),
    ];
    for (name, config, expected) in rows {
        assert_eq!(config.sqlite_synchronous(), expected, "{name}");
    }
}
