use super::Estate;
use crate::ladder::Ladder;
use persistence_kit::schema_migrations_seam::{
    migration_operation_sql, pg_err_text, postgres_indices, postgres_tables, quote_identifier,
    meta_row_version, postgres_declared_table_exists, record_kit_version,
};
use persistence_kit::{Migration, SchemaDeclaration, StorageError, StorageResult, TableDeclaration};
use postgres::Client;

impl Ladder for Estate<'_, '_> {
    fn version(&mut self, kit: &str) -> StorageResult<Option<i32>> {
        meta_row_version(self.client(), &format!("schema_version:{kit}"))
    }

    fn declared_table_exists(&mut self, schema: &SchemaDeclaration) -> StorageResult<bool> {
        postgres_declared_table_exists(self.client(), schema)
    }

    fn stamp(&mut self, schema: &SchemaDeclaration) -> StorageResult<()> {
        record_kit_version(self.client(), &schema.kit_id, schema.version)
    }

    fn indices(&mut self, schema: &SchemaDeclaration) -> StorageResult<()> {
        postgres_indices(self.client(), schema)
    }

    fn registered(&self) -> Vec<TableDeclaration> {
        match self {
            Self::Kit(turn) => turn.tables(),
            Self::Packed(_) => Vec::new(),
        }
    }

    fn publish(&mut self, committed: &SchemaDeclaration, target: &SchemaDeclaration) {
        if let Self::Kit(turn) = self {
            turn.register(committed, target);
        }
    }

    fn hop(&mut self, schema: &SchemaDeclaration, migration: &Migration,
           seed: Option<&mut Vec<TableDeclaration>>) -> StorageResult<()> {
        let ddl = |e: postgres::Error| StorageError::BackendError {
            underlying: format!("ddl: {}", pg_err_text(&e)),
        };
        let apply = |client: &mut Client| {
            if let Some(tables) = seed {
                postgres_tables(client, schema)?;
                Self::seed(tables, schema, |name| {
                    let rows = client.query(
                        "SELECT attname::text FROM pg_attribute WHERE attrelid = to_regclass($1) AND attnum > 0 AND NOT attisdropped",
                        &[&quote_identifier(name)],
                    ).map_err(ddl)?;
                    Ok(rows.iter().map(|row| row.get(0)).collect())
                })?;
            }
            for op in &migration.operations {
                for sql in migration_operation_sql(op, schema)? {
                    client.batch_execute(&sql).map_err(ddl)?;
                }
            }
            record_kit_version(client, &schema.kit_id, migration.to_version)
        };
        match self {
            Self::Kit(turn) => turn.level(apply),
            Self::Packed(client) => apply(client),
        }
    }
}
