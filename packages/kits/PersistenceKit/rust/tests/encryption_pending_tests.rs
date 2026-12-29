//! The file decides (rulings R-32, R-38, R-40, R-55): how `SqliteStorage::new`,
//! `apply_install_encryption_to_conn_with_backup` and `attach_with_install_key` key a
//! SQLite file.
//!
//! - A file that starts with the plaintext SQLite header opens plaintext, even
//!   when the install has a key or the configuration carries one, and the
//!   storage reports `encryption_pending()`. `mootx01 upgrade` encrypts it.
//! - An absent or zero-length file is a new estate: keyed when the install has
//!   a key (or one is configured), plaintext otherwise.
//! - Any other file opens keyed. The key comes from EstateEncryption's
//!   `load_install_key`, which restores a missing key file from the backup
//!   record and never creates a key; a failed load is the open's error.
//! - A zero-length file with other hard links is refused: no key is written
//!   into an inode another name reaches.
//!
//! Every key and backup record lives in the test's scratch directory, through
//! `EstateConfiguration::with_install_key_backup` or the explicit `backup`
//! parameter, so no test writes into `$HOME`.
//!
//! The `db.key` and backup cases are Rust-only: this port keys from `db.key`,
//! not from the Keychain.

use crate::common;

use common::ScratchDir;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use persistence_kit::{
    apply_install_encryption_to_conn_with_backup, attach_with_install_key, create_install_key,
    install_key_path, load_install_key, remove_install_key, repair_install_key, BackendConfiguration,
    EstateConfiguration, EstateEncryptionConfig, InstallKeyBackup, InstallKeyRepair,
    InstallKeySource, SqliteStorage, Storage, StoragePredicate, Column, TypedValue,
};
use persistence_kit::estate_migration::MigrationError;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

mod support;
mod file_header;
mod install_key;
mod raw_connection;

use support::*;
