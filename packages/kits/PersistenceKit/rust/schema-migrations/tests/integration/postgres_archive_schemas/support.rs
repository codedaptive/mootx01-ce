use persistence_kit_schema_migrations::{mint_schema_upgrade_admission, upgrade_storage_layout};
use persistence_kit_schema_migrations::ArchivedRelation;
use persistence_kit::{BackendConfiguration, EstateConfiguration, PostgresStorage};
use uuid::Uuid;

pub(super) const ARCHIVE_SCHEMA_NAME: &str = "moot_archive";
pub(super) const ARCHIVE_MANIFEST_TABLE_NAME: &str = "_moot_archive_manifest";
pub(super) const OLD_FORM_SIMPLE: &str = "pk_0123456789abcdef0123456789abcdef";
pub(super) const OLD_FORM_HYPHENATED: &str = "pk_01234567-89AB-CDEF-0123-456789ABCDEF";

pub(super) const ACCEPTED: [&str; 2] = [
    "pk_0123456789abcdef0123456789ABCDEF",
    "pk_01234567-89ab-cdef-0123-456789ABCDEF",
];

pub(super) const REJECTED: [&str; 7] = [
    "pk_foo",
    "pk_0123456789abcdef0123456789abcde",
    "pk_0123456789abcdef0123456789abcdef0",
    "PK_0123456789abcdef0123456789abcdef",
    "not_moot",
    "moot_archive",
    "pk_01234567-89ab-cdef-0123-456789abcdeg",
];

pub(super) const MANIFEST_COLUMNS: [&str; 4] = [
    "archived_name text NO",
    "relkind text NO",
    "source_name text NO",
    "source_schema text NO",
];

pub(super) fn storage(url: &str) -> PostgresStorage {
    PostgresStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Postgresql {
            connection_string: url.to_string(),
            pool_size: 1,
            connection_timeout_secs: 5.0,
            idle_timeout_secs: 30.0,
        },
    ))
    .expect("construct postgres storage")
}

pub(super) fn raw(url: &str) -> postgres::Client {
    postgres::Client::connect(url, postgres::NoTls).expect("raw client")
}

pub(super) fn archive(url: &str) -> Vec<ArchivedRelation> {
    upgrade_storage_layout(&storage(url), Some(&mint_schema_upgrade_admission())).expect("archive").archived_relations
}

pub(super) fn run(c: &mut postgres::Client, sql: &str) {
    c.batch_execute(sql).unwrap_or_else(|e| panic!("{sql}: {e}"));
}
