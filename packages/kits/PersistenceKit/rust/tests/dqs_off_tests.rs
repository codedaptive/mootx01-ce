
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

mod support;
mod s152_support;
mod mapping_support;
mod stale_columns;
mod s152_premise;

use support::*;
use s152_support::*;
use mapping_support::*;
