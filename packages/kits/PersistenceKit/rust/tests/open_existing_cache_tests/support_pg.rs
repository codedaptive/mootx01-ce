//! PostgreSQL fixtures: the legacy declaration, the storage, the warm-then-rewritten estate.

use crate::common::TestDatabase;
use std::collections::BTreeMap;
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use persistence_kit::types::TypedValue;
use persistence_kit::{
    BackendConfiguration, EstateCacheConfig, EstateConfiguration, PostgresStorage, Storage,
};
use uuid::Uuid;

use super::support::*;

/// `legacy(id uuid, n <n_type>)` at `version`.
pub(super) fn pg_legacy_at(version: i32, n: ColumnDeclaration) -> SchemaDeclaration {
    SchemaDeclaration::new(
        KIT,
        version,
        vec![TableDeclaration::new(
            "legacy",
            vec![ColumnDeclaration::uuid("id"), n],
            vec!["id".to_string()],
        )],
    )
}

fn pg_storage(url: &str, cache: EstateCacheConfig) -> PostgresStorage {
    let mut config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Postgresql {
            connection_string: url.to_string(),
            pool_size: 2,
            connection_timeout_secs: 5.0,
            idle_timeout_secs: 30.0,
        },
    );
    config.cache_config = cache;
    PostgresStorage::new(config).expect("connect postgres")
}

/// The warm storage (caching on, `legacy` registered with `n` as an integer), the
/// foreign storage (caching off), and the seeded row's id.
pub(super) struct PgFixture {
    pub(super) warm: PostgresStorage,
    pub(super) foreign: PostgresStorage,
    pub(super) id: Uuid,
}

/// Builds the legacy estate through an uncached store, opens the warm storage and
/// registers `legacy` on it with `n` declared as an integer, reads the row so the
/// hot tier holds `Int(7)`, then rewrites `n` to 8 through the foreign storage.
/// The warm storage still answers `Int(7)`, which shows the hot tier holds the row.
pub(super) fn pg_warm_with_foreign_rewrite(db: &TestDatabase) -> PgFixture {
    let id = Uuid::new_v4();
    let setup = pg_storage(db.url(), EstateCacheConfig::disabled());
    let ddl = r#"CREATE TABLE "legacy" ("id" UUID PRIMARY KEY, "n" BIGINT)"#;
    let seed = format!(r#"INSERT INTO "legacy" ("id", "n") VALUES ('{id}', {SEEDED_N})"#);
    use crate::common::fixture_sql::FixtureSql;
    setup.seed_sql(&format!("{ddl}; {seed}"));
    setup.open(&stamp_legacy()).expect("kit legacy is stamped at 3");
    setup.close().expect("close the setup instance");
    drop(setup);

    let warm = pg_storage(db.url(), cache_on());
    warm.open_existing(&pg_legacy_at(3, ColumnDeclaration::int("n")))
        .expect("warm registers legacy with n as an integer");
    assert_eq!(
        read_row(&*warm.row_store(), id).values.get("n"),
        Some(&TypedValue::Int(SEEDED_N)),
        "precondition: n reads as an integer"
    );

    let foreign = pg_storage(db.url(), EstateCacheConfig::disabled());
    foreign
        .open_existing(&pg_legacy_at(3, ColumnDeclaration::int("n")))
        .expect("foreign registers legacy");
    let changed = foreign
        .row_store()
        .update(
            "legacy",
            BTreeMap::from([("n".to_string(), TypedValue::Int(REWRITTEN_N))]),
            &id_predicate(id),
        )
        .expect("foreign write");
    assert_eq!(changed, 1, "the foreign write changes row {id}");

    assert_eq!(
        read_row(&*warm.row_store(), id).values.get("n"),
        Some(&TypedValue::Int(SEEDED_N)),
        "precondition: the warm entry still answers the seeded n after a foreign write, \
         so row {id} is in the hot tier before open_existing"
    );
    PgFixture { warm, foreign, id }
}
