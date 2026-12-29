//! `Migration`: one hop of a kit's schema ladder.

use super::SchemaOperation;

#[derive(Debug, Clone)]
pub struct Migration {
    pub from_version: i32,
    pub to_version: i32,
    pub operations: Vec<SchemaOperation>,
}
