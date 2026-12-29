//! SQLite fixtures: the legacy declaration, the storage, the warm-then-rewritten estate.

use crate::common::{ScratchDir, Scratched};
use std::collections::BTreeMap;
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use persistence_kit::sqlite::SqliteStorage;
use persistence_kit::types::TypedValue;
use persistence_kit::{BackendConfiguration, EstateCacheConfig, EstateConfiguration, Storage};
use uuid::Uuid;

use super::support::*;

/// `legacy(id uuid, made timestamp)` as the registering store declares it, at `version`.
pub(super) fn sqlite_legacy_at(version: i32) -> SchemaDeclaration {
    SchemaDeclaration::new(
        KIT,
        version,
        vec![TableDeclaration::new(
            "legacy",
            vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::timestamp("made")],
            vec!["id".to_string()],
        )],
    )
}

fn sqlite_storage(path: &str, cache: EstateCacheConfig) -> SqliteStorage {
    let mut config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.to_string(), busy_timeout_secs: 5.0 },
    );
    config.cache_config = cache;
    SqliteStorage::new(config).expect("sqlite storage")
}

/// The estate file's scratch directory, the warm storage over the legacy estate,
/// the foreign storage with caching off, and the seeded row's id. The warm
/// storage has not registered `legacy`; its read of the row is in the hot tier.
pub(super) struct SqliteFixture {
    pub(super) warm: Scratched<SqliteStorage>,
    pub(super) foreign: SqliteStorage,
    pub(super) id: Uuid,
}

/// Builds the legacy estate through an uncached store, opens the warm storage
/// (caching on) and the foreign storage (caching off) on it, reads the row through
/// the warm storage so the hot tier holds it as text, and rewrites `made` through
/// the foreign storage. The warm storage still answers the old text, which shows
/// the hot tier holds the row.
pub(super) fn sqlite_warm_with_foreign_rewrite(tag: &str) -> SqliteFixture {
    let dir = ScratchDir::new(tag);
    let path = dir.file("estate.sqlite");
    let id = Uuid::new_v4();

    let setup = sqlite_storage(&path, EstateCacheConfig::disabled());
    let ddl = r#"CREATE TABLE "legacy" ("id" TEXT NOT NULL, "made" TEXT, PRIMARY KEY ("id"))"#;
    let seed = format!(
        r#"INSERT INTO "legacy" ("id", "made") VALUES ('{}', '{MADE_TEXT}')"#,
        id.to_string().to_uppercase()
    );
    use crate::common::fixture_sql::FixtureSql;
    setup.seed_sql(&format!("{ddl}; {seed}"));
    setup.open(&stamp_legacy()).expect("kit legacy is stamped at 3");
    setup.close().expect("close the setup instance");
    drop(setup);

    let warm = sqlite_storage(&path, cache_on());
    let before = read_row(&*warm.row_store(), id);
    assert_eq!(
        before.values.get("made"),
        Some(&TypedValue::Text(MADE_TEXT.to_string())),
        "an unregistered table reads by storage class, so made is text"
    );

    let foreign = sqlite_storage(&path, EstateCacheConfig::disabled());
    foreign.open_existing(&sqlite_legacy_at(3)).expect("foreign registers legacy");
    let changed = foreign
        .row_store()
        .update(
            "legacy",
            BTreeMap::from([("made".to_string(), TypedValue::Timestamp(REWRITTEN_MS))]),
            &id_predicate(id),
        )
        .expect("foreign write");
    assert_eq!(changed, 1, "the foreign write changes row {id}");

    assert_eq!(
        read_row(&*warm.row_store(), id).values.get("made"),
        Some(&TypedValue::Text(MADE_TEXT.to_string())),
        "precondition: the warm entry still answers the old text after a foreign write, \
         so row {id} is in the hot tier before open_existing"
    );
    SqliteFixture { warm: Scratched::new(warm, dir), foreign, id }
}
