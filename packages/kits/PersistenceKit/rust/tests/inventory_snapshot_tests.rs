use crate::common;

use std::collections::BTreeMap;

use persistence_kit::{
    BackendConfiguration, ColumnDeclaration, EstateConfiguration, EstateEncryptionConfig, InventorySnapshotError,
    InventorySnapshotLimits, PostgresStorage, SchemaDeclaration, SqliteStorage, Storage,
    StorageError, TableDeclaration, TypedValue,
};
use persistence_kit::inmemory::InMemoryStorage;
use postgres::{Client, NoTls};
use substrate_types::fingerprint256::Fingerprint256;
use substrate_types::hlc::HLC;
use uuid::Uuid;

use common::ScratchDir;

mod support;
mod inmemory;
mod sqlite;
mod postgres_live;

use support::*;
