//! One `VectorStore` per storage: `VectorStore::shared_for` keyed on the
//! storage instance.
//! - two openers on one storage get the same store
//! - two storages get two stores
//! - the registry holds neither the storage nor the store alive, and drops
//!   the entries of released stores, so it does not grow without bound
//! - a store kept alive past its storage's other references is still that
//!   storage's store, and a new storage gets a store of its own
//! - concurrent openers on one storage, released together, get one store
//! - a second opener asking for a different sidecar is refused; sidecars are
//!   compared as lexically normalised absolute paths
//! - `open_shared` opens the schema and returns the same store as `shared_for`
//!
//! In-crate rather than under `tests/` because the registry's entry count is
//! crate-private. Twin: `Tests/SynapseKitTests/SharedStoreRegistryTests.swift`.

use super::*;
use persistence_kit::inmemory::InMemoryStorage;
use std::sync::{Barrier, Weak};

mod support;
mod shared_identity;
mod openers;

use support::*;
