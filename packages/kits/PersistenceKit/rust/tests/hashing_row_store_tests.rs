//! Tests for the hash-on-write decorator.
//!
//! Verifies:
//!   (a) insert to hashable table emits dirty-chain event
//!   (b) upsert to hashable table emits dirty-chain event
//!   (c) insert to non-hashable table does not fire the hook
//!   (d) no-parent-chain path skips emission but stores the hash
//!   (e) read operations pass through unchanged
//!   (f) hashable field defaults to false
//!   (g) DirtyChainEvent can be constructed, dispatched, and received

use persistence_kit::hashing_row_store::{HashOnWriteConfig, HashingRowStore};
use persistence_kit::observer::{DirtyChainEvent, DirtyChainHub};
use persistence_kit::row_store::RowStore;
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use persistence_kit::storage::{BackendConfiguration, EstateConfiguration, Storage};
use persistence_kit::types::TypedValue;
use persistence_kit::inmemory::InMemoryStorage;
use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;
use substrate_types::content_hash::ContentHash;

mod support;
mod events;
mod hook;

use support::*;
