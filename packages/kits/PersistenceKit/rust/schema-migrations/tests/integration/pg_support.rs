use persistence_kit::{BackendConfiguration, EstateConfiguration, PostgresStorage, SchemaDeclaration, Storage};
use uuid::Uuid;

pub(super) fn kit() -> SchemaDeclaration {
    SchemaDeclaration::new("k", 1, vec![])
}

pub(super) fn pg_at(url: &str) -> PostgresStorage {
    PostgresStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Postgresql {
            connection_string: url.to_string(),
            pool_size: 1,
            connection_timeout_secs: 5.0,
            idle_timeout_secs: 30.0,
        },
    ))
    .expect("connect postgres")
}

pub(super) fn pg_client(url: &str) -> postgres::Client {
    postgres::Client::connect(url, postgres::NoTls).expect("probe connection")
}

pub(super) fn pg_old_layout(url: &str) {
    pg_at(url).open(&kit()).expect("kit k opens");
    pg_client(url)
        .batch_execute(
            r#"DELETE FROM "moot"."_storagekit_meta" WHERE "key" = 'schema_version:persistence-kit-layout';
               ALTER TABLE "moot"."_storagekit_audit" DROP COLUMN "reason""#,
        )
        .expect("roll the layout back");
}

pub(super) fn pg_rows(url: &str, sql: &str) -> Vec<(String, String)> {
    pg_client(url).query(sql, &[]).unwrap().iter().map(|row| (row.get(0), row.get(1))).collect()
}
