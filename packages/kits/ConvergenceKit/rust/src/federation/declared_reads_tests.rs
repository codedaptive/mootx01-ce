//! Declared reads: a storage may refuse any row operation on a table not
//! declared on that instance, and the engine never turns such a refusal, or
//! any other read error, into a default that drives a decision. A pulled
//! record naming a table the manifest does not declare reaches no storage at
//! all. A read that fails during an apply makes `pull` count the record as a
//! conflict and makes `enable`'s skew replay keep the held record queued, even
//! when the storage answers `ConstraintViolation` (a refused read is never a
//! refused write). A side-table read that fails during `enable` fails it, and
//! a failed `enable` leaves no storage, inbox or observer behind.
//!
//! Every gate drives the public engine (`enable`, `pair`, `enqueue`, `push`,
//! `pull`) and reads the receipt, the skew queue, the rows and the engine's
//! own state, never an apply helper's return. Swift twins carry the same
//! names in lowerCamelCase.

use super::*;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{Column, ColumnDeclaration, ColumnType, IsolationLevel, OrderClause, RowHandle, RowStore,
    SchemaDeclaration, Storage, StorageError, StoragePredicate, StorageResult, StorageRow, StorageTransaction,
    TableDeclaration, TypedValue};
use std::collections::BTreeMap;
use std::sync::Mutex;

mod apply;
mod enable;
mod upgrade_required;
mod pair_push;
mod support;
