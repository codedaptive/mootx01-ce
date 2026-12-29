//! `SchemaDeclaration`: a kit's whole declared schema, and its builders.

use super::{IndexDeclaration, Migration, TableDeclaration};

#[derive(Debug, Clone)]
pub struct SchemaDeclaration {
    pub kit_id: String,
    pub version: i32,
    pub tables: Vec<TableDeclaration>,
    pub indices: Vec<IndexDeclaration>,
    pub migrations: Vec<Migration>,
}

impl SchemaDeclaration {
    pub fn new(kit_id: impl Into<String>, version: i32, tables: Vec<TableDeclaration>) -> Self {
        SchemaDeclaration {
            kit_id: kit_id.into(),
            version,
            tables,
            indices: Vec::new(),
            migrations: Vec::new(),
        }
    }

    pub fn with_indices(mut self, indices: Vec<IndexDeclaration>) -> Self {
        self.indices = indices;
        self
    }

    pub fn with_migrations(mut self, migrations: Vec<Migration>) -> Self {
        self.migrations = migrations;
        self
    }
}
