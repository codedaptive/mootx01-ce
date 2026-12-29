use crate::ladder::Ladder;
use persistence_kit::schema_migrations_seam::{
    apply_migration_operation, map_sql_err, quote_identifier, record_ledger_version,
    sqlite_declared_table_exists, sqlite_indices, sqlite_ledger_row_version, sqlite_tables, SqliteSchemaWrite,
};
use persistence_kit::{Migration, SchemaDeclaration, StorageResult, TableDeclaration};

impl Ladder for SqliteSchemaWrite<'_> {
    fn version(&mut self, kit: &str) -> StorageResult<Option<i32>> {
        sqlite_ledger_row_version(self.connection(), kit)
    }

    fn declared_table_exists(&mut self, schema: &SchemaDeclaration) -> StorageResult<bool> {
        sqlite_declared_table_exists(self.connection(), schema)
    }

    fn stamp(&mut self, schema: &SchemaDeclaration) -> StorageResult<()> {
        record_ledger_version(self.connection(), &schema.kit_id, schema.version)
    }

    fn indices(&mut self, schema: &SchemaDeclaration) -> StorageResult<()> {
        sqlite_indices(self.connection(), schema)
    }

    fn registered(&self) -> Vec<TableDeclaration> {
        self.tables()
    }

    fn publish(&mut self, committed: &SchemaDeclaration, _: &SchemaDeclaration) {
        self.register(committed);
    }

    fn hop(&mut self, schema: &SchemaDeclaration, migration: &Migration,
           seed: Option<&mut Vec<TableDeclaration>>) -> StorageResult<()> {
        self.level(|conn| {
            if let Some(tables) = seed {
                sqlite_tables(conn, schema)?;
                Self::seed(tables, schema, |name| {
                    let mut probe = conn.prepare(&format!("PRAGMA table_xinfo({})", quote_identifier(name)))
                        .map_err(|e| map_sql_err(e, name))?;
                    let names = probe.query_map([], |row| row.get::<_, String>(1))
                        .map_err(|e| map_sql_err(e, name))?;
                    names.collect::<rusqlite::Result<_>>().map_err(|e| map_sql_err(e, name))
                })?;
            }
            for op in &migration.operations {
                apply_migration_operation(conn, schema, op)?;
            }
            record_ledger_version(conn, &schema.kit_id, migration.to_version)
        })
    }
}
