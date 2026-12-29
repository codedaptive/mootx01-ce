
use crate::common::ScratchDir;

use persistence_kit::schema::{
    ColumnDeclaration, Migration, SchemaDeclaration, SchemaOperation, TableDeclaration,
};
use persistence_kit::{
    create_install_key, install_key_path, BackendConfiguration, Column, EstateConfiguration,
    EstateEncryptionConfig, InstallKeyBackup, SchemaLedgerVersion, SqliteEstateFileState,
    SqliteJournalFormat, SqliteStorage, Storage, StorageError, StoragePredicate, StorageResult,
    TypedValue,
};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use persistence_kit::dataset_store::DatasetSchema;
use persistence_kit::{AuditEvent, IsolationLevel};
use substrate_types::hlc::HLC;

mod support;
mod fixture_support;
mod file_support;
mod zero_wal_support;
#[cfg(feature = "test-support")]
mod busy_support;
mod dataset_support;
mod admission_states;
mod frozen_activation;
mod keyed_admission;
mod refusals_before_activate;
mod zero_length_main;
#[cfg(feature = "test-support")]
mod busy_timeout;
mod non_estate_refusals;
mod phase_check;
#[cfg(feature = "test-support")]
mod open_step_cases;

use support::*;
use fixture_support::*;
use file_support::*;
use zero_wal_support::*;
#[cfg(feature = "test-support")]
use busy_support::*;
use dataset_support::*;
