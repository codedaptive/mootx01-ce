//! Fold-in all-or-nothing contracts through each shipping backend wrapper.
use std::{collections::BTreeMap, sync::{Arc, Mutex, MutexGuard, OnceLock}};
use intellectus_lib::{Intellectus, NoOpSink, StatSample, StatsSink};
use persistence_kit::{Column, Storage, StoragePredicate, TypedValue,
    audit_log::AuditLog, blob_store::BlobStore, error::{StorageError, StorageResult},
    inmemory::InMemoryStorage, observer::StorageObserver, row_store::RowStore,
    schema::SchemaDeclaration, sqlite::SqliteStorage,
    storage::{BackendConfiguration, EstateConfiguration, IsolationLevel, SchemaKitRenameOutcome,
        StorageTransaction}, test_support::{FaultCell, FaultingStorage}};
use uuid::Uuid;
use crate::{adjectives::State, drawer::Drawer,
    drawer_operational::{CaptureChannel, DrawerFeatureFlags},
    drawer_store::DrawerStore, drawer_store_inmemory::InMemoryDrawerStore,
    drawer_store_sqlite::SqliteDrawerStore, error::LocusKitError,
    estate::Estate, estate_types::{LatticeAnchor, OwnerCredentials}, frames::CaptureFrame,
    tunnel::Tunnel, tunnel_operational::TunnelKind};

mod test_support;
mod vault_mark_storage_forwarding;

mod fold_in_atomicity;
mod coverage;
mod vault_floor;
mod consolidation;
mod supersede_provenance;
