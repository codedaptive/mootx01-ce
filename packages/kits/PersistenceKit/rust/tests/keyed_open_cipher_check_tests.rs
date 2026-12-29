//! The cipher-status check on every keyed open, shard write and shard attach (K-333).
//!
//! After a whole-file key is applied, each keyed site runs
//! `estate_encryption::require_cipher_active` before any other statement. The
//! check is `PRAGMA <schema>.cipher_status`; a keyed connection whose cipher did
//! not activate is refused before a write can land as plaintext.
//!
//! Vector ids are shared with KeyedOpenCipherCheckTests.swift (and its
//! +ShardAttach/+Controls/+QueryFailure parts); Rust test names
//! are the snake_case of the Swift names for paired vectors.
//!
//! | Id | Entry point and outcome | Ports |
//! | --- | --- | --- |
//! | V1 | Keyed open is refused before any write | Both |
//! | V2 | Shard writer is refused before any write | Both |
//! | V3 | Maintenance reopen is refused and stays closed | Swift only; Rust has no reopen |
//! | V4 | Shard attach is refused and the shard is detached | Both |
//! | V5 | Keyed open succeeds under cipher status `1` | Both |
//! | V6 | Plaintext open makes no cipher check | Both |
//! | V7 | Install-key apply is refused before any write | Rust only |
//! | V8 | Install-key attach is refused and the alias is detached | Rust only |
//! | V9 | Failed cipher-status query refusal carries the result codes | Both |
//!
//! V3 is deliberately unused here. V7/V8 exercise raw helpers whose `db.key`
//! install-key source is Rust-only; Swift obtains its key from the Keychain.
//!
//! Rust refusal tests use the failed-query path: a real SQLite authorizer,
//! installed through `sqlite3_auto_extension` as in `sqlcipher_key_form_tests.rs`,
//! denies `PRAGMA cipher_status` (any schema) while a marker's switch is on.
//! EstateEncryption's Rust cipher-status override is `#[cfg(test)]` inside that
//! crate, and no feature forwards it, so this integration binary cannot reach it.
//! The sqlite initialization seam is forwarded through `persistence_kit::test_support`
//! (`test-support`), but it injects an initialization refusal, not a cipher status.
//! The Swift V1/V2/V4 twins instead use EE's task-local status `"0"` override,
//! exercising the inactive path. These
//! pairs share entry point and outcome, not trigger. V9 specifically exercises
//! a failed query in both ports. Switches are per marker; unrelated connections
//! are untouched. V5 uses the real successful check without a denial marker;
//! V6 succeeds despite an active authorizer because plaintext opens skip the check.

use persistence_kit::{
    apply_install_encryption_to_conn_with_backup, attach_with_install_key, create_install_key,
    BackendConfiguration, Column, ColumnDeclaration, EstateConfiguration, EstateEncryptionConfig,
    InstallKeyBackup, SchemaDeclaration, SqliteShard, SqliteStorage, Storage, StorageError,
    StoragePredicate, TableDeclaration, TypedValue,
};
use rusqlite::ffi;
use std::collections::BTreeMap;
use std::ffi::{c_char, c_int, c_void, CStr};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Once;
use uuid::Uuid;

mod denial_support;
mod support;
mod assert_support;
mod vectors;

use denial_support::*;
use support::*;
use assert_support::*;
