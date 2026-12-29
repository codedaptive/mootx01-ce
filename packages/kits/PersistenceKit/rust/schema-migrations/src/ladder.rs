use persistence_kit::schema_migrations_seam::{fold_migration_declarations, refuse_kit_version_conflict};
use persistence_kit::{Migration, SchemaDeclaration, StorageError, StorageResult, TableDeclaration};
use std::collections::BTreeSet;

pub(crate) trait Ladder {
    fn version(&mut self, kit: &str) -> StorageResult<Option<i32>>;
    fn declared_table_exists(&mut self, schema: &SchemaDeclaration) -> StorageResult<bool>;
    fn stamp(&mut self, schema: &SchemaDeclaration) -> StorageResult<()>;
    fn indices(&mut self, schema: &SchemaDeclaration) -> StorageResult<()>;
    fn registered(&self) -> Vec<TableDeclaration>;
    fn publish(&mut self, committed: &SchemaDeclaration, target: &SchemaDeclaration);
    fn hop(&mut self, schema: &SchemaDeclaration, migration: &Migration,
           seed: Option<&mut Vec<TableDeclaration>>) -> StorageResult<()>;

    fn migrate(&mut self, schema: &SchemaDeclaration) -> StorageResult<()> {
        schema.validate_table_names()?;
        let stored = self.version(&schema.kit_id)?;
        refuse_kit_version_conflict(schema, stored, || self.declared_table_exists(schema))?;
        let current = stored.unwrap_or(0);
        if current < schema.version && schema.ladder_has_hole(current) {
            return Err(schema.ladder_hole_error(current));
        }
        let mut pending: Vec<_> = schema.migrations.iter().filter(|m| {
            current < schema.version && m.from_version >= current && m.to_version <= schema.version
        }).collect();
        pending.sort_by_key(|m| m.from_version);
        let ran_a_hop = !pending.is_empty();
        let mut committed = SchemaDeclaration::new(schema.kit_id.clone(), current, self.registered());
        for (position, migration) in pending.into_iter().enumerate() {
            self.hop(schema, migration, (position == 0).then_some(&mut committed.tables))
                .map_err(|error| StorageError::MigrationFailed {
                    version: migration.to_version,
                    reason: error.to_string(),
                })?;
            fold_migration_declarations(&mut committed.tables, &migration.operations);
            committed.version = migration.to_version;
            committed.migrations = vec![migration.clone()];
            self.publish(&committed, schema);
        }
        if current < schema.version && self.version(&schema.kit_id)?.unwrap_or(0) < schema.version {
            self.stamp(schema)?;
        }
        if ran_a_hop {
            self.indices(schema)?;
        }
        self.publish(schema, schema);
        Ok(())
    }

    fn seed(
        tables: &mut Vec<TableDeclaration>,
        schema: &SchemaDeclaration,
        mut columns: impl FnMut(&str) -> StorageResult<BTreeSet<String>>,
    ) -> StorageResult<()> {
        for table in &schema.tables {
            if tables.iter().any(|t| t.name == table.name) {
                continue;
            }
            let present = columns(&table.name)?;
            let mut seeded = table.clone();
            seeded.columns.retain(|c| present.contains(&c.name));
            seeded.generated_columns.retain(|c| present.contains(&c.name));
            tables.push(seeded);
        }
        Ok(())
    }
}
