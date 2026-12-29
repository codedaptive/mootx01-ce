// codechi:test zit
use crate::common::ScratchDir;
use crate::conformance;
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage};
use uuid::Uuid;

#[test]
fn sqlite_is_text() {
    let scratch = ScratchDir::new("pk_is_text");
    let config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::Sqlite {
        path: scratch.path().join("estate.sqlite").to_string_lossy().into_owned(),
        busy_timeout_secs: 5.0,
    });
    conformance::is_text("SQLite", &SqliteStorage::new(config).unwrap());
}

#[test]
fn sqlite_bitmap_cast() {
    let scratch = ScratchDir::new("pk_bitmap_cast");
    let config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::Sqlite {
        path: scratch.path().join("estate.sqlite").to_string_lossy().into_owned(),
        busy_timeout_secs: 5.0,
    });
    conformance::bitmap_cast(&SqliteStorage::new(config).unwrap());
}
