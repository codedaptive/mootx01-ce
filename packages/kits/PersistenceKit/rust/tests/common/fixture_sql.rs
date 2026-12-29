use persistence_kit::schema_migrations_seam::{PostgresSchemaWrite, SqliteSchemaWrite};
use persistence_kit::{PostgresStorage, SchemaDeclaration, SqliteStorage, Storage};

pub(crate) trait FixtureSql: Storage {
    fn seed_sql(&self, sql: &str);
}

impl FixtureSql for SqliteStorage {
    fn seed_sql(&self, sql: &str) {
        self.open(&SchemaDeclaration::new("setup", 1, vec![])).unwrap();
        SqliteSchemaWrite::run(self, |turn| {
            turn.connection().execute_batch(sql).unwrap();
            Ok(())
        }).unwrap();
    }
}

impl FixtureSql for PostgresStorage {
    fn seed_sql(&self, sql: &str) {
        self.open(&SchemaDeclaration::new("setup", 1, vec![])).unwrap();
        PostgresSchemaWrite::run(self, |turn| {
            turn.connection().batch_execute(sql).unwrap();
            Ok(())
        }).unwrap();
    }
}
