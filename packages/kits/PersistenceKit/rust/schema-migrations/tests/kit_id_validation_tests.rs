use crate::common;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::Duration;

use common::{uncached_sqlite_storage, TestDatabase};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::schema::{
    ColumnDeclaration, Migration, SchemaDeclaration, SchemaOperation, TableDeclaration,
};
use persistence_kit::{
    BackendConfiguration, EstateCacheConfig, EstateConfiguration, PostgresStorage,
    SchemaKitRenameOutcome, SchemaLedgerVersion, Storage, StorageError, StorageEvent,
    StorageResult, TableChange, TypedValue,
};
use uuid::Uuid;

#[path = "../../tests/kit_id_validation_tests/support.rs"]
mod support;
#[path = "../../tests/kit_id_validation_tests/oracle_support.rs"]
mod oracle_support;
mod sqlite;

use support::*;
use oracle_support::*;
