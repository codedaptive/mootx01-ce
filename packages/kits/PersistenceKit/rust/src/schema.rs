//! Schema declaration types: SchemaDeclaration, TableDeclaration,
//! ColumnDeclaration, IndexDeclaration, Migration, SchemaOperation.

mod check_projected_read;
mod column_declaration;
mod column_role;
pub(crate) mod fold_migration_declarations;
mod index_collation;
mod index_declaration;
mod ladder;
mod literal_sql;
mod migration;
mod schema_declaration;
mod schema_operation;
mod table_declaration;
mod table_declaration_declared_column_type;
mod validate_kit_id;
mod validate_table_names;

pub(crate) use check_projected_read::check_projected_read;
pub use column_declaration::ColumnDeclaration;
pub use column_role::ColumnRole;
pub use index_collation::IndexCollation;
pub use index_declaration::IndexDeclaration;
pub use migration::Migration;
pub use schema_declaration::SchemaDeclaration;
pub use schema_operation::SchemaOperation;
pub use table_declaration::TableDeclaration;
pub(crate) use validate_kit_id::validate_kit_id;
