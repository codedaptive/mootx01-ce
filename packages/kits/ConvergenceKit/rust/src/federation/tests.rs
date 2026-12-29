//! Unit tests of the federation module, one file per behaviour under
//! `tests/`; `tests/support.rs` holds the groups' setup.

use super::*;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::StorageResult;
use persistence_kit::{ColumnDeclaration, ColumnType, SchemaDeclaration, TableDeclaration};
use std::collections::BTreeMap;

mod support;

mod atomicity;
mod column_hlc_width;
mod field_merge;
mod gc;
mod local_write_hlc;
mod merge;
mod observer_encoding;
mod payload_predicate;
mod pending_skew;
mod resurrection_guard;
mod timestamp_unit;
mod tombstone_verdict;
