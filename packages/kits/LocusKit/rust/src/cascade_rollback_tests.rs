//! Paired cascade transaction contracts over native InMemory and SQLite storage.
use std::{collections::BTreeMap, sync::Arc};
use persistence_kit::*;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::audit_log::AuditEvent as PkAuditEvent;
use crate::{estate::Estate, frames::CaptureFrame, drawer::Drawer, adjectives::State,
 drawer_store_inmemory::InMemoryDrawerStore, drawer_operational::CaptureChannel,
 estate_types::{OwnerCredentials, LatticeAnchor}, error::LocusKitError};
use substrate_lib::row_state::RowVerb;
use uuid::Uuid;

mod test_support;

mod implicit_cascade;
mod named_capture;
mod implicit_selection;
mod lineage_siblings;
mod trait_default;
