
use crate::common;

use common::{ScratchDir, TestDatabase};
use persistence_kit::schema::{
    ColumnDeclaration, IndexDeclaration, Migration, SchemaDeclaration, SchemaOperation, TableDeclaration,
};
use persistence_kit::sqlite::SqliteStorage;
use persistence_kit::storage::{BackendConfiguration, EstateConfiguration};
use persistence_kit::types::{Column, TypedValue};
use persistence_kit::{PostgresStorage, Storage, StoragePredicate};
use rusqlite::OptionalExtension;
use std::collections::BTreeMap;
use uuid::Uuid;

#[path = "../../tests/index_after_ladder_tests/support.rs"]
mod support;
#[path = "../../tests/index_after_ladder_tests/pg_support.rs"]
mod pg_support;
mod sqlite;

use support::*;
use pg_support::*;

fn upgrade_sqlite(source: &str, schema: &SchemaDeclaration) -> SqliteStorage {
    let storage = open_sqlite(source, &v1());
    crate::admitted::sqlite(&storage, schema).unwrap();
    storage
}
