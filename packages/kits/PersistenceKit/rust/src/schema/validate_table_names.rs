//! `SchemaDeclaration::validate_table_names`: the identifier and kit-ID check every backend runs first.

use super::{validate_kit_id, IndexDeclaration, SchemaDeclaration, SchemaOperation, TableDeclaration};

impl SchemaDeclaration {
    pub fn validate_table_names(&self) -> crate::error::StorageResult<()> {
        use crate::error::validate_sql_identifier;
        for table in &self.tables {
            Self::validate_table_identifiers(table)?;
        }
        for index in &self.indices {
            Self::validate_index_identifiers(index)?;
        }
        for migration in &self.migrations {
            for operation in &migration.operations {
                match operation {
                    SchemaOperation::CreateTable(declaration) => {
                        Self::validate_table_identifiers(declaration)?;
                    }
                    SchemaOperation::DropTable { name }
                    | SchemaOperation::RebuildTable { name } => {
                        validate_sql_identifier(name)?;
                    }
                    SchemaOperation::AddColumn { table, column } => {
                        validate_sql_identifier(table)?;
                        validate_sql_identifier(&column.name)?;
                    }
                    SchemaOperation::DropColumn { table, column_name } => {
                        validate_sql_identifier(table)?;
                        validate_sql_identifier(column_name)?;
                    }
                    SchemaOperation::RenameColumn { table, from, to } => {
                        validate_sql_identifier(table)?;
                        validate_sql_identifier(from)?;
                        validate_sql_identifier(to)?;
                    }
                    SchemaOperation::AddIndex(index) => {
                        Self::validate_index_identifiers(index)?;
                    }
                    SchemaOperation::DropIndex { name } => {
                        validate_sql_identifier(name)?;
                    }
                    // Opaque SQL the declaring kit owns: no name to read.
                    SchemaOperation::Custom { .. } => {}
                }
            }
        }
        validate_kit_id(&self.kit_id)
    }

    /// A table's own name and every column name its declaration spells out,
    /// including the columns a key, a unique constraint or a generated
    /// expression refers to: each of those is interpolated into the DDL.
    fn validate_table_identifiers(table: &TableDeclaration) -> crate::error::StorageResult<()> {
        use crate::error::validate_sql_identifier;
        validate_sql_identifier(&table.name)?;
        for column in &table.columns {
            validate_sql_identifier(&column.name)?;
        }
        for generated in &table.generated_columns {
            validate_sql_identifier(&generated.name)?;
            generated.expression.validate_column_references()?;
        }
        for column in &table.primary_key {
            validate_sql_identifier(column)?;
        }
        for constraint in &table.unique_constraints {
            for column in constraint {
                validate_sql_identifier(column)?;
            }
        }
        Ok(())
    }

    /// An index's name, the table it sits on, and every column it lists.
    fn validate_index_identifiers(index: &IndexDeclaration) -> crate::error::StorageResult<()> {
        use crate::error::validate_sql_identifier;
        validate_sql_identifier(&index.name)?;
        validate_sql_identifier(&index.table)?;
        for column in &index.columns {
            validate_sql_identifier(column)?;
        }
        Ok(())
    }
}
