
use persistence_kit::AuditEvent;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{
    BackendConfiguration, Column, ColumnDeclaration, EstateConfiguration,
    IsolationLevel, SchemaDeclaration, SqliteStorage, Storage, StorageError, StoragePredicate,
    TableDeclaration, TypedValue,
};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use std::time::Instant;
use substrate_types::hlc::HLC;
use uuid::Uuid;

use crate::common;

use common::ScratchDir;

#[path = "../../tests/foreign_write_gate_tests/support.rs"]
mod support;
#[path = "../../tests/foreign_write_gate_tests/hop_support.rs"]
mod hop_support;
mod migration_nesting;

use support::*;

use hop_support::*;
