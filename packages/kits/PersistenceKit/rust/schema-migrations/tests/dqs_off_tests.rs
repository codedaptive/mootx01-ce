
use crate::common;

use std::collections::BTreeMap;

use persistence_kit::{
    BackendConfiguration, Column, ColumnDeclaration, EstateConfiguration, EstateEncryptionConfig,
    InventorySnapshotError, InventorySnapshotLimits, Migration, SchemaDeclaration, SchemaOperation,
    SqliteShard, SqliteStorage, Storage,
    StorageError, StoragePredicate, TableDeclaration, TypedValue,
};
use uuid::Uuid;

use common::ScratchDir;

#[path = "../../tests/dqs_off_tests/support.rs"]
mod support;
mod open_dqs;

use support::*;
