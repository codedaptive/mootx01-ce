use persistence_kit::cache_config::EstateCacheConfig;

use persistence_kit::caching_row_store::CachingRowStore;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::inventory_snapshot::InventorySnapshotLimits;
use persistence_kit::predicate::StoragePredicate;
use persistence_kit::row_store::RowStore;
use persistence_kit::schema::{ColumnDeclaration, Migration, SchemaDeclaration, SchemaOperation, TableDeclaration};
use persistence_kit::sqlite::SqliteStorage;
use persistence_kit::storage::{BackendConfiguration, EstateConfiguration, Storage};
use crate::common::ScratchDir;
use persistence_kit::types::{Column, StorageRow, TypedValue};
use persistence_kit::{StorageEvent, sqlite_open_v2};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use uuid::Uuid;

mod estate_fixtures;
#[path = "../../src/migrate_cache_eviction_tests/row_assertions.rs"]
mod row_assertions;
#[path = "../../src/migrate_cache_eviction_tests/schema_fixtures.rs"]
mod schema_fixtures;
use estate_fixtures::*;
use row_assertions::*;
use schema_fixtures::*;

mod migrate_drop_column;
mod migrate_ladder;
mod open_schema;
mod migrate_write_shape;
