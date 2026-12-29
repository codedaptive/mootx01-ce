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

mod support;
mod oracle_support;
mod scenario_support;
mod validator;
mod sqlite;
mod in_memory;
mod postgres_live;

use support::*;
use oracle_support::*;
use scenario_support::*;
